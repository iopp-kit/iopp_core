//! Access orchestration: establish, renew, peer admit, terminate.

use std::time::Duration;

use crate::integration::client::operation::{Admit, Setup};
use crate::service::store::{AccessEndReason, Store, StoreError};

#[derive(Debug, Clone)]
pub struct Access<S> {
    pub id: String,
    pub operation: S,
    pub within: Option<String>,
    pub renew_before: Duration,
}

impl<S: Setup> Access<S> {
    pub fn ensure<St: Store>(&self, store: &mut St) -> Result<(), StoreError> {
        if store.access_active(&self.id) {
            return Ok(());
        }
        if let Some(parent) = &self.within {
            if !store.access_active(parent) {
                return Err(StoreError::ParentAccessMissing);
            }
        }
        let (result, expires) = self.operation.call();
        store.save_access(
            &self.id,
            &result,
            expires,
            self.within.as_deref(),
        )?;
        Ok(())
    }

    pub fn maybe_renew<St: Store>(&self, store: &mut St, current_result: &[u8]) {
        if !store.expires_within(&self.id, self.renew_before) {
            return;
        }
        if let Some((result, expires)) = self.operation.renew(current_result) {
            store.renew_access(&self.id, &result, expires);
        }
    }
}

impl<A: Admit> Access<A> {
    pub fn receive<St: Store>(
        &self,
        store: &mut St,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<(), String> {
        let peer = self.operation.verify(body, headers)?;
        let (result, expires) = self.operation.call(&peer, body);
        store
            .save_access(&self.id, &result, expires, self.within.as_deref())
            .map_err(|e| format!("{e:?}"))?;
        Ok(())
    }
}

impl<S> Access<S> {
    pub fn terminate<St: Store>(&self, store: &mut St, reason: AccessEndReason) {
        store.end_access(&self.id, reason);
    }
}