use ethers::types::{Address, H256};
use std::str::FromStr;
use std::sync::Arc;

use crate::chain::{MantleClient, WMNT};
use crate::error::{LaunchError, LaunchResult};

pub async fn unwrap_wmnt(
    mantle: Arc<MantleClient>,
    wmnt_address: &str,
) -> LaunchResult<H256> {
    let client = mantle.client();
    let addr = Address::from_str(wmnt_address.trim())
        .map_err(|e| LaunchError::Contract(format!("Invalid WMNT address: {}", e)))?;

    let wmnt = WMNT::new(addr, client.clone());
    let balance = wmnt
        .balance_of(mantle.address())
        .call()
        .await
        .map_err(|e| LaunchError::Contract(format!("balanceOf: {}", e)))?;

    if balance.is_zero() {
        return Err(LaunchError::Contract(
            "WMNT balance is 0 — nothing to unwrap".to_string(),
        ));
    }

    let tx_hash = wmnt
        .withdraw(balance)
        .send()
        .await
        .map_err(|e| LaunchError::Contract(format!("withdraw: {}", e)))?
        .tx_hash();

    Ok(tx_hash)
}
