//! Interaction phase: discovery, establishment, transfer, confirmation, termination.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Discovery,
    Establishment,
    Transfer,
    Confirmation,
    Termination,
}

impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Discovery => "discovery",
            Self::Establishment => "establishment",
            Self::Transfer => "transfer",
            Self::Confirmation => "confirmation",
            Self::Termination => "termination",
        }
    }
}

pub mod confirmation;
pub mod discovery;
pub mod establishment;
pub mod termination;