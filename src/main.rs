mod app;
mod infras;
mod routers;

fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rustapi=info,tower_http=info".into()),
        )
        .try_init();
}

#[tokio::main]
async fn main() {
    init_tracing();

    let app = match app::App::new() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("bootstrap failed: {e}");
            std::process::exit(1);
        }
    };

    if let Err(e) = app.run().await {
        tracing::error!("server stopped with error: {e}");
        std::process::exit(1);
    }
}
