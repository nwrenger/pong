pub const PKG_NAME: &str = env!("CARGO_PKG_NAME");

/// Convert bytes to gigabytes (GB).
pub fn bytes_to_gb(bytes: u64) -> f32 {
    bytes as f32 / 1_073_741_824.
}

/// Initialize tracing
pub fn logging() {
    use tracing_subscriber::EnvFilter;
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();
}
