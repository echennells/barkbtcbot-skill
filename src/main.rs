use anyhow::Result;
use bark_skill::{BarkAgent, BarkAgentOptions};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let mnemonic = std::env::var("BARK_MNEMONIC")
        .expect("BARK_MNEMONIC environment variable is required");

    let options = BarkAgentOptions::from_env();
    let agent = BarkAgent::create(&mnemonic, options).await?;

    // Show identity
    let identity = agent.get_identity().await?;
    println!("Ark address: {}", identity.address);

    // Show balance
    let balance = agent.get_balance().await?;
    println!("Spendable: {} sats", balance.spendable_sat);

    // Check connection
    let connected = agent.is_connected().await;
    println!("Connected to Ark server: {connected}");

    agent.cleanup().await?;
    Ok(())
}
