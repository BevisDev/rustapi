mod health;
mod ping;

use std::sync::Arc;

use axum::Router;

use crate::app::middleware::{error_handler, logging};
use crate::infras::Config;

/// Builds the full Axum router for the process.
pub fn build_router(config: Arc<Config>) -> Router {
    let router = Router::new()
        .merge(ping::router())
        .merge(health::router())
        .fallback(error_handler::not_found)
        .with_state(config);

    logging::apply_http_layers(router)
}
