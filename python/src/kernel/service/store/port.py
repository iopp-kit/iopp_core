"""Store port — opaque persistence for access, bookmarks, inbox, outbox."""

from __future__ import annotations

from dataclasses import dataclass
from datetime import datetime, timedelta
from enum import Enum
from typing import Callable, Protocol, TypeVar

T = TypeVar("T")

Bookmark = int


class AccessEndReason(str, Enum):
    SELF = "self"
    PEER = "peer"
    EXPIRED = "expired"
    LOST = "lost"


@dataclass(frozen=True, slots=True)
class InboxRow:
    message_id: str
    data: bytes


@dataclass(frozen=True, slots=True)
class OutboxRow:
    row_id: int
    key: str
    data: bytes
    age: timedelta
    attempts: int


class RowDisposition(str, Enum):
    FINISHED = "finished"
    RETRY_LATER = "retry_later"
    QUARANTINE = "quarantine"
    NEEDS_CHECK = "needs_check"


class StoreTransaction(Protocol):
    def set_bookmark(self, service_id: str, position: Bookmark) -> None: ...

    def finish_inbox(
        self, service_id: str, message_id: str, disposition: RowDisposition
    ) -> None: ...

    def finish_outbox(self, service_id: str, row_id: int, disposition: RowDisposition) -> None: ...


class Store(Protocol):
    def transaction(self, fn: Callable[[StoreTransaction], T]) -> T: ...

    def bookmark(self, service_id: str) -> Bookmark | None: ...

    def add_to_inbox(self, service_id: str, message_id: str, data: bytes) -> bool: ...

    def claim_inbox(self, service_id: str, limit: int) -> list[InboxRow]: ...

    def save_access(
        self,
        access_id: str,
        result: bytes,
        expires_at: datetime | None,
        parent: str | None,
    ) -> None: ...

    def renew_access(
        self, access_id: str, result: bytes, expires_at: datetime | None
    ) -> None: ...

    def end_access(self, access_id: str, reason: AccessEndReason) -> None: ...

    def access_material(self, access_id: str) -> bytes | None: ...

    def access_active(self, access_id: str) -> bool: ...

    def expires_within(self, access_id: str, within: timedelta) -> bool: ...

    def enqueue_outbox(self, service_id: str, key: str, data: bytes) -> int: ...

    def claim_outbox(
        self, service_id: str, limit: int, lease: timedelta
    ) -> list[OutboxRow]: ...