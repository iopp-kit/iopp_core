//! In-memory [`Store`] for tests and sans-I/O scenario validation.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, SystemTime};

use super::port::{
    AccessEndReason, Bookmark, InboxRow, OutboxRow, RowDisposition, Store, StoreError,
    StoreTransaction,
};

#[derive(Default)]
struct ServiceState {
    bookmark: Option<Bookmark>,
    inbox_pending: VecDeque<InboxRow>,
    inbox_seen: HashSet<String>,
    outbox: Vec<OutboxRowInternal>,
    next_outbox_id: u64,
}

struct OutboxRowInternal {
    row_id: u64,
    key: String,
    data: Vec<u8>,
    first_enqueued: SystemTime,
    attempts: u32,
    leased_until: Option<SystemTime>,
}

#[derive(Default)]
struct AccessRow {
    result: Vec<u8>,
    expires_at: Option<SystemTime>,
    parent: Option<String>,
    active: bool,
}

/// Reference store with injectable time.
pub struct InMemoryStore {
    now: SystemTime,
    services: HashMap<String, ServiceState>,
    access: HashMap<String, AccessRow>,
}

impl Default for InMemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryStore {
    pub fn new() -> Self {
        Self {
            now: SystemTime::UNIX_EPOCH,
            services: HashMap::new(),
            access: HashMap::new(),
        }
    }

    pub fn set_now(&mut self, now: SystemTime) {
        self.now = now;
    }

    fn service(&mut self, id: &str) -> &mut ServiceState {
        self.services.entry(id.to_string()).or_default()
    }
}

struct MemTxn<'a> {
    store: &'a mut InMemoryStore,
}

impl StoreTransaction for MemTxn<'_> {
    fn set_bookmark(&mut self, service_id: &str, position: Bookmark) {
        self.store.service(service_id).bookmark = Some(position);
    }

    fn finish_inbox(&mut self, service_id: &str, message_id: &str, disposition: RowDisposition) {
        let service = self.store.service(service_id);
        if disposition == RowDisposition::Quarantine {
            return;
        }
        service.inbox_pending.retain(|r| r.message_id != message_id);
    }

    fn finish_outbox(&mut self, service_id: &str, row_id: u64, disposition: RowDisposition) {
        let service = self.store.service(service_id);
        if let Some(row) = service.outbox.iter_mut().find(|r| r.row_id == row_id) {
            row.leased_until = None;
            if disposition == RowDisposition::Finished {
                service.outbox.retain(|r| r.row_id != row_id);
            }
        }
    }
}

