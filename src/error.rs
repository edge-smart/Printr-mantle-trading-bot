use thiserror::Error;

#[derive(Debug, Error)]
pub enum LaunchError {
    #[error("Mantle RPC error: {0}")]
    Rpc(String),
    #[error("Transaction failed: {0}")]
    Transaction(String),
    #[error("Wallet/signing error: {0}")]
    Wallet(String),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Contract/deploy error: {0}")]
    Contract(String),
    #[error("Bytecode error: {0}")]
    Bytecode(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type LaunchResult<T> = Result<T, LaunchError>;
