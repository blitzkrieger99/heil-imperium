use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("file not find: {0}")]
    NotFound(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
