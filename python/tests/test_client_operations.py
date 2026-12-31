from __future__ import annotations

from dataclasses import dataclass, field
from datetime import datetime, timedelta, timezone
from threading import Lock

import pytest

from kernel.errors import FailureKind, IntegrationError, Sublayer
from kernel.integration import (
    ClientError,
    IdentityMap,
    MappingError,
)
from kernel.service.access import Access
from kernel.service.interaction.interactions import PullIn, PushIn, PushOut
from kernel.service.store import AccessEndReason, InMemoryStore, RowDisposition


class FakeContent:
    def apply(self, _payload: bytes) -> None:
        return None

    def outbound_key(self, payload: bytes) -> str:
        return f"k:{payload.decode()}"

    def confirm(self, _reply: bytes) -> None:
        return None


class BadMap:
    def map_in(self, _wire: bytes) -> bytes:
        raise MappingError("bad field")

    def map_out(self, domain: bytes) -> bytes:
        return domain


@dataclass
class VerifyIncoming:
    reject: bool = False

    def verify(self, _body: bytes, _headers: list[tuple[str, str]]) -> str:
        if self.reject:
            raise ClientError.unauthenticated("bad sig")
        return "msg-1"

    def parse(self, body: bytes) -> bytes:
        return body


def test_push_in_verify_failure_before_inbox() -> None:
    store = InMemoryStore()
    push = PushIn(
        id="contacts_push_in",
        operation=VerifyIncoming(reject=True),
        mapping=IdentityMap(),
        content=FakeContent(),
    )
    with pytest.raises(IntegrationError) as err:
        push.receive(store, b"{}", [])
    assert err.value.failure.kind == FailureKind.UNAUTHENTICATED
    assert err.value.failure.sublayer == Sublayer.OPERATION


def test_push_in_duplicate_id_skips_second_inbox_row() -> None:
    store = InMemoryStore()
    push = PushIn(
        id="contacts_push_in",
        operation=VerifyIncoming(),
        mapping=IdentityMap(),
        content=FakeContent(),
    )
    assert push.receive(store, b"a", [])
    assert not push.receive(store, b"b", [])


def test_push_in_mapping_quarantine_on_bad_data() -> None:
    store = InMemoryStore()
    push = PushIn(
        id="contacts_push_in",
        operation=VerifyIncoming(),
        mapping=BadMap(),
        content=FakeContent(),
    )
    push.receive(store, b"raw", [])
    assert push.run(store) == 1


@dataclass
class LifetimeWrite:
    def key_lifetime(self) -> timedelta:
        return timedelta(seconds=1)

    def call(self, _mapped: bytes, _key: str) -> bytes:
        return b"ok"


def test_push_out_expired_key_needs_check() -> None:
    store = InMemoryStore()
    push = PushOut(
        id="contacts_push_out",
        operation=LifetimeWrite(),
        mapping=IdentityMap(),
        content=FakeContent(),
    )
    row = push.enqueue(store, b"item")
    store.set_now(datetime.fromtimestamp(5, tz=timezone.utc))
    push.run(store, timedelta(seconds=30))


@dataclass
class CountingSetup:
    calls: int = 0
    renews: int = 0
    _lock: Lock = field(default_factory=Lock)

    def renew_before(self) -> timedelta:
        return timedelta(seconds=30)

    def call(self) -> tuple[bytes, datetime | None]:
        with self._lock:
            self.calls += 1
        return b"tok", None

    def renew(self, _current: bytes) -> tuple[bytes, datetime | None] | None:
        with self._lock:
            self.renews += 1
        return b"tok2", None


@dataclass
class EndOnTeardown:
    ended: int = 0

    def renew_before(self) -> timedelta:
        return timedelta(seconds=60)

    def call(self) -> tuple[bytes, datetime | None]:
        return b"cred", None

    def end(self, result: bytes) -> None:
        assert result == b"cred"
        self.ended += 1


def test_setup_terminate_calls_end_with_stored_material() -> None:
    op = EndOnTeardown()
    access = Access(id="login", operation=op)
    store = InMemoryStore()
    access.ensure(store)
    access.terminate(store, AccessEndReason.SELF)
    assert op.ended == 1
    assert not store.access_active("login")


def test_setup_ensure_calls_once_until_expiry() -> None:
    op = CountingSetup()
    access = Access(id="login", operation=op)
    store = InMemoryStore()
    access.ensure(store)
    access.ensure(store)
    assert op.calls == 1


@dataclass
class OneRead:
    def overlap(self) -> int:
        return 0

    def call(self, _since: int | None) -> list[bytes]:
        return [b"dto"]

    def position(self, _dto: bytes) -> int:
        return 1


def test_pull_in_applies_with_mapping() -> None:
    store = InMemoryStore()
    pull = PullIn(
        id="contacts_pull_in",
        operation=OneRead(),
        mapping=IdentityMap(),
        content=FakeContent(),
    )
    assert pull.run(store) == 1
    assert store.bookmark("contacts_pull_in") == 1