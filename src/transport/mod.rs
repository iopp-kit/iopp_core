//! Transport layer: location, connection, security, framing, multiplexing.

pub mod connection;
pub mod deadline;
pub mod failure;
pub mod framing;
pub mod location;
pub mod multiplexing;
pub mod protocol;
pub mod security;
pub mod vocabulary;

pub use deadline::Deadline;
pub use protocol::{Family, Layer, Protocol};