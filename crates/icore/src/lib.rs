pub mod error;
pub use error::{CoreError, CoreResult};

pub fn bootstrap() -> CoreResult<()> {
    tracing::info!("core initialized");
    Ok(())
}
