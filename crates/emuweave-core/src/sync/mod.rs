//! Synthetic-only synchronization. Only a dedicated provider configuration may be supplied.
mod cloud;
pub use cloud::{Failure, transport_drive, transport_local};
mod inventory;
mod planner;
mod revision;

use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Transport(#[from] Failure),
    #[error("operation deferred: {0}")]
    Blocked(&'static str),
    #[error("filesystem operation failed: {0}")]
    Io(#[from] io::Error),
    #[error("database operation failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("invalid revision metadata: {0}")]
    Metadata(#[from] serde_json::Error),
}

type Result<T> = std::result::Result<T, Error>;
use Error::Blocked;
mod apply;
mod demo;
mod engine;
mod provider;
mod storage;
pub use demo::{demo, preview_demo};
#[cfg(test)]
mod tests;
