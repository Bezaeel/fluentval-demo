use std::sync::Arc;
use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tower_http::trace::TraceLayer;
use crate::config::Config;
use crate::customer::{CustomerHandler, CustomerHandlerTrait, CustomerEndpoint};
use crate::data_access::DbContext;

pub mod customer;
pub mod core;
pub mod data_access;
pub mod config;

/// Shared application state containing all dependencies
#[derive(Clone)]
pub struct AppState {
    pub db_context: DbContext,
    pub customer_handler: Arc<dyn CustomerHandlerTrait>,
}

/// Build the application with all dependencies wired up
pub async fn build_app(config: &Config) -> Result<Router, sqlx::Error> {
    // Create database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;

    // Create handlers
    let customer_handler = Arc::new(CustomerHandler::new(Arc::new(pool.clone())));

    // Build shared application state
    let app_state = AppState {
        db_context: pool,
        customer_handler,
    };

    // Create router with all routes
    let app = CustomerEndpoint::routes()
        .with_state(app_state)
        .layer(TraceLayer::new_for_http());

    Ok(app)
}