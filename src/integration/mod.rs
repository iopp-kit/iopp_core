//! Integration layer: client, mapping, domain.

pub mod client;
pub mod crosswalk;
pub mod domain;
pub mod failure;
pub mod file_store;
pub mod mapping;

pub use client::{
    resolve_admit, resolve_incoming, resolve_serve, resolve_status_report, Admit, AdmitOp,
    Announce, AnnounceOp,
    ClientError, Encoding, FormatId, Ingest, Incoming, IncomingOp, IngestOp, Lookup, LookupOp,
    OperationId, Read, ReadOp, Serve, ServeOp, Setup, SetupOp, StatusCheck, StatusCheckOp,
    StatusReport, StatusReportOp, Write, WriteOp,
};
pub use crosswalk::Crosswalk;
pub use file_store::{FileRef, FileStore};
pub use mapping::{IdentityMap, Map, MappingError};