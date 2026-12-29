//! IOPP design-pattern core. Shared by every protocol kit. No carrier or vendor imports.

mod backoff;
mod deadline;
mod error;
mod gating;
mod idempotency;
mod protocol;
mod recovery;

pub use backoff::Backoff;
pub use deadline::Deadline;
pub use error::{ClassifiedError, ErrorKind, ProtocolError, Recovery};
pub use gating::{direction_enabled, direction_state, Direction, DirectionState, Lifecycle};
pub use idempotency::derive_idempotency_key;
pub use protocol::{Family, Layer, Protocol};
pub use recovery::{RecoveryAction, RecoveryMachine, RecoveryPolicy, StopReason};
