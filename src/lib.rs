//! IOPP kernel: multi-protocol blueprint stack (service · integration · transport).
//!
//! Protocol kits depend on this crate only for shared contracts—no provider-package imports here.

pub mod error;
pub mod failure;
pub mod integration;
pub mod service;
pub mod transport;
pub mod values;

// Legacy crate-root re-exports (prefer layered paths for new code).
pub use error::{ClassifiedError, ErrorKind, ProtocolError, Recovery};
pub use failure::{
    classify_from_protocol_layer, Failure, FailureKind, FailureProjection, IntegrationError,
    Sublayer,
};
pub use service::store::{InMemoryStore, Store};
pub use service::{who_starts, Initiation, Phase, Starter, Transmission};
pub use service::{
    direction_enabled, direction_state, derive_idempotency_key, Backoff, Direction,
    DirectionState, Lifecycle, RecoveryAction, RecoveryMachine, RecoveryPolicy, StopReason,
};
pub use transport::{Deadline, Family, Layer, Protocol};

pub use integration::{
    resolve_admit, resolve_incoming, Admit, AdmitOp, ClientError, Encoding, FormatId, IdentityMap,
    Ingest, Incoming, IncomingOp, IngestOp, Map, MappingError, OperationId, Read, ReadOp, Setup,
    SetupOp,
    Write, WriteOp,
};
pub use service::Access;