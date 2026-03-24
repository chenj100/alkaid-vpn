use anyhow::Context;
use sqlx::{
    PgPool,
    postgres::{
        PgConnectOptions,
        PgPoolOptions,
    },
};

use crate::shared::app::config::AppConfig;

#[derive(Clone)]
pub(crate) struct AppState {
    db_pool: PgPool,
}

impl AppState {
    pub(crate) async fn new(config: &AppConfig) -> Result<AppState, anyhow::Error> {
        let db_opts = PgConnectOptions::new()
            .host(&config.database.host)
            .port(config.database.port)
            .username(&config.database.username)
            .password(&config.database.password)
            .database(&config.database.database);
        let db_pool = PgPoolOptions::new()
            .max_connections(10)
            .connect_with(db_opts)
            .await
            .context("failed to connect to postgres")?;
        tracing::info!("connected to postgres");
        Ok(AppState { db_pool: db_pool })
    }
}
