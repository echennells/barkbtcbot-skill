# bark-skill

A [Bark](https://second.tech) (Ark protocol) wallet skill for AI agents. Gives agents self-custodial Bitcoin wallet capabilities on the Ark L2 with native Lightning and on-chain support.

## Features

- **Ark payments** — instant, free L2-to-L2 transfers
- **Lightning** — native send/receive via Ark server gateway (no swap services)
- **On-chain** — board bitcoin into Ark, offboard back to L1
- **L402 paywalls** — pay-per-request API access via Lightning micropayments
- **VTXO management** — list, refresh, and monitor virtual UTXOs
- **Self-custodial** — BIP39 mnemonic, no API keys, no accounts

## Quick Start

### Prerequisites

- [Rust 1.77+](https://rustup.rs)
- Linux: `apt install build-essential clang protobuf-compiler`
- macOS: `xcode-select --install && brew install protobuf`

### Setup

```bash
# Clone and build
git clone <repo-url>
cd bark-skill
cargo build

# Generate a wallet
cargo run --example wallet_setup

# Copy the mnemonic to .env
cp .env.example .env
# Edit .env and paste your BARK_MNEMONIC

# Fund on signet
# Go to https://signet.2nd.dev/ and enter your Ark address

# Check balance
cargo run --example balance_and_deposits
```

### Examples

```bash
cargo run --example wallet_setup          # Generate mnemonic and create wallet
cargo run --example balance_and_deposits  # Check balance, get addresses
cargo run --example payment_flow          # Send/receive Ark payments
cargo run --example lightning             # Lightning send/receive
cargo run --example l402_paywalls         # Pay for API access
cargo run --example vtxo_management       # List/refresh VTXOs, board/offboard
```

## Skill Integration

The `skills/bark/SKILL.md` file is the skill definition that LLMs read to understand available capabilities. It contains the full API reference, error handling, security rules, and network configuration.

## Architecture

```
bark-skill/
├── Cargo.toml
├── CLAUDE.md                    # Claude Code instructions
├── .env.example                 # Environment variable template
├── skills/
│   └── bark/
│       └── SKILL.md             # Skill definition + API reference
├── src/
│   ├── lib.rs                   # BarkAgent wrapper
│   └── main.rs                  # Entry point
└── examples/
    ├── wallet_setup.rs
    ├── balance_and_deposits.rs
    ├── payment_flow.rs
    ├── lightning.rs
    ├── l402_paywalls.rs
    └── vtxo_management.rs
```

## Security

- Mnemonic = full access. Keep it secret.
- Use separate mnemonics per agent.
- Hardcoded to signet only — mainnet is not supported.
- Keep minimal balances in agent wallets.
- VTXOs expire in ~30 days — refresh or spend before expiry.

## Network (Signet only)

| Ark Server | Explorer | Faucet |
|-----------|----------|--------|
| `ark.signet.2nd.dev` | `esplora.signet.2nd.dev` | `signet.2nd.dev` |

## License

MIT
