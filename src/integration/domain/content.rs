//! Domain content descriptor (apply / key / confirm semantics).

/// Describes one transferable content type in the provider domain.
pub trait Content: Send + Sync {
    /// Apply inbound payload to domain state (newer-wins ordering is provider-owned).
    fn apply(&self, payload: &[u8]) -> Result<(), ContentError>;

    /// Stable idempotency material for outbound writes.
    fn outbound_key(&self, payload: &[u8]) -> String;

    /// Optional confirmation after outbound reply.
    fn confirm(&self, _reply: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentError {
    pub message: String,
}