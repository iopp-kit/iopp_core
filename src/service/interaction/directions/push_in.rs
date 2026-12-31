//! Push in: peer pushes; transfer phase; inbound transmission; push initiation.

use crate::integration::client::operation::Incoming;
use crate::integration::domain::Content;
use crate::service::store::{RowDisposition, Store};

#[derive(Debug, Clone)]
pub struct PushIn<I, C> {
    pub id: String,
    pub operation: I,
    pub content: C,
}

impl<I: Incoming, C: Content> PushIn<I, C> {
    /// Fast ack path: durable inbox insert before heavy work.
    pub fn receive<St: Store>(
        &self,
        store: &mut St,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<bool, String> {
        let message_id = self.operation.verify(body, headers)?;
        let added = store.add_to_inbox(&self.id, &message_id, body);
        Ok(added)
    }

    pub fn run<S: Store>(&self, store: &mut S) -> Result<usize, String> {
        let rows = store.claim_inbox(&self.id, 32);
        let mut processed = 0usize;
        for row in rows {
            let parsed = self.operation.parse(&row.data);
            let outcome = self.content.apply(parsed);
            let disposition = match outcome {
                Ok(()) => RowDisposition::Finished,
                Err(_) => RowDisposition::Quarantine,
            };
            store.transaction(|txn| {
                txn.finish_inbox(&self.id, &row.message_id, disposition);
            });
            processed += 1;
        }
        Ok(processed)
    }
}