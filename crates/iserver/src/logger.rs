use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};

fn build_filter() -> EnvFilter {
    EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"))
}

pub fn init() -> WorkerGuard {
    let (file_writer, guard) =
        tracing_appender::non_blocking(tracing_appender::rolling::never("logs", "iserver.log"));

    let console = fmt::layer()
        .with_writer(std::io::stdout)
        .with_filter(build_filter());

    let file = fmt::layer()
        .with_ansi(false)
        .with_writer(file_writer)
        .with_filter(build_filter());

    tracing_subscriber::registry()
        .with(console)
        .with(file)
        .init();
    guard
}
