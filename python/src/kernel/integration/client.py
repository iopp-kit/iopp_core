"""Integration-layer protocols (client operations, mapping, domain)."""

from __future__ import annotations

from dataclasses import dataclass
from datetime import datetime, timedelta
from typing import Protocol

from kernel.errors import (
    Failure,
    FailureKind,
    IntegrationError,
    Recovery,
    Sublayer,
)
from kernel.service.interaction.vocabulary import Phase
from kernel.service.store.port import Bookmark


class ClientError(Exception):
    """Wire/client failure before classification."""

    def __init__(self, kind: FailureKind, detail: str = "") -> None:
        super().__init__(detail)
        self.kind = kind
        self.detail = detail

    @staticmethod
    def unauthenticated(detail: str = "") -> ClientError:
        return ClientError(FailureKind.UNAUTHENTICATED, detail)


def client_error_to_integration(err: BaseException, phase: Phase) -> IntegrationError:
    if isinstance(err, IntegrationError):
        return err
    if not isinstance(err, ClientError):
        return IntegrationError(
            Failure(
                sublayer=Sublayer.OPERATION,
                phase=phase,
                kind=FailureKind.BAD_DATA,
                recovery=Recovery.STOP,
                detail=str(err),
            )
        )
    recovery = (
        Recovery.STOP
        if err.kind in (FailureKind.UNAUTHENTICATED, FailureKind.BAD_DATA)
        else Recovery.RETRY
    )
    return IntegrationError(
        Failure(
            sublayer=Sublayer.OPERATION,
            phase=phase,
            kind=err.kind,
            recovery=recovery,
            detail=err.detail,
        )
    )


class MappingError(Exception):
    def __init__(self, detail: str) -> None:
        super().__init__(detail)
        self.detail = detail


class ContentError(Exception):
    def __init__(self, detail: str) -> None:
        super().__init__(detail)
        self.detail = detail


def mapping_error_to_integration(err: BaseException, phase: Phase) -> IntegrationError:
    detail = err.detail if isinstance(err, MappingError) else str(err)
    return IntegrationError(
        Failure(
            sublayer=Sublayer.MAPPING,
            phase=phase,
            kind=FailureKind.BAD_DATA,
            recovery=Recovery.STOP,
            detail=detail,
        )
    )


def content_error_to_integration(err: BaseException, phase: Phase) -> IntegrationError:
    detail = err.detail if isinstance(err, ContentError) else str(err)
    return IntegrationError(
        Failure(
            sublayer=Sublayer.DOMAIN,
            phase=phase,
            kind=FailureKind.BAD_DATA,
            recovery=Recovery.STOP,
            detail=detail,
        )
    )


class Map(Protocol):
    def map_in(self, wire: bytes) -> bytes: ...

    def map_out(self, domain: bytes) -> bytes: ...


@dataclass(frozen=True, slots=True)
class IdentityMap:
    def map_in(self, wire: bytes) -> bytes:
        return wire

    def map_out(self, domain: bytes) -> bytes:
        return domain


class Content(Protocol):
    def apply(self, payload: bytes) -> None: ...

    def outbound_key(self, payload: bytes) -> str: ...

    def confirm(self, reply: bytes) -> None: ...


class Read(Protocol):
    def overlap(self) -> Bookmark: ...

    def call(self, since: Bookmark | None) -> list[bytes]: ...

    def position(self, dto: bytes) -> Bookmark: ...


class Incoming(Protocol):
    def verify(self, body: bytes, headers: list[tuple[str, str]]) -> str: ...

    def parse(self, body: bytes) -> bytes: ...

    def fetch(self, parsed: bytes) -> bytes | None: ...


class Write(Protocol):
    def key_lifetime(self) -> timedelta: ...

    def call(self, mapped: bytes, key: str) -> bytes: ...


class Setup(Protocol):
    def renew_before(self) -> timedelta: ...

    def call(self) -> tuple[bytes, datetime | None]: ...

    def renew(self, current: bytes) -> tuple[bytes, datetime | None] | None: ...

    def end(self, result: bytes) -> None: ...


class Admit(Protocol):
    def verify(self, body: bytes, headers: list[tuple[str, str]]) -> str: ...

    def call(self, peer: str, body: bytes) -> tuple[bytes, datetime | None]: ...

    def end(self, result: bytes) -> None: ...