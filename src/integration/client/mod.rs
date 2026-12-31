//! Provider client: peer API operations and encoding.

pub mod encoding;
pub mod error;
pub mod ingress;
pub mod operation;

pub use encoding::{Encoding, FormatId};
pub use error::ClientError;
pub use ingress::{resolve_admit, resolve_incoming};
pub use operation::{
    Admit, AdmitOp, Ingest, Incoming, IncomingOp, IngestOp, OperationId, Read, ReadOp, Setup,
    SetupOp, Write, WriteOp,
};