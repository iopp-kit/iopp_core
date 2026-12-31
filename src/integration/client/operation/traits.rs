//! Provider-shaped client hooks (no I/O in kernel).

use std::time::{Duration, SystemTime};

use crate::integration::client::encoding::FormatId;
use crate::integration::client::ClientError;
/// Pull bookmark position (opaque to client; store owns persistence).
pub type Bookmark = u64;

pub trait Setup: Send + Sync {
    fn renew_before(&self) -> Duration;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn call(&self) -> Result<(Vec<u8>, Option<SystemTime>), ClientError>;
    fn renew(&self, _current: &[u8]) -> Result<Option<(Vec<u8>, Option<SystemTime>)>, ClientError> {
        Ok(None)
    }
    fn end(&self, _result: &[u8]) -> Result<(), ClientError> {
        Ok(())
    }
}

pub trait Admit: Send + Sync {
    fn route(&self) -> &'static str;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, ClientError>;
    fn call(
        &self,
        peer: &str,
        body: &[u8],
    ) -> Result<(Vec<u8>, Option<SystemTime>), ClientError>;
    fn end(&self, _result: &[u8]) -> Result<(), ClientError> {
        Ok(())
    }
}

pub trait Read: Send + Sync {
    fn overlap(&self) -> Bookmark;
    fn call(&self, since: Option<Bookmark>) -> Result<Vec<Vec<u8>>, ClientError>;
    fn position(&self, dto: &[u8]) -> Bookmark;
}

pub trait Incoming: Send + Sync {
    fn route(&self) -> &'static str;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, ClientError>;
    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError>;
    /// Enrichment after inbox claim, before mapping (e.g. id-only webhook).
    fn fetch(&self, _parsed: &[u8]) -> Result<Option<Vec<u8>>, ClientError> {
        Ok(None)
    }
}

pub trait Write: Send + Sync {
    fn key_lifetime(&self) -> Duration;
    fn call(&self, mapped: &[u8], idempotency_key: &str) -> Result<Vec<u8>, ClientError>;
}