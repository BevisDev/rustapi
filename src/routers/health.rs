use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use crate::app::models::api_response::{ApiResponse, DatabaseInfo, HealthData};
use crate::infras::Config;

async fn health_check(State(cfg): State<Arc<Config>>) -> Json<ApiResponse<HealthData>> {
    let ac = &cfg.app_config;
    Json(ApiResponse::ok(HealthData {
        service: "rustapi",
        status: "healthy",
        app_env: ac.app_env.clone(),
        db: DatabaseInfo {
            host: ac.db_host.clone(),
            port: ac.db_port,
            name: ac.db_name.clone(),
            credentials_configured: !ac.db_user.is_empty() && !ac.db_password.is_empty(),
        },
    }))
}

pub fn router() -> Router<Arc<Config>> {
    Router::new().route("/health", get(health_check))
}
