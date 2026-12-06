use shared::{branding::DISPLAY_NAME, constants::TICK_MS};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    tracing::info!("{DISPLAY_NAME} server starting (tick = {TICK_MS} ms)");
}
