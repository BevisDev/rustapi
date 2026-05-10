use std::time::Duration;

use axum::Router;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

/// Request logging (tracing) + request timeout. Apply as outer layers on the router.
pub fn apply_http_layers<S>(router: Router<S>) -> Router<S> {
    router
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::new(Duration::from_secs(30)))
}
