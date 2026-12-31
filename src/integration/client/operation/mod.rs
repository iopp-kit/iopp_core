//! Provider client operations: Setup, Admit, Read, Incoming, Write.

pub mod id;
pub mod traits;

pub use id::OperationId;
pub use traits::{Admit, Incoming, Incoming as Ingest, Read, Setup, Write};

pub mod admit;
pub mod incoming;
pub mod read;
pub mod setup;
pub mod write;

pub use admit::AdmitOp;
pub use incoming::{IncomingOp, IngestOp};
pub use read::ReadOp;
pub use setup::SetupOp;
pub use write::WriteOp;