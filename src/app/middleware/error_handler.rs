use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;

use crate::app::models::api_response::ApiResponse;

/// Global 404 — uniform JSON for unknown routes.
pub async fn not_found() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(ApiResponse::<()>::err("route not found")),
    )
}
