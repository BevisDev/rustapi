use axum::routing::get;
use axum::{Json, Router};

use crate::app::models::api_response::{ApiResponse, PingData};

async fn ping() -> Json<ApiResponse<PingData>> {
    Json(ApiResponse::ok(PingData {
        service: "rustapi",
        status: "ok",
    }))
}

pub fn router() -> Router {
    Router::new().route("/ping", get(ping))
}
