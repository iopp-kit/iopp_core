//! Push out: self pushes after local data changes; outbound + push initiation.

use crate::failure::IntegrationError;
use crate::integration::client::operation::Write;
use crate::integration::domain::Content;
use crate::integration::mapping::Map;
use crate::service::store::{RowDisposition, Store};
use crate::Phase;

use std::time::Duration;

#[derive(Debug, Clone)]
pub struct PushOut<W, M, C> {
    pub id: String,
    pub operation: W,
    pub mapping: M,
    pub content: C,
    /// When set, transfer relay is skipped while this access is inactive (suspended / terminated).
    pub within: Option<String>,
}

impl<W: Write, M: Map, C: Content> PushOut<W, M, C> {
    pub fn enqueue<S: Store>(&self, store: &mut S, domain: &[u8]) -> u64 {
        let key = self.content.outbound_key(domain);
        store.enqueue_outbox(&self.id, &key, domain)
    }

    pub fn run<S: Store>(&self, store: &mut S, lease: Duration) -> Result<usize, IntegrationError> {
        if let Some(access_id) = &self.within {
            if !store.access_active(access_id) {
                return Ok(0);
            }
        }
        let rows = store.claim_outbox(&self.id, 32, lease);
        let mut sent = 0usize;
        for row in rows {
            let disposition = if row.age > self.operation.key_lifetime() {
                RowDisposition::NeedsCheck
            } else {
                match self
                    .mapping
                    .map_out(&row.data)
                    .map_err(|e| e.into_integration_error(Phase::Transfer))
                    .and_then(|wire| {
                        self.operation
                            .call(&wire, &row.key)
                            .map_err(|e| e.into_integration_error(Phase::Transfer))
                    }) {
                    Ok(reply) => RowDisposition::AwaitingConfirm { reply },
                    Err(_) => RowDisposition::RetryLater,
                }
            };
            store.transaction(|txn| {
                txn.finish_outbox(&self.id, row.row_id, disposition);
            });
            sent += 1;
        }
        Ok(sent)
    }
}