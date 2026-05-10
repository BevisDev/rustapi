//! HTTP route registration (Axum). Add new modules here (e.g. `health`, `users`) and nest with `Router::nest`.

mod ping;

use axum::Router;

use crate::app::middleware::{error_handler, logging};

/// Builds the full Axum router for the process.
pub fn build_router() -> Router {
    let router = Router::new()
        .merge(ping::router())
        .fallback(error_handler::not_found);

    logging::apply_http_layers(router)
}
