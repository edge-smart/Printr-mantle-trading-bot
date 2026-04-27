# Mantle Token Launch Script

Rust CLI for token launch and trading workflows on Mantle.

## What This Tool Does

- Creates tokens through the Printr API
- Buys and sells tokens on Printr bonding curve
- Buys and sells tokens on Fluxion DEX
- Unwraps WMNT back to native MNT

## Quick Start

### 1) Prerequisites

- Rust toolchain installed
- Wallet private key funded with MNT for gas
- Mantle RPC endpoint
- Printr API key (required for `create` commands)

### 2) Configure

Create `config.toml` from the template:

```bash
cp example.config.toml config.toml
```

Windows PowerShell:

```powershell
Copy-Item .\example.config.toml .\config.toml
```

Minimum config fields:

- `mantle.rpc_url`
- `mantle.chain_id` (typically `5000`)
- `mantle.private_key`
- `printr.api_base_url`
- `printr.api_key`
- `fluxion.router_address`
- `fluxion.wmnt_address`
- `fluxion.pool_fee`

You can also override via env vars with prefix `MANTLE_TOKEN_LAUNCH_SCRIPT__`.

### 3) Build and inspect commands

```bash
cargo build
cargo run -- --help
```

## Command Overview

| Command | Purpose |
| --- | --- |
| `create` | Create token metadata/payload or launch directly (`payload`, `launch`) |
| `deployments` | Resolve chain deployments for a Printr token id |
| `printr` | Trade token on Printr bonding curve (`buy`, `sell`, `sell-all`) |
| `fluxion` | Trade token on Fluxion (`buy`, `sell`, `sell-all`) |
| `address` | Print wallet address derived from configured private key |
| `unwrap` | Unwrap full WMNT balance to native MNT |

## Typical Workflows

### Create a token

```bash
# Show creator wallet address from config
cargo run -- address

# Launch token directly
cargo run -- create launch --name "MyToken" --symbol "MTK" --creator 0xYourWalletAddress

# Only generate payload (for external signing/submission flow)
cargo run -- create payload --name "MyToken" --symbol "MTK" --creator 0xYourWalletAddress
```

### Trade token on Printr

1. Resolve the Mantle deployment address for your token:

```bash
cargo run -- deployments YOUR_TOKEN_ID
```

2. Use the returned token address:

```bash
# Buy with MNT (wei, decimal)
cargo run -- printr buy --token-address 0xTokenAddress --mnt-amount 1000000000000000000 --max-price 5000000000000

# Sell fixed amount
cargo run -- printr sell --token-address 0xTokenAddress --token-amount 1000000000000000000 --min-mnt-out 0

# Sell entire balance
cargo run -- printr sell-all --token-address 0xTokenAddress --min-mnt-out 0
```

Notes:

- Amounts are expected as decimal strings in wei
- `sell` and `sell-all` perform token approval before selling
- Default Printr proxy can be overridden with `--printr-contract`

### Trade token on Fluxion

```bash
# Buy with MNT
cargo run -- fluxion buy --token 0xTokenAddress --mnt-amount 1000000000000000000 --min-tokens-out 0

# Sell fixed amount
cargo run -- fluxion sell --token 0xTokenAddress --token-amount 1000000000000000000 --min-mnt-out 0

# Sell entire balance
cargo run -- fluxion sell-all --token 0xTokenAddress --min-mnt-out 0
```

### Unwrap WMNT

```bash
cargo run -- unwrap
```

## Troubleshooting

- Printr buy revert: use realistic `--max-price` based on recent on-chain trades
- Printr trade failures: confirm token deployment is `live` via `deployments`
- Fluxion sell revert: verify balance, approval state, and correct `fluxion.pool_fee`
- Wrong creator errors: ensure `--creator` is an EOA wallet address, not a contract

## Tech Stack

Rust, tokio, ethers-rs, reqwest, clap, config, dotenvy
