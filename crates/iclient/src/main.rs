pub mod logger;

fn main() -> anyhow::Result<()> {
    let _log_guard = logger::init();

    tracing::info!("starting");
    icore::bootstrap()?;
    tracing::info!("core initialized");
    Ok(())
}
