use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("file not found: {0}")]
    FileNotFound(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
