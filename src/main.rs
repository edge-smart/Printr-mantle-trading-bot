use std::str::FromStr;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use ethers::core::utils::to_checksum;
use ethers::prelude::Middleware;
use ethers::types::{Address, U256};

fn parse_u256(s: &str) -> anyhow::Result<U256> {
    let s = s.trim();
    if s.starts_with("0x") || s.starts_with("0X") {
        Ok(U256::from_str(s.trim_start_matches("0x").trim_start_matches("0X"))?)
    } else {
        U256::from_dec_str(s).map_err(|e| anyhow::anyhow!("{}", e))
    }
}
use mantle_token_launch_script::{
    chain::ERC20, create_token_printr, fluxion_buy, fluxion_sell, fluxion_sell_all,
    get_printr_deployments, launch_token_printr, mantle_deployment_address, printr_buy, printr_sell,
    unwrap_wmnt, Config, MantleClient, PrintrConfig, PrintrCreateRequest,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[derive(Parser, Debug)]
#[command(name = "mantle-token-launch-script")]
#[command(version)]
#[command(about = "Create tokens via Printr; swap on Printr and Fluxion (Mantle)")]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Create(CreateArgs),
    Printr(PrintrSwapArgs),
    Fluxion(FluxionSwapArgs),
    Address,
    Deployments(DeploymentsArgs),
    Unwrap,
}

#[derive(Parser, Debug)]
struct DeploymentsArgs {
    #[arg()]
    token_id: String,
}

#[derive(Subcommand, Debug)]
enum CreateSub {
    Payload(CreatePayloadArgs),
    Launch(LaunchArgs),
}

#[derive(Parser, Debug)]
struct CreateArgs {
    #[command(subcommand)]
    sub: CreateSub,
}

#[derive(Parser, Debug)]
struct CreatePayloadArgs {
    #[arg(long)]
    name: String,
    #[arg(long)]
    symbol: String,
    #[arg(long, default_value = "")]
    description: String,
    #[arg(long)]
    creator: Option<String>,
    #[arg(long, default_value = "eip155:5000")]
    chains: String,
}

#[derive(Parser, Debug)]
struct LaunchArgs {
    #[arg(long)]
    name: String,
    #[arg(long)]
    symbol: String,
    #[arg(long, default_value = "")]
    description: String,
    #[arg(long)]
    creator: Option<String>,
}

#[derive(Parser, Debug)]
struct PrintrSwapArgs {
    #[command(subcommand)]
    sub: PrintrSwapSub,
}

#[derive(Subcommand, Debug)]
enum PrintrSwapSub {
    Buy(PrintrBuyArgs),
    Sell(PrintrSellArgs),
    SellAll(PrintrSellAllArgs),
}

#[derive(Parser, Debug)]
struct PrintrBuyArgs {
    #[arg(long)]
    token_address: String,
    #[arg(long)]
    mnt_amount: String,
    #[arg(long, default_value = "max")]
    max_price: String,
    #[arg(long, default_value = "0xb77726291b125515d0a7affeea2b04f2ff243172")]
    printr_contract: String,
}

#[derive(Parser, Debug)]
struct PrintrSellArgs {
    #[arg(long)]
    token_address: String,
    #[arg(long)]
    token_amount: String,
    #[arg(long, default_value = "0")]
    min_mnt_out: String,
    #[arg(long, default_value = "0xb77726291b125515d0a7affeea2b04f2ff243172")]
    printr_contract: String,
}

#[derive(Parser, Debug)]
struct PrintrSellAllArgs {
    #[arg(long)]
    token_address: String,
    #[arg(long, default_value = "0")]
    min_mnt_out: String,
    #[arg(long, default_value = "0xb77726291b125515d0a7affeea2b04f2ff243172")]
    printr_contract: String,
}

#[derive(Parser, Debug)]
struct FluxionSwapArgs {
    #[command(subcommand)]
    sub: FluxionSwapSub,
}

#[derive(Subcommand, Debug)]
enum FluxionSwapSub {
    Buy(FluxionBuyArgs),
    Sell(FluxionSellArgs),
    SellAll(FluxionSellAllArgs),
}

#[derive(Parser, Debug)]
struct FluxionBuyArgs {
    #[arg(long)]
    token: String,
    #[arg(long)]
    mnt_amount: String,
    #[arg(long, default_value = "0")]
    min_tokens_out: String,
}

#[derive(Parser, Debug)]
struct FluxionSellArgs {
    #[arg(long)]
    token: String,
    #[arg(long)]
    token_amount: String,
    #[arg(long, default_value = "0")]
    min_mnt_out: String,
}

#[derive(Parser, Debug)]
struct FluxionSellAllArgs {
    #[arg(long)]
    token: String,
    #[arg(long, default_value = "0")]
    min_mnt_out: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::load().map_err(|e| anyhow::anyhow!("Config: {}", e))?;
    let mantle = MantleClient::new(&config.mantle).await?;
    let mantle = Arc::new(mantle);

