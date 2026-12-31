//! Pull in: self polls; transfer phase; inbound transmission; pull initiation.

use crate::failure::IntegrationError;
use crate::integration::client::operation::Read;
use crate::integration::domain::Content;
use crate::integration::mapping::Map;
use crate::integration::client::ClientError;
use crate::service::store::{Bookmark, Store};
use crate::Phase;

#[derive(Debug, Clone)]
pub struct PullIn<R, M, C> {
    pub id: String,
    pub operation: R,
    pub mapping: M,
    pub content: C,
}

impl<R: Read, M: Map, C: Content> PullIn<R, M, C> {
    pub fn run<S: Store>(&self, store: &mut S) -> Result<usize, IntegrationError> {
        let last = store.bookmark(&self.id);
        let since = last.map(|b| b.saturating_sub(self.operation.overlap()));
        let dtos = self
            .operation
            .call(since)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;
        let mut applied = 0usize;
        for dto in dtos {
            let pos = self.operation.position(&dto);
            let domain = self.mapping.map_in(&dto).map_err(|e| {
                ClientError::from(e).into_integration_error(Phase::Transfer)
            })?;
            store.transaction(|txn| {
                self.content
                    .apply(&domain)
                    .map_err(|_| IntegrationError::new(
                        crate::failure::Failure {
                            sublayer: crate::failure::Sublayer::Domain,
                            phase: Phase::Transfer,
                            kind: crate::failure::FailureKind::BadData,
                            retry: crate::error::Recovery::Stop,
                            outcome_known: Some(true),
                            message: "content apply failed".into(),
                        },
                        None,
                    ))?;
                txn.set_bookmark(&self.id, pos);
                Ok::<(), IntegrationError>(())
            })?;
            applied += 1;
        }
        Ok(applied)
    }

    pub fn effective_since(last: Option<Bookmark>, overlap: Bookmark) -> Option<Bookmark> {
        last.map(|b| b.saturating_sub(overlap))
    }
}