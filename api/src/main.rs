use alkaid_vpn_api::shared::app;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // if let Err(e) = app::run().await {
    //     tracing::error!(error = %e, "app failed to start");
    //     std::process::exit(1);
    // }
    app::run().await
}
