use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "papelada=info,tower_http=info".into()),
        )
        .init();

    let porta: u16 = std::env::var("PORT").map_or(Ok(3000), |p| p.parse())?;
    let ouvinte = TcpListener::bind(("0.0.0.0", porta)).await?;
    tracing::info!("Papelada em http://localhost:{porta}");
    axum::serve(ouvinte, papelada::servidor()).with_graceful_shutdown(encerrar()).await?;
    Ok(())
}

async fn encerrar() {
    let ctrl_c = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut termino = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("registrar o sinal de término");
        tokio::select! { _ = ctrl_c => {}, _ = termino.recv() => {} }
    }
    #[cfg(not(unix))]
    let _ = ctrl_c.await;
}
