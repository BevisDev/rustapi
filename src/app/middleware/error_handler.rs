use axum::response::IntoResponse;

use crate::app::error::app_error::AppError;

/// Global 404 — uniform JSON for unknown routes.
pub async fn not_found() -> impl IntoResponse {
    AppError::NotFound("route not found".to_string())
}
