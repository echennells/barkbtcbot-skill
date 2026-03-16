//! Generate a new BIP39 mnemonic and create a Bark wallet on signet.
//!
//! Usage: cargo run --example wallet_setup

use anyhow::Result;
use bark_skill::{BarkAgent, BarkAgentOptions};

#[tokio::main]
async fn main() -> Result<()> {
    // Generate a fresh 12-word mnemonic
    let mnemonic = bip39::Mnemonic::generate(12).expect("12 is a valid word count");
    println!("Generated mnemonic (SAVE THIS SECURELY):");
    println!("{mnemonic}");
    println!();

    // Create wallet with default signet config
    let options = BarkAgentOptions::default();
    let agent = BarkAgent::create(&mnemonic.to_string(), options).await?;

    // Print wallet info
    let identity = agent.get_identity().await?;
    println!("Ark address: {}", identity.address);
    println!();
    println!("To fund this wallet on signet:");
    println!("  1. Go to https://signet.2nd.dev/");
    println!("  2. Authenticate with GitHub");
    println!("  3. Enter your Ark address to receive free signet sats");
    println!();
    println!("Set BARK_MNEMONIC in your .env file to use this wallet:");
    println!("  BARK_MNEMONIC=\"{mnemonic}\"");

    agent.cleanup().await?;
    Ok(())
}
