"""Classified failures (mirrors Rust kernel Failure / IntegrationError until full parity)."""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum

from kernel.service.interaction.vocabulary import Phase


class Sublayer(str, Enum):
    INTERACTION = "interaction"
    ACCESS = "access"
    STORE = "store"
    OPERATION = "operation"
    ENCODING = "encoding"
    MAPPING = "mapping"
    DOMAIN = "domain"


class FailureKind(str, Enum):
    UNAUTHENTICATED = "unauthenticated"
    BAD_DATA = "bad_data"
    TIMEOUT = "timeout"
    UNAVAILABLE = "unavailable"
    PERMANENT = "permanent"


class Recovery(str, Enum):
    STOP = "stop"
    RETRY = "retry"
    WAIT = "wait"


@dataclass(frozen=True, slots=True)
class Failure:
    sublayer: Sublayer
    phase: Phase
    kind: FailureKind
    recovery: Recovery
    outcome_known: bool = True
    detail: str = ""


@dataclass(slots=True)
class IntegrationError(Exception):
    failure: Failure

    def __str__(self) -> str:
        return f"{self.failure.sublayer}/{self.failure.phase}: {self.failure.kind} ({self.failure.detail})"


@dataclass(frozen=True, slots=True)
class StoreError(Exception):
    code: str

    @staticmethod
    def parent_access_missing() -> StoreError:
        return StoreError("parent_access_missing")

    @staticmethod
    def duplicate_access() -> StoreError:
        return StoreError("duplicate_access")


def store_error_to_integration(err: StoreError) -> IntegrationError:
    kind = FailureKind.PERMANENT if err.code == "duplicate_access" else FailureKind.BAD_DATA
    return IntegrationError(
        Failure(
            sublayer=Sublayer.STORE,
            phase=Phase.ESTABLISHMENT,
            kind=kind,
            recovery=Recovery.STOP,
            detail=err.code,
        )
    )