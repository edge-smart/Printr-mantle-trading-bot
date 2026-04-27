use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::sync::Arc;

use crate::chain::SignedClient;
use crate::error::{LaunchError, LaunchResult};
use ethers::prelude::*;
use ethers::types::{Address, Bytes, H256, U256};

#[derive(Debug, Clone)]
pub struct PrintrConfig {
    pub api_base_url: String,
    pub api_key: String,
}

impl From<&crate::config::PrintrConfig> for PrintrConfig {
    fn from(c: &crate::config::PrintrConfig) -> Self {
        Self {
            api_base_url: c.api_base_url.clone(),
            api_key: c.api_key.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintrCreateRequest {
    pub creator_accounts: Vec<String>,
    pub name: String,
    pub symbol: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub chains: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_buy: Option<InitialBuy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduation_threshold_per_chain_usd: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_links: Option<ExternalLinks>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InitialBuy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supply_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spend_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spend_native: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExternalLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EvmPayload {
    pub to: String,
    pub calldata: String,
    pub value: String,
    pub gas_limit: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrintrCreateResponse {
    pub token_id: String,
    pub payload: EvmPayload,
}

pub async fn create_token_printr(
    config: &PrintrConfig,
    request: PrintrCreateRequest,
) -> LaunchResult<PrintrCreateResponse> {
    let url = format!("{}/v0/print", config.api_base_url.trim_end_matches('/'));
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| LaunchError::Config(format!("Printr API request failed: {}", e)))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response
            .text()
            .await
            .unwrap_or_else(|_| "unknown".to_string());
        return Err(LaunchError::Config(format!(
            "Printr API error {}: {}",
            status, body
        )));
    }

    let create_response: PrintrCreateResponse = response
        .json()
        .await
        .map_err(|e| LaunchError::Config(format!("Printr API response parse: {}", e)))?;

    Ok(create_response)
}

fn ensure_hex(s: &str) -> String {
    let s = s.trim().trim_start_matches("0x");
    if s.is_empty() {
        return "0x".to_string();
    }
    format!("0x{}", s)
}

pub async fn submit_printr_tx(
    client: Arc<SignedClient>,
    payload: &EvmPayload,
) -> LaunchResult<H256> {
    let to = Address::from_str(payload.to.trim().trim_start_matches("0x"))
        .map_err(|e| LaunchError::Contract(format!("Invalid 'to' address: {}", e)))?;

    let calldata = {
        let hex = ensure_hex(&payload.calldata);
        Bytes::from(
            hex::decode(hex.trim_start_matches("0x"))
                .map_err(|e| LaunchError::Contract(format!("Invalid calldata hex: {}", e)))?,
        )
    };

    let value = U256::from_str(payload.value.trim().trim_start_matches("0x"))
        .unwrap_or_else(|_| U256::zero());

    let tx = ethers::types::TransactionRequest::default()
        .to(to)
        .data(calldata)
        .value(value)
        .gas(payload.gas_limit);

    let pending = client
        .send_transaction(tx, None)
        .await
        .map_err(|e| LaunchError::Transaction(e.to_string()))?;

    let receipt = pending
        .await
        .map_err(|e| LaunchError::Transaction(e.to_string()))?
        .ok_or_else(|| LaunchError::Transaction("Transaction dropped".to_string()))?;

    Ok(receipt.transaction_hash)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PrintrDeployment {
    pub chain_id: String,
    pub status: String,
    #[serde(default)]
    pub contract_address: Option<String>,
    #[serde(default)]
    pub transaction_id: Option<String>,
}

pub async fn get_printr_deployments(
    config: &PrintrConfig,
    token_id: &str,
) -> LaunchResult<Vec<PrintrDeployment>> {
    let url = format!(
        "{}/v0/tokens/{}/deployments",
        config.api_base_url.trim_end_matches('/'),
        token_id.trim().trim_start_matches("0x")
    );
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .send()
        .await
        .map_err(|e| LaunchError::Config(format!("Printr API: {}", e)))?;

    if !response.status().is_success() {
        let body = response
            .text()
            .await
            .unwrap_or_else(|_| "unknown".to_string());
        return Err(LaunchError::Config(format!(
            "Printr get deployments error: {}",
            body
        )));
    }

    #[derive(Deserialize)]
    struct DeploymentsResponse {
        deployments: Vec<PrintrDeployment>,
    }
    let body: DeploymentsResponse = response
        .json()
        .await
        .map_err(|e| LaunchError::Config(format!("Parse deployments: {}", e)))?;
    Ok(body.deployments)
}

pub fn mantle_deployment_address(deployments: &[PrintrDeployment]) -> Option<&str> {
    for d in deployments {
        if d.chain_id == "eip155:5000" && d.status == "live" {
            return d.contract_address.as_deref();
        }
    }
    None
}

pub async fn launch_token_printr(
    config: &PrintrConfig,
    request: PrintrCreateRequest,
    client: Arc<SignedClient>,
) -> LaunchResult<(String, H256)> {
    let response = create_token_printr(config, request).await?;
    let tx_hash = submit_printr_tx(client, &response.payload).await?;
    Ok((response.token_id, tx_hash))
}
