use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use bark::{Config, Wallet};
use bark::persist::sqlite::SqliteClient;
use serde::{Deserialize, Serialize};

// ── Data types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct BarkAgentOptions {
    pub server_url: String,
    pub esplora_url: String,
    pub datadir: PathBuf,
}

impl Default for BarkAgentOptions {
    fn default() -> Self {
        Self {
            server_url: "https://ark.signet.2nd.dev".into(),
            esplora_url: "https://esplora.signet.2nd.dev".into(),
            datadir: PathBuf::from("./bark-data"),
        }
    }
}

impl BarkAgentOptions {
    pub fn from_env() -> Self {
        Self {
            server_url: std::env::var("BARK_SERVER_URL")
                .unwrap_or_else(|_| "https://ark.signet.2nd.dev".into()),
            esplora_url: std::env::var("BARK_ESPLORA_URL")
                .unwrap_or_else(|_| "https://esplora.signet.2nd.dev".into()),
            datadir: PathBuf::from(
                std::env::var("BARK_DATADIR").unwrap_or_else(|_| "./bark-data".into()),
            ),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Identity {
    pub address: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Balance {
    pub spendable_sat: u64,
    pub pending_lightning_send_sat: u64,
    pub claimable_lightning_receive_sat: u64,
    pub pending_in_round_sat: u64,
    pub pending_board_sat: u64,
    pub pending_exit_sat: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VtxoInfo {
    pub id: String,
    pub amount_sat: u64,
    pub expiry_height: u32,
    pub state: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Movement {
    pub id: String,
    pub status: String,
    pub effective_balance_sat: i64,
    pub offchain_fee_sat: u64,
    pub sent_to: Vec<String>,
    pub received_on: Vec<String>,
    pub created_at: String,
    pub completed_at: Option<String>,
}

// ── BarkAgent ───────────────────────────────────────────────────────────────

pub struct BarkAgent {
    wallet: Wallet,
}

impl BarkAgent {
    /// Create a new BarkAgent from a BIP39 mnemonic.
    ///
    /// If a wallet database already exists at the configured datadir,
    /// it will be opened instead of creating a new one.
    pub async fn create(mnemonic_str: &str, options: BarkAgentOptions) -> Result<Self> {
        let mnemonic: bip39::Mnemonic = mnemonic_str
            .parse()
            .context("Invalid BIP39 mnemonic")?;

        let network = bitcoin::Network::Signet;

        let config = Config {
            server_address: options.server_url,
            esplora_address: Some(options.esplora_url),
            ..Config::network_default(network)
        };

        tokio::fs::create_dir_all(&options.datadir).await?;
        let db_path = options.datadir.join("wallet.sqlite");
        let db_exists = db_path.exists();
        let db = Arc::new(SqliteClient::open(&db_path)?);

        let wallet = if db_exists {
            Wallet::open(&mnemonic, db, config).await
                .context("Failed to open existing wallet (wrong mnemonic?)")?
        } else {
            Wallet::create(&mnemonic, network, config, db, true).await?
        };

        Ok(Self { wallet })
    }

    // ── Identity ────────────────────────────────────────────────────────

    /// Get the wallet's Ark address.
    pub async fn get_identity(&self) -> Result<Identity> {
        let address = self.wallet.new_address().await?;
        Ok(Identity {
            address: address.to_string(),
        })
    }

    // ── Balance ─────────────────────────────────────────────────────────

    /// Sync and return the current balance across all categories.
    pub async fn get_balance(&self) -> Result<Balance> {
        self.wallet.sync().await;
        let bal = self.wallet.balance().await?;

        Ok(Balance {
            spendable_sat: bal.spendable.to_sat(),
            pending_lightning_send_sat: bal.pending_lightning_send.to_sat(),
            claimable_lightning_receive_sat: bal.claimable_lightning_receive.to_sat(),
            pending_in_round_sat: bal.pending_in_round.to_sat(),
            pending_board_sat: bal.pending_board.to_sat(),
            pending_exit_sat: bal.pending_exit.map(|a| a.to_sat()),
        })
    }

    // ── Addresses ───────────────────────────────────────────────────────

    /// Generate the next unused Ark receiving address.
    pub async fn get_ark_address(&self) -> Result<String> {
        let addr = self.wallet.new_address().await?;
        Ok(addr.to_string())
    }

    // ── Payments ────────────────────────────────────────────────────────

    /// Send an Ark (L2-to-L2) payment to an Ark address.
    pub async fn send_ark_payment(&self, destination: &str, amount_sat: u64) -> Result<String> {
        let address: bark::ark::Address = destination.parse()
            .context("Invalid Ark address")?;
        let amount = bitcoin::Amount::from_sat(amount_sat);
        self.wallet.send_arkoor_payment(&address, amount).await?;
        Ok(format!("Ark payment of {amount_sat} sats sent to {destination}"))
    }

    /// Pay a BOLT11 Lightning invoice.
    pub async fn pay_lightning_invoice(
        &self,
        invoice: &str,
        amount_sat: Option<u64>,
    ) -> Result<String> {
        let user_amount = amount_sat.map(bitcoin::Amount::from_sat);
        self.wallet.pay_lightning_invoice(invoice, user_amount).await?;
        Ok(format!("Lightning payment sent"))
    }

    /// Create a BOLT11 invoice to receive a Lightning payment.
    pub async fn create_lightning_invoice(&self, amount_sat: u64) -> Result<String> {
        let amount = bitcoin::Amount::from_sat(amount_sat);
        let invoice = self.wallet.bolt11_invoice(amount).await?;
        Ok(invoice.to_string())
    }

    // ── VTXO Management ────────────────────────────────────────────────

    /// List wallet VTXOs (spendable only).
    pub async fn list_vtxos(&self) -> Result<Vec<VtxoInfo>> {
        let vtxos = self.wallet.vtxos().await?;
        Ok(vtxos
            .into_iter()
            .map(|v| VtxoInfo {
                id: v.vtxo.id().to_string(),
                amount_sat: v.vtxo.amount().to_sat(),
                expiry_height: v.vtxo.expiry_height(),
                state: format!("{:?}", v.state),
            })
            .collect())
    }

    /// List all wallet VTXOs including spent ones.
    pub async fn list_all_vtxos(&self) -> Result<Vec<VtxoInfo>> {
        let vtxos = self.wallet.all_vtxos().await?;
        Ok(vtxos
            .into_iter()
            .map(|v| VtxoInfo {
                id: v.vtxo.id().to_string(),
                amount_sat: v.vtxo.amount().to_sat(),
                expiry_height: v.vtxo.expiry_height(),
                state: format!("{:?}", v.state),
            })
            .collect())
    }

    /// Refresh VTXOs that need refreshing (extends expiry).
    pub async fn refresh_vtxos(&self) -> Result<()> {
        let vtxos = self.wallet.get_vtxos_to_refresh().await?;
        if !vtxos.is_empty() {
            self.wallet.refresh_vtxos(vtxos).await?;
        }
        Ok(())
    }

    // ── Offboarding ─────────────────────────────────────────────────────

    /// Cooperatively offboard all VTXOs to an on-chain address.
    pub async fn offboard_all(&self, address: &str) -> Result<String> {
        let addr: bitcoin::Address<bitcoin::address::NetworkUnchecked> = address.parse()
            .context("Invalid Bitcoin address")?;
        let txid = self.wallet.offboard_all(addr.assume_checked()).await?;
        Ok(format!("Offboard transaction: {txid}"))
    }

    /// Send on-chain to a specific address and amount.
    pub async fn send_onchain(&self, address: &str, amount_sat: u64) -> Result<String> {
        let addr: bitcoin::Address<bitcoin::address::NetworkUnchecked> = address.parse()
            .context("Invalid Bitcoin address")?;
        let amount = bitcoin::Amount::from_sat(amount_sat);
        let txid = self.wallet.send_onchain(addr.assume_checked(), amount).await?;
        Ok(format!("On-chain transaction: {txid}"))
    }

    // ── History ─────────────────────────────────────────────────────────

    /// Get full transaction history, newest first.
    pub async fn get_history(&self) -> Result<Vec<Movement>> {
        let history = self.wallet.history().await?;
        Ok(history
            .into_iter()
            .map(|m| Movement {
                id: m.id.to_string(),
                status: format!("{:?}", m.status),
                effective_balance_sat: m.effective_balance.to_sat(),
                offchain_fee_sat: m.offchain_fee.to_sat(),
                sent_to: m.sent_to.iter().map(|s| format!("{:?}", s)).collect(),
                received_on: m.received_on.iter().map(|r| format!("{:?}", r)).collect(),
                created_at: m.time.created_at.to_string(),
                completed_at: m.time.completed_at.map(|t| t.to_string()),
            })
            .collect())
    }

    // ── Sync & Connection ──────────────────────────────────────────────

    /// Force immediate wallet sync.
    pub async fn sync(&self) {
        self.wallet.sync().await;
    }

    /// Run full maintenance: sync + refresh VTXOs approaching expiry.
    pub async fn maintenance(&self) -> Result<()> {
        self.wallet.maintenance().await?;
        Ok(())
    }

    /// Check if connected to the Ark server by fetching server info.
    pub async fn is_connected(&self) -> bool {
        self.wallet.ark_info().await.ok().flatten().is_some()
    }

    // ── Cleanup ─────────────────────────────────────────────────────────

    /// Graceful shutdown.
    pub async fn cleanup(self) -> Result<()> {
        drop(self.wallet);
        Ok(())
    }
}

