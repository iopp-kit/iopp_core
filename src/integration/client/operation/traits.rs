//! Client operation hooks (provider-shaped, no I/O in kernel).

use std::time::SystemTime;

/// Pull bookmark position (opaque to the client; store owns persistence).
pub type Bookmark = u64;

pub trait Setup {
    fn call(&self) -> (Vec<u8>, Option<SystemTime>);
    fn renew(&self, _result: &[u8]) -> Option<(Vec<u8>, Option<SystemTime>)> {
        None
    }
}

pub trait Admit {
    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, String>;
    fn call(&self, peer: &str, body: &[u8]) -> (Vec<u8>, Option<SystemTime>);
}

pub trait Read {
    fn overlap(&self) -> Bookmark;
    fn call(&self, since: Option<Bookmark>) -> Vec<Vec<u8>>;
    fn position(&self, dto: &[u8]) -> Bookmark;
}

pub trait Incoming {
    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, String>;
    fn parse<'a>(&self, body: &'a [u8]) -> &'a [u8] {
        body
    }
}

pub trait Write {
    fn key_lifetime(&self) -> std::time::Duration;
    fn call(&self, mapped: &[u8], idempotency_key: &str) -> Result<Vec<u8>, String>;
}