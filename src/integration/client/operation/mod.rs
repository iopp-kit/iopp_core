//! Provider client operations: Setup, Admit, Read, Incoming, Write.

pub mod traits;

pub use traits::{Admit, Incoming, Read, Setup, Write};

pub mod admit;
pub mod incoming;
pub mod read;
pub mod setup;
pub mod write;