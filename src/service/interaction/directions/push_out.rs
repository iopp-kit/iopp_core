//! Push out: self pushes after local data changes; outbound + push initiation.

use crate::integration::client::operation::Write;
use crate::service::store::{RowDisposition, Store};

use std::time::Duration;

#[derive(Debug, Clone)]
pub struct PushOut<W> {
    pub id: String,
    pub operation: W,
}

impl<W: Write> PushOut<W> {
    pub fn enqueue<S: Store>(&self, store: &mut S, mapped: &[u8], key: &str) -> u64 {
        store.enqueue_outbox(&self.id, key, mapped)
    }

    pub fn run<S: Store>(&self, store: &mut S, lease: Duration) -> Result<usize, String> {
        let rows = store.claim_outbox(&self.id, 32, lease);
        let mut sent = 0usize;
        for row in rows {
            let disposition = if row.age > self.operation.key_lifetime() {
                RowDisposition::NeedsCheck
            } else {
                match self.operation.call(&row.data, &row.key) {
                    Ok(_) => RowDisposition::Finished,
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