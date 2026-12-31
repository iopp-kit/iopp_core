"""Transfer-phase interaction runners."""

from __future__ import annotations

from dataclasses import dataclass
from datetime import timedelta

from kernel.errors import IntegrationError
from kernel.integration import (
    Incoming,
    Read,
    Write,
    client_error_to_integration,
    content_error_to_integration,
    mapping_error_to_integration,
)
from kernel.service.interaction.vocabulary import Phase
from kernel.service.store.port import Bookmark, RowDisposition, Store


@dataclass(slots=True)
class PullIn[R, M, C]:
    id: str
    operation: R
    mapping: M
    content: C

    def run(self, store: Store) -> int:
        last = store.bookmark(self.id)
        overlap: Bookmark = self.operation.overlap()
        since = (last - overlap) if last is not None else None
        try:
            dtos = self.operation.call(since)
        except Exception as exc:
            if isinstance(exc, IntegrationError):
                raise
            raise client_error_to_integration(exc, Phase.TRANSFER) from exc
        applied = 0
        for dto in dtos:
            pos = self.operation.position(dto)
            try:
                domain = self.mapping.map_in(dto)
            except Exception as exc:
                raise mapping_error_to_integration(exc, Phase.TRANSFER) from exc
            try:

                def _txn(txn) -> None:
                    try:
                        self.content.apply(domain)
                    except Exception as apply_exc:
                        raise content_error_to_integration(apply_exc, Phase.TRANSFER) from apply_exc
                    txn.set_bookmark(self.id, pos)

                store.transaction(_txn)
            except IntegrationError:
                raise
            applied += 1
        return applied


@dataclass(slots=True)
class PushIn[I, M, C]:
    id: str
    operation: I
    mapping: M
    content: C

    def receive(
        self, store: Store, body: bytes, headers: list[tuple[str, str]]
    ) -> bool:
        try:
            message_id = self.operation.verify(body, headers)
        except Exception as exc:
            raise client_error_to_integration(exc, Phase.TRANSFER) from exc
        return store.add_to_inbox(self.id, message_id, body)

    def run(self, store: Store) -> int:
        rows = store.claim_inbox(self.id, 32)
        processed = 0
        for row in rows:
            try:
                parsed = self.operation.parse(row.data)
            except Exception as exc:
                raise client_error_to_integration(exc, Phase.TRANSFER) from exc
            fetch = getattr(self.operation, "fetch", None)
            if fetch is not None:
                try:
                    enriched = fetch(parsed)
                except Exception as exc:
                    raise client_error_to_integration(exc, Phase.TRANSFER) from exc
                if enriched is not None:
                    parsed = enriched
            try:
                domain = self.mapping.map_in(parsed)
                disposition = RowDisposition.FINISHED
                try:
                    self.content.apply(domain)
                except Exception:
                    disposition = RowDisposition.QUARANTINE
            except Exception:
                disposition = RowDisposition.QUARANTINE

            def _txn(txn) -> None:
                txn.finish_inbox(self.id, row.message_id, disposition)

            store.transaction(_txn)
            processed += 1
        return processed


@dataclass(slots=True)
class PushOut[W, M, C]:
    id: str
    operation: W
    mapping: M
    content: C

    def enqueue(self, store: Store, domain: bytes) -> int:
        key = self.content.outbound_key(domain)
        return store.enqueue_outbox(self.id, key, domain)

    def run(self, store: Store, lease: timedelta) -> int:
        rows = store.claim_outbox(self.id, 32, lease)
        sent = 0
        for row in rows:
            if row.age > self.operation.key_lifetime():
                disposition = RowDisposition.NEEDS_CHECK
            else:
                try:
                    wire = self.mapping.map_out(row.data)
                    reply = self.operation.call(wire, row.key)
                    self.content.confirm(reply)
                    disposition = RowDisposition.FINISHED
                except Exception:
                    disposition = RowDisposition.RETRY_LATER

            def _txn(txn) -> None:
                txn.finish_outbox(self.id, row.row_id, disposition)

            store.transaction(_txn)
            sent += 1
        return sent


@dataclass(slots=True)
class PullOut:
    """Blueprint pull-out interaction — runner deferred (feature 041 stub)."""

    id: str

    def run(self, _store: Store) -> int:
        raise NotImplementedError("pull_out runner deferred; see specs/kernel/041-kernel-python-service")