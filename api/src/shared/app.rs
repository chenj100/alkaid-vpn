use anyhow::Context;

mod config;
mod router;
mod state;

pub async fn run() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let config = config::load().context("failed to load config")?;

    let state = state::AppState::new(&config)
        .await
        .context("failed to initialize app state")?;

    let router = router::init(state);

    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context("failed to bind tcp listener")?;

    axum::serve(listener, router)
        .await
        .context("failed to start http server")?;

    tracing::info!("http server started");
    Ok(())
}
