use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use crate::app::models::api_response::{ApiResponse, PingData};
use crate::infras::Config;

async fn ping(State(_): State<Arc<Config>>) -> Json<ApiResponse<PingData>> {
    Json(ApiResponse::ok(PingData {
        service: "rustapi",
        status: "ok",
    }))
}

pub fn router() -> Router<Arc<Config>> {
    Router::new().route("/ping", get(ping))
}