    match args.command {
        Commands::Deployments(d) => {
            let printr_cfg = config.printr.as_ref().ok_or_else(|| {
                anyhow::anyhow!("Configure [printr] in config.toml for deployments")
            })?;
            let printr_cfg = PrintrConfig::from(printr_cfg);
            let deployments = get_printr_deployments(&printr_cfg, &d.token_id).await?;
            println!("Token ID: {}", d.token_id);
            for dep in &deployments {
                println!("  {}: {} ({})", dep.chain_id, dep.contract_address.as_deref().unwrap_or("pending"), dep.status);
            }
            if let Some(addr) = mantle_deployment_address(&deployments) {
                println!();
                println!("Mantle (eip155:5000) address: {}", addr);
                println!("Use this for: printr buy --token-address {}", addr);
            }
        }
        Commands::Unwrap => {
            let wmnt_addr = config.fluxion.wmnt_address.as_str();
            let tx = unwrap_wmnt(mantle.clone(), wmnt_addr).await?;
            println!("Unwrap WMNT tx: 0x{:x}", tx);
            println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx);
        }
        Commands::Address => {
            let addr = mantle.address();
            println!("0x{:x}", addr);
            if let Ok(code) = mantle.client().get_code(addr, None).await {
                if !code.is_empty() {
                    eprintln!();
                    eprintln!("Warning: This address is a CONTRACT (has code).");
                    eprintln!("Printr requires an EOA (wallet) as creator.");
                    eprintln!("Your private_key may be wrong, or this matches WMNT (0xF8eB...a5C2).");
                    eprintln!("Use a wallet address that corresponds to your private key.");
                }
            }
        }
        Commands::Create(c) => {
            let printr_cfg = config.printr.as_ref().ok_or_else(|| {
                anyhow::anyhow!("Configure [printr] in config.toml with api_key and api_base_url")
            })?;
            let printr_cfg = PrintrConfig::from(printr_cfg);

            match c.sub {
                CreateSub::Payload(p) => {
                    let addr = match &p.creator {
                        Some(s) => {
                            let hex = s.trim().trim_start_matches("0x");
                            Address::from_str(&format!("0x{}", hex))
                                .map_err(|e| anyhow::anyhow!("Invalid --creator: {}", e))?
                        }
                        None => mantle.address(),
                    };
                    println!("Creator address: {}", addr);
                    let creator_caip = format!("eip155:5000:{}", to_checksum(&addr, None));
                    let chains: Vec<String> =
                        p.chains.split(',').map(|s| s.trim().to_string()).collect();
                    let request = PrintrCreateRequest {
                        creator_accounts: vec![creator_caip],
                        name: p.name,
                        symbol: p.symbol,
                        description: p.description,
                        image: None,
                        chains,
                        initial_buy: None,
                        graduation_threshold_per_chain_usd: None,
                        external_links: None,
                    };
                    let response = create_token_printr(&printr_cfg, request).await?;
                    println!("Token ID: {}", response.token_id);
                    println!("Payload to: {}", response.payload.to);
                    let calldata_preview = if response.payload.calldata.len() > 66 {
                        format!("{}...", &response.payload.calldata[..66])
                    } else {
                        response.payload.calldata.clone()
                    };
                    println!("Calldata: {}", calldata_preview);
                    println!("Value: {}", response.payload.value);
                    println!("Gas limit: {}", response.payload.gas_limit);
                    println!("Trade URL: https://app.printr.money/trade/{}", response.token_id);
                }
                CreateSub::Launch(p) => {
                    let addr = match &p.creator {
                        Some(s) => {
                            let hex = s.trim().trim_start_matches("0x");
                            Address::from_str(&format!("0x{}", hex))
                                .map_err(|e| anyhow::anyhow!("Invalid --creator: {}", e))?
                        }
                        None => mantle.address(),
                    };
                    let creator_caip = format!("eip155:5000:{}", to_checksum(&addr, None));
                    let request = PrintrCreateRequest {
                        creator_accounts: vec![creator_caip],
                        name: p.name,
                        symbol: p.symbol,
                        description: p.description,
                        image: None,
                        chains: vec!["eip155:5000".to_string()],
                        initial_buy: None,
                        graduation_threshold_per_chain_usd: None,
                        external_links: None,
                    };
                    let (token_id, tx_hash) =
                        launch_token_printr(&printr_cfg, request, mantle.client()).await?;
                    println!("Token ID: {}", token_id);
                    println!("Tx hash: 0x{:x}", tx_hash);
                    println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx_hash);
                    println!("Trade: https://app.printr.money/trade/{}", token_id);
                }
            }
        }
        Commands::Printr(p) => match p.sub {
            PrintrSwapSub::Buy(b) => {
                let printr_addr = Address::from_str(b.printr_contract.trim().trim_start_matches("0x"))
                    .map_err(|e| anyhow::anyhow!("Invalid printr_contract: {}", e))?;
                let token = Address::from_str(b.token_address.trim().trim_start_matches("0x"))
                    .map_err(|e| anyhow::anyhow!("Invalid token_address: {}", e))?;
                let recipient = mantle.address();
                let mnt = parse_u256(&b.mnt_amount)
                    .map_err(|e| anyhow::anyhow!("Invalid mnt_amount: {}", e))?;
                let max_price = if b.max_price.eq_ignore_ascii_case("max") {
                    U256::from(u128::MAX)
                } else {
                    parse_u256(&b.max_price)
                        .map_err(|e| anyhow::anyhow!("Invalid max_price: {}", e))?
                };
                let tx = printr_buy(
                    mantle.client(),
                    printr_addr,
                    token,
                    recipient,
                    mnt,
                    max_price,
                )
                .await?;
                println!("Printr buy tx: 0x{:x}", tx);
                println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx);
            }
            PrintrSwapSub::Sell(b) => {
                let printr_addr = Address::from_str(b.printr_contract.trim().trim_start_matches("0x"))
                    .map_err(|e| anyhow::anyhow!("Invalid printr_contract: {}", e))?;
                let token = Address::from_str(b.token_address.trim().trim_start_matches("0x"))
                    .map_err(|e| anyhow::anyhow!("Invalid token_address: {}", e))?;
                let recipient = mantle.address();
                let amount = parse_u256(&b.token_amount)
                    .map_err(|e| anyhow::anyhow!("Invalid token_amount: {}", e))?;
                let min_out = parse_u256(&b.min_mnt_out).unwrap_or(U256::zero());
                let tx = printr_sell(
                    mantle.client(),
                    printr_addr,
                    token,
                    recipient,
                    amount,
                    min_out,
                )
                .await?;
                println!("Printr sell tx: 0x{:x}", tx);
                println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx);
            }
            PrintrSwapSub::SellAll(b) => {
                let printr_addr = Address::from_str(b.printr_contract.trim().trim_start_matches("0x"))
                    .map_err(|e| anyhow::anyhow!("Invalid printr_contract: {}", e))?;
                let token = Address::from_str(b.token_address.trim().trim_start_matches("0x"))
                    .map_err(|e| anyhow::anyhow!("Invalid token_address: {}", e))?;
                let recipient = mantle.address();
                let erc20 = ERC20::new(token, mantle.client());
                let balance = erc20.balance_of(recipient).call().await
                    .map_err(|e| anyhow::anyhow!("Failed to read token balance: {}", e))?;
                if balance.is_zero() {
                    anyhow::bail!("Token balance is 0 — nothing to sell");
                }
                println!("Token balance: {}", balance);
                let min_out = parse_u256(&b.min_mnt_out).unwrap_or(U256::zero());
                let tx = printr_sell(
                    mantle.client(),
                    printr_addr,
                    token,
                    recipient,
                    balance,
                    min_out,
                )
                .await?;
                println!("Printr sell-all tx: 0x{:x}", tx);
                println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx);
            }
        },
        Commands::Fluxion(f) => match f.sub {
            FluxionSwapSub::Buy(b) => {
                let token_addr =
                    Address::from_str(b.token.trim().trim_start_matches("0x"))
                        .map_err(|e| anyhow::anyhow!("Invalid token address: {}", e))?;
                let mnt = parse_u256(&b.mnt_amount)
                    .map_err(|e| anyhow::anyhow!("Invalid mnt_amount: {}", e))?;
                let min_out = parse_u256(&b.min_tokens_out).unwrap_or(U256::zero());
                let tx =
                    fluxion_buy(mantle.clone(), &config.fluxion, token_addr, mnt, min_out).await?;
                println!("Fluxion buy tx: 0x{:x}", tx);
                println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx);
            }
            FluxionSwapSub::Sell(b) => {
                let token_addr =
                    Address::from_str(b.token.trim().trim_start_matches("0x"))
                        .map_err(|e| anyhow::anyhow!("Invalid token address: {}", e))?;
                let amount = parse_u256(&b.token_amount)
                    .map_err(|e| anyhow::anyhow!("Invalid token_amount: {}", e))?;
                let min_out = parse_u256(&b.min_mnt_out).unwrap_or(U256::zero());
                let tx = fluxion_sell(
                    mantle.clone(),
                    &config.fluxion,
                    token_addr,
                    amount,
                    min_out,
                )
                .await?;
                println!("Fluxion sell tx: 0x{:x}", tx);
                println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx);
            }
            FluxionSwapSub::SellAll(b) => {
                let token_addr =
                    Address::from_str(b.token.trim().trim_start_matches("0x"))
                        .map_err(|e| anyhow::anyhow!("Invalid token address: {}", e))?;
                let min_out = parse_u256(&b.min_mnt_out).unwrap_or(U256::zero());
                let tx = fluxion_sell_all(
                    mantle.clone(),
                    &config.fluxion,
                    token_addr,
                    min_out,
                )
                .await?;
                println!("Fluxion sell-all tx: 0x{:x}", tx);
                println!("Explorer: https://explorer.mantle.xyz/tx/0x{:x}", tx);
            }
        },
    }

    Ok(())
}
