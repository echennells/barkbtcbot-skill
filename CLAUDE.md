# Bark Wallet Skill

This project provides a Bark (Ark protocol) wallet skill for AI agents.

## Structure

- `skills/bark/SKILL.md` — Skill definition and full API reference (read this first)
- `src/lib.rs` — `BarkAgent` wrapper struct with all wallet methods
- `src/main.rs` — Simple entry point demonstrating basic usage
- `examples/` — Runnable examples for each capability

## Development

```bash
# Build
cargo build

# Run main
cargo run

# Run an example
cargo run --example wallet_setup
cargo run --example balance_and_deposits
cargo run --example payment_flow
cargo run --example lightning
cargo run --example l402_paywalls
cargo run --example vtxo_management
```

## Environment

Copy `.env.example` to `.env` and set `BARK_MNEMONIC`. All other variables have signet defaults.

## Important

- Never log or expose mnemonics
- Hardcoded to signet only — mainnet is not supported
- VTXOs expire after ~30 days — refresh regularly
- The Ark server can censor but not steal funds
