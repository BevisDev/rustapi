use std::error::Error;
use std::net::SocketAddr;
use std::sync::Arc;

use crate::infras::Config;
use crate::routers;

#[derive(Debug, Clone)]
pub struct App {
    pub config: Config,
}

impl App {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let config = Config::new()?;
        Ok(Self { config })
    }

    pub async fn run(&self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let addr: SocketAddr = format!(
            "{}:{}",
            self.config.app_config.server_host, self.config.app_config.server_port
        )
        .parse()
        .map_err(|e| -> Box<dyn Error + Send + Sync> { Box::new(e) })?;

        tracing::info!(
            env = %self.config.app_config.app_env,
            name = %self.config.app_config.app_name,
            version = %self.config.app_config.app_version,
            %addr,
            "starting HTTP server",
        );

        let router = routers::build_router(Arc::new(self.config.clone()));

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, router).await?;

        Ok(())
    }
}
