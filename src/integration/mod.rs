//! Integration layer: client, mapping, domain.

pub mod client;
pub mod crosswalk;
pub mod domain;
pub mod failure;
pub mod file_store;
pub mod mapping;

pub use crosswalk::Crosswalk;
pub use file_store::{FileRef, FileStore};