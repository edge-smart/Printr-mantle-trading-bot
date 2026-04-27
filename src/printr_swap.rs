use ethers::contract::abigen;
use ethers::prelude::Middleware;
use ethers::types::{Address, H256, U256};
use std::sync::Arc;

use crate::chain::{ERC20, SignedClient};
use crate::error::{LaunchError, LaunchResult};

abigen!(
    IPrintr,
    "src/IPrintr.json",
);

pub async fn printr_buy(
    client: Arc<SignedClient>,
    printr_contract: Address,
    token_address: Address,
    recipient: Address,
    mnt_amount: U256,
    max_price: U256,
) -> LaunchResult<H256> {
    let printr = IPrintr::new(printr_contract, client);
    let call = printr
        .spend(token_address, recipient, mnt_amount, max_price)
        .value(mnt_amount);

    let tx_hash = call
        .send()
        .await
        .map_err(|e| LaunchError::Contract(format!("Printr buy (spend): {}", e)))?
        .tx_hash();
    Ok(tx_hash)
}

pub async fn printr_sell(
    client: Arc<SignedClient>,
    printr_contract: Address,
    token_address: Address,
    recipient: Address,
    token_amount: U256,
    min_mnt_out: U256,
) -> LaunchResult<H256> {
    let erc20 = ERC20::new(token_address, client.clone());

    let owner = client
        .default_sender()
        .ok_or_else(|| LaunchError::Contract("No default sender on client".into()))?;

    let current = erc20
        .allowance(owner, printr_contract)
        .call()
        .await
        .map_err(|e| LaunchError::Contract(format!("allowance check: {}", e)))?;

    if current < token_amount {
        eprintln!(
            "Approving {} tokens for Printr proxy 0x{:x} ...",
            token_amount, printr_contract
        );
        let approve_call = erc20.approve(printr_contract, token_amount);
        let pending = approve_call
            .send()
            .await
            .map_err(|e| LaunchError::Contract(format!("Printr sell approve send: {}", e)))?;
        let tx_hash = pending.tx_hash();

        let mut receipt = None;
        for _ in 0..30 {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            if let Ok(Some(r)) = client.get_transaction_receipt(tx_hash).await {
                receipt = Some(r);
                break;
            }
        }

        match &receipt {
            Some(r) => {
                let status = r.status.unwrap_or_default();
                if status.is_zero() {
                    return Err(LaunchError::Contract("Approve tx reverted on-chain".into()));
                }
            }
            None => {
                return Err(LaunchError::Contract(format!(
                    "Approve tx 0x{:x} not confirmed after 30s",
                    tx_hash
                )));
            }
        }

        let after = erc20
            .allowance(owner, printr_contract)
            .call()
            .await
            .map_err(|e| LaunchError::Contract(format!("allowance re-check: {}", e)))?;
        if after < token_amount {
            return Err(LaunchError::Contract(format!(
                "Allowance still insufficient after approve: have {}, need {}",
                after, token_amount
            )));
        }
    }

    let printr = IPrintr::new(printr_contract, client);
    let call = printr.sell(token_address, recipient, token_amount, min_mnt_out);
    let tx_hash = call
        .send()
        .await
        .map_err(|e| LaunchError::Contract(format!("Printr sell: {}", e)))?
        .tx_hash();
    Ok(tx_hash)
}
