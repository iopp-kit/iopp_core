//! Transport-kit failure projection (sublayer + phase).

use crate::error::ProtocolError;
use crate::failure::Failure;
use super::phase::{is_transport_phase, TransportPhase};
use super::vocabulary::TransportSublayer;

/// Protocol kits that own a transport sublayer implement this for blueprint [`Failure`] projection.
pub trait TransportKitError: ProtocolError {
    fn transport_sublayer(&self) -> TransportSublayer;

    fn transport_phase(&self) -> TransportPhase;

    fn transport_failure(&self) -> Failure {
        let phase = self.transport_phase();
        debug_assert!(
            is_transport_phase(phase),
            "transport failures must not use confirmation phase"
        );
        Failure::from_classified(
            &self.classified(),
            self.transport_sublayer().to_failure_sublayer(),
            phase.into(),
        )
    }
}

/// Map a [`WireFault`] plus kit protocol into classified failure phase for timeouts during discovery.
pub fn wire_fault_phase(fault: &super::wire_fault::WireFault) -> TransportPhase {
    match fault {
        super::wire_fault::WireFault::Timeout { .. } => TransportPhase::Transfer,
        super::wire_fault::WireFault::Transient { .. } | super::wire_fault::WireFault::Adapter { .. } => {
            TransportPhase::Transfer
        }
    }
}