//! Pull in: self polls; transfer phase; inbound transmission; pull initiation.

use crate::integration::client::operation::Read;
use crate::integration::domain::Content;
use crate::service::store::{Bookmark, Store};

#[derive(Debug, Clone)]
pub struct PullIn<R, C> {
    pub id: String,
    pub operation: R,
    pub content: C,
}

impl<R: Read, C: Content> PullIn<R, C> {
    pub fn run<S: Store>(&self, store: &mut S) -> Result<usize, String> {
        let last = store.bookmark(&self.id);
        let since = last.map(|b| b.saturating_sub(self.operation.overlap()));
        let dtos = self.operation.call(since);
        let mut applied = 0usize;
        for dto in dtos {
            let pos = self.operation.position(&dto);
            store.transaction(|txn| {
                self.content
                    .apply(&dto)
                    .map_err(|e| e.message)?;
                txn.set_bookmark(&self.id, pos);
                Ok::<(), String>(())
            })?;
            applied += 1;
        }
        Ok(applied)
    }

    pub fn effective_since(last: Option<Bookmark>, overlap: Bookmark) -> Option<Bookmark> {
        last.map(|b| b.saturating_sub(overlap))
    }
}