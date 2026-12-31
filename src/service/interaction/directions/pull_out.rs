//! Pull out: peer queries self; transfer phase; outbound transmission; pull initiation.

use crate::service::store::Store;

/// Orchestration for outbound pull (stub: `run` until serve/query contracts land).
#[derive(Debug, Clone)]
pub struct PullOut<O> {
    pub id: String,
    pub operation: O,
}

impl<O> PullOut<O> {
    pub fn run<S: Store>(&self, _store: &mut S) -> Result<usize, String> {
        Ok(0)
    }
}