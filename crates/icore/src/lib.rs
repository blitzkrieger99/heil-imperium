pub mod error;
pub mod map;
pub mod math;
pub mod tiles;
pub mod time;

pub use error::{CoreError, CoreResult};

pub fn bootstrap() -> CoreResult<()> {
    tracing::info!("core initialized");
    Ok(())
}
