use ethers::types::{Address, H256, U256};
use std::str::FromStr;
use std::sync::Arc;

use crate::chain::{ERC20, FluxionRouter, MantleClient};
use crate::config::FluxionConfig;
use crate::error::{LaunchError, LaunchResult};

#[derive(Clone, Debug)]
pub struct ExactInputSingleParams {
    pub token_in: Address,
    pub token_out: Address,
    pub fee: u32,
    pub recipient: Address,
    pub deadline: U256,
    pub amount_in: U256,
    pub amount_out_minimum: U256,
    pub sqrt_price_limit_x96: U256,
}

pub async fn fluxion_buy(
    mantle: Arc<MantleClient>,
    fluxion: &FluxionConfig,
    token_address: Address,
    mnt_amount: U256,
    min_tokens_out: U256,
) -> LaunchResult<H256> {
    let client = mantle.client();
    let wmnt_address = Address::from_str(fluxion.wmnt_address.trim())
        .map_err(|e| LaunchError::Contract(format!("Invalid WMNT address: {}", e)))?;
    let router_address = Address::from_str(fluxion.router_address.trim())
        .map_err(|e| LaunchError::Contract(format!("Invalid router address: {}", e)))?;

    let deadline = {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        U256::from(now + fluxion.deadline_secs)
    };

    let params = ExactInputSingleParams {
        token_in: wmnt_address,
        token_out: token_address,
        fee: fluxion.pool_fee,
        recipient: mantle.address(),
        deadline,
        amount_in: mnt_amount,
        amount_out_minimum: min_tokens_out,
        sqrt_price_limit_x96: U256::zero(),
    };

    let router = FluxionRouter::new(router_address, client);
    let call = router
        .exact_input_single((
            params.token_in,
            params.token_out,
            params.fee,
            params.recipient,
            params.deadline,
            params.amount_in,
            params.amount_out_minimum,
            params.sqrt_price_limit_x96,
        ))
        .value(mnt_amount);

    let pending_tx = call
        .send()
        .await
        .map_err(|e| LaunchError::Contract(format!("exactInputSingle (buy): {}", e)))?;
    Ok(pending_tx.tx_hash())
}

pub async fn fluxion_sell(
    mantle: Arc<MantleClient>,
    fluxion: &FluxionConfig,
    token_address: Address,
    token_amount: U256,
    min_mnt_out: U256,
) -> LaunchResult<H256> {
    let client = mantle.client();
    let router_address = Address::from_str(fluxion.router_address.trim())
        .map_err(|e| LaunchError::Contract(format!("Invalid router address: {}", e)))?;
    let wmnt_address = Address::from_str(fluxion.wmnt_address.trim())
        .map_err(|e| LaunchError::Contract(format!("Invalid WMNT address: {}", e)))?;
    let recipient = mantle.address();

    let deadline = {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        U256::from(now + fluxion.deadline_secs)
    };

    tokio::time::sleep(std::time::Duration::from_secs(1)).await;

    let params = ExactInputSingleParams {
        token_in: token_address,
        token_out: wmnt_address,
        fee: fluxion.pool_fee,
        recipient,
        deadline,
        amount_in: token_amount,
        amount_out_minimum: min_mnt_out,
        sqrt_price_limit_x96: U256::zero(),
    };

    let router = FluxionRouter::new(router_address, client);
    let call = router.exact_input_single((
        params.token_in,
        params.token_out,
        params.fee,
        params.recipient,
        params.deadline,
        params.amount_in,
        params.amount_out_minimum,
        params.sqrt_price_limit_x96,
    ));

    let pending_tx = call
        .send()
        .await
        .map_err(|e| LaunchError::Contract(format!("exactInputSingle (sell): {}", e)))?;
    Ok(pending_tx.tx_hash())
}

pub async fn fluxion_sell_all(
    mantle: Arc<MantleClient>,
    fluxion: &FluxionConfig,
    token_address: Address,
    min_mnt_out: U256,
) -> LaunchResult<H256> {
    let client = mantle.client();
    let recipient = mantle.address();
    let erc20 = ERC20::new(token_address, client.clone());
    let balance = erc20
        .balance_of(recipient)
        .call()
        .await
        .map_err(|e| LaunchError::Contract(format!("balanceOf: {}", e)))?;
    if balance.is_zero() {
        return Err(LaunchError::Contract(
            "Token balance is 0 — nothing to sell".to_string(),
        ));
    }
    fluxion_sell(mantle, fluxion, token_address, balance, min_mnt_out).await
}

pub async fn fluxion_get_amounts_out(
    _mantle: Arc<MantleClient>,
    _fluxion: &FluxionConfig,
    _token_address: Address,
    _mnt_amount: U256,
) -> LaunchResult<U256> {
    Err(LaunchError::Contract(
        "Use Quoter contract for amount quotes".to_string(),
    ))
}
