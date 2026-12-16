use thiserror::Error;

use crate::tiles::TileName;

#[derive(Debug, Error)]
pub enum TileError {
    #[error("tile already registered: {0}")]
    Duplicate(TileName),

    #[error("too many tile types")]
    Full,
}
