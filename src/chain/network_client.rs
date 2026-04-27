use ethers::prelude::{Http, Provider, SignerMiddleware, Wallet};
use ethers::signers::Signer;
use ethers::types::Address;
use std::sync::Arc;
use std::time::Duration;

use crate::chain::WalletConfig;
use crate::config::MantleConfig;
use crate::error::{LaunchError, LaunchResult};

pub type SignedClient = SignerMiddleware<
    Provider<Http>,
    Wallet<ethers::core::k256::ecdsa::SigningKey>,
>;

pub struct MantleClient {
    client: Arc<SignedClient>,
    #[allow(dead_code)]
    chain_id: u64,
    gas_limit: Option<u64>,
}

impl MantleClient {
    pub async fn new(config: &MantleConfig) -> LaunchResult<Self> {
        let provider = Provider::<Http>::try_from(config.rpc_url.as_str())
            .map_err(|e| LaunchError::Rpc(e.to_string()))?
            .interval(Duration::from_millis(100));

        let private_key = config
            .private_key
            .as_deref()
            .ok_or_else(|| LaunchError::Config("missing mantle.private_key".to_string()))?;
        let wallet = WalletConfig::from_private_key(private_key)?;
        let wallet: Wallet<ethers::core::k256::ecdsa::SigningKey> =
            wallet.inner().clone().with_chain_id(config.chain_id);

        let client = Arc::new(SignerMiddleware::new(provider, wallet));
        Ok(Self {
            client,
            chain_id: config.chain_id,
            gas_limit: config.gas_limit,
        })
    }

    pub fn address(&self) -> Address {
        self.client.address()
    }

    pub fn client(&self) -> Arc<SignedClient> {
        Arc::clone(&self.client)
    }

    pub fn gas_limit(&self) -> Option<u64> {
        self.gas_limit
    }

    pub fn default_deploy_gas_limit() -> u64 {
        2_000_000
    }
}
