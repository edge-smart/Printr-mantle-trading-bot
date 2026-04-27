use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub mantle: MantleConfig,
    pub fluxion: FluxionConfig,
    #[serde(default)]
    pub printr: Option<PrintrConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrintrConfig {
    pub api_base_url: String,
    pub api_key: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MantleConfig {
    pub rpc_url: String,
    pub chain_id: u64,
    #[serde(default)]
    pub private_key: Option<String>,
    #[serde(default)]
    pub gas_limit: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FluxionConfig {
    pub router_address: String,
    pub wmnt_address: String,
    #[serde(default = "default_pool_fee")]
    pub pool_fee: u32,
    #[serde(default = "default_slippage_bps")]
    pub slippage_bps: u64,
    #[serde(default = "default_deadline_secs")]
    pub deadline_secs: u64,
}

fn default_pool_fee() -> u32 {
    3000
}

fn default_slippage_bps() -> u64 {
    100
}

fn default_deadline_secs() -> u64 {
    1200
}

impl Config {
    pub fn load() -> Result<Self, config::ConfigError> {
        let _ = dotenvy::dotenv();
        let builder = config::Config::builder()
            .set_default("mantle.chain_id", 5000)?
            .set_default("mantle.rpc_url", "https://rpc.mantle.xyz")?
            .set_default("fluxion.router_address", "0x5628a59dF0ECAC3f3171f877A94bEb26BA6DFAa0")?
            .set_default("fluxion.wmnt_address", "0x78c1b0C915c4FAA5FffA6CAbf0219DA63d7f4cb8")?
            .set_default("fluxion.pool_fee", 3000u32)?
            .add_source(
                config::File::with_name("config")
                    .required(false)
                    .format(config::FileFormat::Toml),
            )
            .add_source(
                config::Environment::with_prefix("MANTLE_TOKEN_LAUNCH_SCRIPT")
                    .separator("__")
                    .try_parsing(true),
            );
        builder.build()?.try_deserialize()
    }
}
