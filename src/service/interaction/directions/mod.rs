//! Four transfer directions (transmission × initiation): pull in, push in, pull out, push out.
//!
//! Not the legacy [`crate::service::Direction`] manifest enum (pull / receive / push / serve).

pub mod pull_in;
pub mod pull_out;
pub mod push_in;
pub mod push_out;

pub use pull_in::PullIn;
pub use pull_out::PullOut;
pub use push_in::PushIn;
pub use push_out::PushOut;