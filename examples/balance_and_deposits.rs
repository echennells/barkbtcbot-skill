//! Check wallet balance and generate deposit addresses.
//!
//! Usage: cargo run --example balance_and_deposits
//!
//! Requires BARK_MNEMONIC to be set.

use anyhow::Result;
use bark_skill::{BarkAgent, BarkAgentOptions};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let mnemonic = std::env::var("BARK_MNEMONIC")
        .expect("Set BARK_MNEMONIC in .env or environment");

    let agent = BarkAgent::create(&mnemonic, BarkAgentOptions::from_env()).await?;

    // Check connection
    let connected = agent.is_connected().await;
    println!("Connected to Ark server: {connected}");
    println!();

    // Get balance
    let balance = agent.get_balance().await?;
    println!("=== Wallet Balance ===");
    println!("  Spendable:              {} sats", balance.spendable_sat);
    println!("  Pending LN send:        {} sats", balance.pending_lightning_send_sat);
    println!("  Claimable LN receive:   {} sats", balance.claimable_lightning_receive_sat);
    println!("  Pending in round:       {} sats", balance.pending_in_round_sat);
    println!("  Pending board:          {} sats", balance.pending_board_sat);
    if let Some(exit) = balance.pending_exit_sat {
        println!("  Pending exit:           {exit} sats");
    }
    println!();

    // Generate Ark address
    let ark_addr = agent.get_ark_address().await?;
    println!("Ark address (receive off-chain): {ark_addr}");

    agent.cleanup().await?;
    Ok(())
}
