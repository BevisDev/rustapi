use std::error::Error;

use crate::infras::config::app_config::AppConfig;

#[derive(Debug, Clone)]
pub struct Config {
    pub app_config: AppConfig,
}

impl Config {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        dotenvy::dotenv().ok();

        Ok(Self {
            app_config: AppConfig::from_env()?,
        })
    }
}
