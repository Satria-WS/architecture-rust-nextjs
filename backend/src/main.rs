use std::{error::Error, net::SocketAddr, sync::Arc, time::Duration};

use backend::{AppState, build_router, config::Config};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Load `.env` before reading configuration. An existing process
    // environment (for example Render secrets) still takes precedence.
    dotenvy::dotenv().ok();

    let log_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("backend=info,tower_http=info"));
    tracing_subscriber::fmt().with_env_filter(log_filter).init();

    let config = Arc::new(Config::from_env()?);

    tracing::info!(
        app_env = %config.app_env,
        port = config.port,
        "starting authentication API"
    );

    // Neon free-tier databases can be asleep. A 15-second acquire timeout
    // gives the first request time to wake the database instead of failing
    // immediately. Five connections fit comfortably inside the free tier.
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(15))
        .connect(&config.database_url)
        .await?;

    // Migrations are embedded into the binary at compile time, so deploying a
    // new image applies schema changes without shipping extra files or using
    // SQLx's compile-time database macros.
    sqlx::migrate!("./migrations").run(&pool).await?;

    let state = AppState::new(pool, config.clone());
    let router = build_router(state)?;

    // Bind to 0.0.0.0 so the platform proxy (Render/Fly.io) can reach us.
    let bind_address = format!("0.0.0.0:{}", config.port);
    let listener = TcpListener::bind(&bind_address).await?;

    tracing::info!(address = %bind_address, "listening for requests");

    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    tracing::info!("server stopped cleanly");
    Ok(())
}

/// Wait for Ctrl+C locally or SIGTERM from a container orchestrator.
///
/// Graceful shutdown lets Axum finish in-flight requests before the process
/// exits, so a rolling deploy does not drop active logins.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %error, "failed to listen for Ctrl+C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(error = %error, "failed to listen for SIGTERM");
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutdown signal received; finishing in-flight requests");
}
