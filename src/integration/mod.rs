//! Integration layer: client, mapping, domain.

pub mod client;
pub mod crosswalk;
pub mod domain;
pub mod failure;
pub mod file_store;
pub mod mapping;

pub use client::{
    resolve_admit, resolve_incoming, Admit, AdmitOp, ClientError, Encoding, FormatId, Ingest,
    Incoming, IncomingOp, IngestOp, OperationId, Read, ReadOp, Setup, SetupOp, Write, WriteOp,
};
pub use crosswalk::Crosswalk;
pub use file_store::{FileRef, FileStore};
pub use mapping::{IdentityMap, Map, MappingError};