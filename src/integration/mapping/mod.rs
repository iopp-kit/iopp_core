//! Pure mapping between provider client DTOs and domain types. No I/O or store access.

use crate::integration::client::ClientError;

/// Maps wire-shaped bytes ↔ domain-shaped bytes without I/O.
pub trait Map: Send + Sync {
    fn map_in(&self, wire: &[u8]) -> Result<Vec<u8>, MappingError>;
    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappingError {
    pub message: String,
}

impl MappingError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<MappingError> for ClientError {
    fn from(value: MappingError) -> Self {
        ClientError::bad_mapping(value.message)
    }
}

/// Pass-through mapping for tests and opaque payloads.
#[derive(Debug, Default, Clone, Copy)]
pub struct IdentityMap;

impl Map for IdentityMap {
    fn map_in(&self, wire: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(wire.to_vec())
    }

    fn map_out(&self, domain: &[u8]) -> Result<Vec<u8>, MappingError> {
        Ok(domain.to_vec())
    }
}