impl Store for InMemoryStore {
    fn transaction<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut dyn StoreTransaction) -> R,
    {
        f(&mut MemTxn { store: self })
    }

    fn bookmark(&self, service_id: &str) -> Option<Bookmark> {
        self.services.get(service_id).and_then(|s| s.bookmark)
    }

    fn add_to_inbox(&mut self, service_id: &str, message_id: &str, data: &[u8]) -> bool {
        let service = self.service(service_id);
        if service.inbox_seen.contains(message_id) {
            return false;
        }
        service.inbox_seen.insert(message_id.to_string());
        service.inbox_pending.push_back(InboxRow {
            message_id: message_id.to_string(),
            data: data.to_vec(),
        });
        true
    }

    fn claim_inbox(&mut self, service_id: &str, limit: usize) -> Vec<InboxRow> {
        let service = self.service(service_id);
        let mut out = Vec::new();
        while out.len() < limit {
            let Some(row) = service.inbox_pending.pop_front() else {
                break;
            };
            out.push(row);
        }
        out
    }

    fn save_access(
        &mut self,
        id: &str,
        result: &[u8],
        expires_at: Option<SystemTime>,
        parent: Option<&str>,
    ) -> Result<(), StoreError> {
        if let Some(parent_id) = parent {
            if !self.access_active(parent_id) {
                return Err(StoreError::ParentAccessMissing);
            }
        }
        if self.access.contains_key(id) {
            return Err(StoreError::DuplicateAccess);
        }
        self.access.insert(
            id.to_string(),
            AccessRow {
                result: result.to_vec(),
                expires_at,
                parent: parent.map(str::to_string),
                active: true,
            },
        );
        Ok(())
    }

    fn renew_access(&mut self, id: &str, result: &[u8], expires_at: Option<SystemTime>) {
        if let Some(row) = self.access.get_mut(id) {
            row.result = result.to_vec();
            row.expires_at = expires_at;
        }
    }

    fn end_access(&mut self, id: &str, _reason: AccessEndReason) {
        if let Some(row) = self.access.get_mut(id) {
            row.active = false;
        }
    }

    fn access_material(&self, id: &str) -> Option<Vec<u8>> {
        self.access
            .get(id)
            .filter(|r| r.active)
            .map(|r| r.result.clone())
    }

    fn access_active(&self, id: &str) -> bool {
        self.access.get(id).is_some_and(|r| r.active)
    }

    fn expires_within(&self, id: &str, within: Duration) -> bool {
        let Some(row) = self.access.get(id) else {
            return false;
        };
        let Some(expires) = row.expires_at else {
            return false;
        };
        expires
            .duration_since(self.now)
            .map(|d| d <= within)
            .unwrap_or(true)
    }

    fn enqueue_outbox(&mut self, service_id: &str, key: &str, data: &[u8]) -> u64 {
        let now = self.now;
        let service = self.service(service_id);
        let row_id = service.next_outbox_id;
        service.next_outbox_id += 1;
        service.outbox.push(OutboxRowInternal {
            row_id,
            key: key.to_string(),
            data: data.to_vec(),
            first_enqueued: now,
            attempts: 0,
            leased_until: None,
        });
        row_id
    }

    fn claim_outbox(&mut self, service_id: &str, limit: usize, lease: Duration) -> Vec<OutboxRow> {
        let now = self.now;
        let lease_end = now + lease;
        let service = self.service(service_id);
        let mut claimed = Vec::new();
        for row in &mut service.outbox {
            if claimed.len() >= limit {
                break;
            }
            let leased = row.leased_until.is_some_and(|until| until > now);
            if leased {
                continue;
            }
            row.leased_until = Some(lease_end);
            row.attempts += 1;
            let age = now
                .duration_since(row.first_enqueued)
                .unwrap_or(Duration::ZERO);
            claimed.push(OutboxRow {
                row_id: row.row_id,
                key: row.key.clone(),
                data: row.data.clone(),
                age,
                attempts: row.attempts,
            });
        }
        claimed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::store::port::Store;

    #[test]
    fn duplicate_inbox_id_is_idempotent() {
        let mut store = InMemoryStore::new();
        assert!(store.add_to_inbox("svc", "m1", b"a"));
        assert!(!store.add_to_inbox("svc", "m1", b"b"));
        let rows = store.claim_inbox("svc", 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].data, b"a");
    }

    #[test]
    fn late_webhook_ack_before_process() {
        let mut store = InMemoryStore::new();
        assert!(store.add_to_inbox("svc", "late", b"body"));
        assert!(store.bookmark("svc").is_none());
        let rows = store.claim_inbox("svc", 1);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].message_id, "late");
    }

    #[test]
    fn bookmark_advances_in_transaction() {
        let mut store = InMemoryStore::new();
        store.transaction(|txn| txn.set_bookmark("pull", 42));
        assert_eq!(store.bookmark("pull"), Some(42));
    }

    #[test]
    fn outbox_respects_key_lifetime_policy() {
        let mut store = InMemoryStore::new();
        store.set_now(SystemTime::UNIX_EPOCH);
        store.enqueue_outbox("out", "key-1", b"x");
        store.set_now(SystemTime::UNIX_EPOCH + Duration::from_secs(400));
        let rows = store.claim_outbox("out", 1, Duration::from_secs(30));
        assert_eq!(rows.len(), 1);
        assert!(rows[0].age > Duration::from_secs(300));
    }

    #[test]
    fn nested_access_requires_parent() {
        let mut store = InMemoryStore::new();
        assert!(matches!(
            store.save_access("child", b"", None, Some("parent")),
            Err(StoreError::ParentAccessMissing)
        ));
        store.save_access("parent", b"p", None, None).unwrap();
        store
            .save_access("child", b"c", None, Some("parent"))
            .unwrap();
        assert!(store.access_active("child"));
    }
}