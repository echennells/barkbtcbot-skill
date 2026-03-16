//! Manage VTXOs: list, refresh, and offboard.
//!
//! Usage: cargo run --example vtxo_management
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

    // ── List VTXOs ──────────────────────────────────────────────────────

    let vtxos = agent.list_vtxos().await?;
    println!("=== Spendable VTXOs ({}) ===", vtxos.len());
    for vtxo in &vtxos {
        println!(
            "  {} | {} sats | expires at block {} | {}",
            vtxo.id, vtxo.amount_sat, vtxo.expiry_height, vtxo.state
        );
    }
    println!();

    // ── Refresh VTXOs ───────────────────────────────────────────────────

    // Refresh extends VTXO expiry by participating in the next Ark round.
    // VTXOs expire after ~30 days — refresh before then or funds are forfeited.
    if !vtxos.is_empty() {
        println!("Refreshing VTXOs that need it...");
        agent.refresh_vtxos().await?;
        println!("Done.");
    }
    println!();

    // ── Offboard (Ark → on-chain) ───────────────────────────────────────

    // Offboard cooperatively moves VTXOs back to on-chain bitcoin.
    // This is the normal withdrawal path (vs emergency exit).

    // Uncomment to offboard all VTXOs to a specific address:
    // agent.offboard_all("tb1q...").await?;

    println!("Use agent.offboard_all(address) to withdraw from Ark to on-chain.");

    agent.cleanup().await?;
    Ok(())
}
