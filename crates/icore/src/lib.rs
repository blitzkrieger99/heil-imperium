pub mod entity;
pub mod math;
pub mod tiles;

pub mod error;
pub mod map;
pub mod time;
pub mod world;

pub use entity::{*};
pub use math::{*};
pub use tiles::{*};

pub use error::{*};
pub use map::Map;
pub use time::Time;

pub fn bootstrap() -> CoreResult<()> {
    tracing::info!("core initialized");
    Ok(())
}
