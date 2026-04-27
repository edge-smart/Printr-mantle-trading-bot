use ethers::prelude::Wallet;
use ethers::signers::Signer;
use ethers::types::Address;
use std::str::FromStr;

use crate::error::{LaunchError, LaunchResult};

#[derive(Clone)]
pub struct WalletConfig {
    inner: Wallet<ethers::core::k256::ecdsa::SigningKey>,
}

impl WalletConfig {
    pub fn from_private_key(hex_key: &str) -> LaunchResult<Self> {
        let key = hex_key.trim_start_matches("0x");
        let wallet = Wallet::from_str(key).map_err(|e| LaunchError::Wallet(e.to_string()))?;
        Ok(Self { inner: wallet })
    }

    pub fn address(&self) -> Address {
        self.inner.address()
    }

    pub fn inner(&self) -> &Wallet<ethers::core::k256::ecdsa::SigningKey> {
        &self.inner
    }
}
