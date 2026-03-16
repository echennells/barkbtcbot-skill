//! Send and receive Lightning payments via Bark.
//!
//! Usage: cargo run --example lightning
//!
//! Requires BARK_MNEMONIC to be set and a funded wallet.

use anyhow::Result;
use bark_skill::{BarkAgent, BarkAgentOptions};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let mnemonic = std::env::var("BARK_MNEMONIC")
        .expect("Set BARK_MNEMONIC in .env or environment");

    let agent = BarkAgent::create(&mnemonic, BarkAgentOptions::from_env()).await?;

    // ── Receive via Lightning ───────────────────────────────────────────

    // Create a BOLT11 invoice for 1000 sats
    let invoice = agent.create_lightning_invoice(1000).await?;
    println!("=== Lightning Invoice (receive 1000 sats) ===");
    println!("{invoice}");
    println!();
    println!("Share this invoice with a sender to receive payment.");
    println!("Note: You must stay online to claim the payment.");
    println!();

    // ── Send via Lightning ──────────────────────────────────────────────

    // Pay a BOLT11 invoice (uncomment to test with a real invoice)
    // let bolt11 = "lnbc1000n1p...";
    // let result = agent.pay_lightning_invoice(bolt11, None).await?;
    // println!("Payment result: {result}");

    // ── Check balance ───────────────────────────────────────────────────

    let balance = agent.get_balance().await?;
    println!("=== Balance ===");
    println!("  Spendable: {} sats", balance.spendable_sat);
    println!("  Pending LN send: {} sats", balance.pending_lightning_send_sat);
    println!("  Claimable LN receive: {} sats", balance.claimable_lightning_receive_sat);

    agent.cleanup().await?;
    Ok(())
}
