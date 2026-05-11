use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            message: None,
            data: Some(data),
        }
    }

    #[allow(dead_code)]
    pub fn err(message: impl Into<String>) -> ApiResponse<()> {
        ApiResponse::<()> {
            success: false,
            message: Some(message.into()),
            data: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingData {
    pub service: &'static str,
    pub status: &'static str,
}

/// GET `/health` — runtime + DB config surface (no secrets).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthData {
    pub service: &'static str,
    pub status: &'static str,
    pub app_env: String,
    pub db: DatabaseInfo,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseInfo {
    pub host: String,
    pub port: u16,
    pub name: String,
    /// True when non-empty DB user and password are configured (values are never exposed).
    pub credentials_configured: bool,
}
