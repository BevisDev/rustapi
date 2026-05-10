use serde::{Deserialize, Serialize};

/// Envelope for incoming API bodies. `T` is your domain payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiRequest<T> {
    pub data: T,
}

impl<T> ApiRequest<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }

    pub fn into_inner(self) -> T {
        self.data
    }
}
