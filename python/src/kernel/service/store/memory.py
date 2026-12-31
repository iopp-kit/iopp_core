"""In-memory Store for tests and sans-I/O scenarios."""

from __future__ import annotations

from dataclasses import dataclass, field
from datetime import datetime, timedelta, timezone
from typing import Callable, TypeVar

from kernel.errors import StoreError
from kernel.service.store.port import (
    AccessEndReason,
    Bookmark,
    InboxRow,
    OutboxRow,
    RowDisposition,
    Store,
    StoreTransaction,
)

T = TypeVar("T")


@dataclass
class _ServiceState:
    bookmark: Bookmark | None = None
    inbox_pending: list[InboxRow] = field(default_factory=list)
    inbox_seen: set[str] = field(default_factory=set)
    outbox: list[_OutboxRowInternal] = field(default_factory=list)
    next_outbox_id: int = 0


@dataclass
class _OutboxRowInternal:
    row_id: int
    key: str
    data: bytes
    first_enqueued: datetime
    attempts: int
    leased_until: datetime | None


@dataclass
class _AccessRow:
    result: bytes
    expires_at: datetime | None
    parent: str | None
    active: bool = True


class _MemTxn(StoreTransaction):
    def __init__(self, store: InMemoryStore) -> None:
        self._store = store

    def set_bookmark(self, service_id: str, position: Bookmark) -> None:
        self._store._service(service_id).bookmark = position

    def finish_inbox(
        self, service_id: str, message_id: str, disposition: RowDisposition
    ) -> None:
        svc = self._store._service(service_id)
        if disposition == RowDisposition.QUARANTINE:
            return
        svc.inbox_pending = [r for r in svc.inbox_pending if r.message_id != message_id]

    def finish_outbox(self, service_id: str, row_id: int, disposition: RowDisposition) -> None:
        svc = self._store._service(service_id)
        for row in svc.outbox:
            if row.row_id == row_id:
                row.leased_until = None
                if disposition == RowDisposition.FINISHED:
                    svc.outbox = [r for r in svc.outbox if r.row_id != row_id]
                break


class InMemoryStore(Store):
    def __init__(self, *, now: datetime | None = None) -> None:
        self._now = now or datetime.fromtimestamp(0, tz=timezone.utc)
        self._services: dict[str, _ServiceState] = {}
        self._access: dict[str, _AccessRow] = {}

    def set_now(self, now: datetime) -> None:
        self._now = now

    def _service(self, service_id: str) -> _ServiceState:
        if service_id not in self._services:
            self._services[service_id] = _ServiceState()
        return self._services[service_id]

    def transaction(self, fn: Callable[[StoreTransaction], T]) -> T:
        return fn(_MemTxn(self))

    def bookmark(self, service_id: str) -> Bookmark | None:
        svc = self._services.get(service_id)
        return svc.bookmark if svc else None

    def add_to_inbox(self, service_id: str, message_id: str, data: bytes) -> bool:
        svc = self._service(service_id)
        if message_id in svc.inbox_seen:
            return False
        svc.inbox_seen.add(message_id)
        svc.inbox_pending.append(InboxRow(message_id=message_id, data=data))
        return True

    def claim_inbox(self, service_id: str, limit: int) -> list[InboxRow]:
        svc = self._service(service_id)
        out: list[InboxRow] = []
        while svc.inbox_pending and len(out) < limit:
            out.append(svc.inbox_pending.pop(0))
        return out

    def save_access(
        self,
        access_id: str,
        result: bytes,
        expires_at: datetime | None,
        parent: str | None,
    ) -> None:
        if parent is not None and not self.access_active(parent):
            raise StoreError.parent_access_missing()
        if access_id in self._access:
            raise StoreError.duplicate_access()
        self._access[access_id] = _AccessRow(
            result=result, expires_at=expires_at, parent=parent, active=True
        )

    def renew_access(
        self, access_id: str, result: bytes, expires_at: datetime | None
    ) -> None:
        row = self._access.get(access_id)
        if row:
            row.result = result
            row.expires_at = expires_at

    def end_access(self, access_id: str, reason: AccessEndReason) -> None:
        del reason
        row = self._access.get(access_id)
        if row:
            row.active = False

    def access_material(self, access_id: str) -> bytes | None:
        row = self._access.get(access_id)
        if row and row.active:
            return row.result
        return None

    def access_active(self, access_id: str) -> bool:
        row = self._access.get(access_id)
        return bool(row and row.active)

    def expires_within(self, access_id: str, within: timedelta) -> bool:
        row = self._access.get(access_id)
        if not row or not row.expires_at:
            return False
        remaining = row.expires_at - self._now
        return remaining <= within

    def enqueue_outbox(self, service_id: str, key: str, data: bytes) -> int:
        svc = self._service(service_id)
        row_id = svc.next_outbox_id
        svc.next_outbox_id += 1
        svc.outbox.append(
            _OutboxRowInternal(
                row_id=row_id,
                key=key,
                data=data,
                first_enqueued=self._now,
                attempts=0,
                leased_until=None,
            )
        )
        return row_id

    def claim_outbox(self, service_id: str, limit: int, lease: timedelta) -> list[OutboxRow]:
        svc = self._service(service_id)
        lease_end = self._now + lease
        claimed: list[OutboxRow] = []
        for row in svc.outbox:
            if len(claimed) >= limit:
                break
            if row.leased_until and row.leased_until > self._now:
                continue
            row.leased_until = lease_end
            row.attempts += 1
            age = self._now - row.first_enqueued
            claimed.append(
                OutboxRow(
                    row_id=row.row_id,
                    key=row.key,
                    data=row.data,
                    age=age,
                    attempts=row.attempts,
                )
            )
        return claimed