//! Pull in: self polls; transfer phase; inbound transmission; pull initiation.

use crate::failure::IntegrationError;
use crate::integration::client::operation::Read;
use crate::integration::domain::Content;
use crate::integration::mapping::Map;
use crate::service::store::{effective_since, Store};
use crate::Phase;

#[derive(Debug, Clone)]
pub struct PullIn<R, M, C> {
    pub id: String,
    pub operation: R,
    pub mapping: M,
    pub content: C,
    /// When set, polling is skipped while this access is inactive (suspended / terminated).
    pub within: Option<String>,
}

impl<R: Read, M: Map, C: Content> PullIn<R, M, C> {
    pub fn run<S: Store>(&self, store: &mut S) -> Result<usize, IntegrationError> {
        if let Some(access_id) = &self.within {
            if !store.access_active(access_id) {
                return Ok(0);
            }
        }
        let last = store.bookmark(&self.id);
        let since = effective_since(last, self.operation.overlap());
        let dtos = self
            .operation
            .call(since)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;
        let mut applied = 0usize;
        for dto in dtos {
            let pos = self.operation.position(&dto);
            let domain = self
                .mapping
                .map_in(&dto)
                .map_err(|e| e.into_integration_error(Phase::Transfer))?;
            store.transaction(|txn| {
                self.content
                    .apply(&domain)
                    .map_err(|e| e.into_integration_error(Phase::Transfer))?;
                txn.set_bookmark(&self.id, pos);
                Ok::<(), IntegrationError>(())
            })?;
            applied += 1;
        }
        Ok(applied)
    }
}