"""Blueprint phase, transmission, initiation, and direction names."""

from __future__ import annotations

from enum import Enum


class Phase(str, Enum):
    DISCOVERY = "discovery"
    ESTABLISHMENT = "establishment"
    TRANSFER = "transfer"
    CONFIRMATION = "confirmation"
    TERMINATION = "termination"


class Transmission(str, Enum):
    INBOUND = "inbound"
    OUTBOUND = "outbound"


class Initiation(str, Enum):
    PULL = "pull"
    PUSH = "push"


class Starter(str, Enum):
    SELF = "self"
    PEER = "peer"


# Legacy kit manifest labels → blueprint direction slugs (provider migration).
LEGACY_LABEL_TO_DIRECTION: dict[str, str] = {
    "pull": "pull_in",
    "receive": "push_in",
    "push": "push_out",
    "serve": "pull_out",
}


def direction_name(transmission: Transmission, initiation: Initiation) -> str:
    match (transmission, initiation):
        case (Transmission.INBOUND, Initiation.PULL):
            return "pull_in"
        case (Transmission.INBOUND, Initiation.PUSH):
            return "push_in"
        case (Transmission.OUTBOUND, Initiation.PUSH):
            return "push_out"
        case (Transmission.OUTBOUND, Initiation.PULL):
            return "pull_out"
    raise AssertionError("unreachable")


def who_starts(transmission: Transmission, initiation: Initiation) -> Starter:
    match (transmission, initiation):
        case (Transmission.INBOUND, Initiation.PULL):
            return Starter.SELF
        case (Transmission.INBOUND, Initiation.PUSH):
            return Starter.PEER
        case (Transmission.OUTBOUND, Initiation.PUSH):
            return Starter.SELF
        case (Transmission.OUTBOUND, Initiation.PULL):
            return Starter.PEER
    raise AssertionError("unreachable")