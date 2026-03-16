//! Send and receive payments via Ark (L2-to-L2).
//!
//! Usage: cargo run --example payment_flow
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

    // Check balance before sending
    let balance = agent.get_balance().await?;
    println!("Balance before: {} spendable sats", balance.spendable_sat);

    // Generate an Ark address (e.g. to share with another wallet)
    let my_address = agent.get_ark_address().await?;
    println!("My Ark address: {my_address}");

    // Send an Ark payment (uncomment and set a real destination to test)
    // let destination = "ark1q..."; // another Ark wallet's address
    // let result = agent.send_ark_payment(destination, 1000).await?;
    // println!("Send result: {result}");

    // Check balance after
    let balance = agent.get_balance().await?;
    println!("Balance after: {} spendable sats", balance.spendable_sat);

    // View history
    let history = agent.get_history().await?;
    println!("\n=== Transaction History ===");
    for mov in history.iter().take(5) {
        println!(
            "  [{}] {} | {} sats | fee: {} sats",
            mov.status, mov.created_at, mov.effective_balance_sat, mov.offchain_fee_sat
        );
    }

    agent.cleanup().await?;
    Ok(())
}
