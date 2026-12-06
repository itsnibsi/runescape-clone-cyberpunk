use server::cli::{USAGE, parse_args};
use server::net::{ServerConfig, start_server};
use server::world::demo::demo_map;
use shared::{branding::DISPLAY_NAME, constants::TICK_MS};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    let cli = match parse_args(std::env::args().skip(1)) {
        Ok(cli) => cli,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            std::process::exit(2);
        }
    };
    // Logs go to stderr: stdout carries only the `LISTENING` line the parent process reads.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    tracing::info!("{DISPLAY_NAME} server starting (tick = {TICK_MS} ms)");

    let cfg = ServerConfig {
        port: cli.port,
        ..ServerConfig::default()
    };
    let server = match start_server(cfg, demo_map()).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!(error = %e, "could not start the server");
            std::process::exit(1);
        }
    };
    println!("LISTENING {}", server.addr);

    if let Err(e) = tokio::signal::ctrl_c().await {
        tracing::error!(error = %e, "cannot listen for ctrl-c; running until killed");
        std::future::pending::<()>().await;
    }
    tracing::info!("shutting down");
    server.stop().await;
}
