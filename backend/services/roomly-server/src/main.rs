#![forbid(unsafe_code)]

use roomly_common::{AppConfig, telemetry::init_tracing};
use roomly_server::{AppState, build_router, grpc::build_grpc_router};
use std::sync::atomic::Ordering;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::from_env();
    init_tracing(&config.env);

    let state = AppState::from_config(config.clone()).await?;
    if let Some(pool) = &state.pg_pool {
        sqlx::migrate!("../../migrations").run(pool).await?;
        info!("PostgreSQL migrations applied successfully");
    } else {
        info!("DATABASE_URL not set; running with in-memory repositories");
    }

    let http_addr = config.http_addr.clone();
    let grpc_addr: std::net::SocketAddr = config.grpc_addr.parse()?;

    let http_listener = TcpListener::bind(&http_addr).await?;
    let router = build_router(state.clone());

    info!(addr = %http_addr, "starting Roomly HTTP/WebSocket API Gateway");
    info!(addr = %grpc_addr, "starting Roomly internal gRPC server");

    let shutdown_state = state.clone();
    let shutdown_signal = async move {
        let _ = tokio::signal::ctrl_c().await;
        info!("shutdown signal received; marking node draining");
        shutdown_state.shutting_down.store(true, Ordering::Relaxed);
    };

    let http_server = axum::serve(http_listener, router).with_graceful_shutdown(shutdown_signal);
    let grpc_server = build_grpc_router(state).serve(grpc_addr);

    tokio::try_join!(
        async {
            http_server
                .await
                .map_err(Box::<dyn std::error::Error>::from)
        },
        async {
            grpc_server
                .await
                .map_err(Box::<dyn std::error::Error>::from)
        },
    )?;

    Ok(())
}
