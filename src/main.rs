use fluentval_demo::{build_app, config::Config};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::filter::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "demo=debug,tower_http=debug,axum=trace".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;

    tracing::info!("Starting server on {}", config.server_address);
    tracing::info!("Database URL: {}", config.database_url);

    // Build the application
    let app = build_app(&config).await?;

    // Start the server
    let listener = tokio::net::TcpListener::bind(&config.server_address).await?;

    tracing::info!("Server listening on {}", config.server_address);

    axum::serve(listener, app).await?;

    Ok(())
}
