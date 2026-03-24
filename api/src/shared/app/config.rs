use std::env;

use anyhow::Context;
use config::{
    Config,
    File,
};
use serde::Deserialize;
use tracing;

#[derive(Debug, Deserialize)]
pub(crate) struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
}

pub(crate) fn load() -> anyhow::Result<AppConfig> {
    let environment = env::var("ENVIRONMENT").unwrap_or_else(|_| "local".into());
    tracing::info!("environment is {}", environment);

    let config = Config::builder()
        .add_source(File::with_name("config/default").required(false))
        .add_source(File::with_name(&format!("config/{}", environment)).required(false))
        .build()
        .context("failed to build config")?
        .try_deserialize()
        .context("failed to deserialize config")?;
    Ok(config)
}
