//! Shared application logic. Presentation belongs to the calling interface.
pub mod doctor;
pub mod identity;
pub mod lab;
mod sync;

pub use sync::{Error, Failure, demo, preview_demo, transport_drive, transport_local};
