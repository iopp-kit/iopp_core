"""Access orchestration for establishment."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Generic, TypeVar

from kernel.errors import StoreError, store_error_to_integration
from kernel.integration import Admit, Setup, client_error_to_integration
from kernel.service.interaction.vocabulary import Phase
from kernel.service.store.port import AccessEndReason, Store

S = TypeVar("S", bound=Setup)
A = TypeVar("A", bound=Admit)


@dataclass(slots=True)
class Access(Generic[S]):
    id: str
    operation: S
    within: str | None = None

    def ensure(self, store: Store) -> None:
        if store.access_active(self.id):
            return
        if self.within is not None and not store.access_active(self.within):
            raise store_error_to_integration(StoreError.parent_access_missing())
        try:
            result, expires = self.operation.call()
        except Exception as exc:
            raise client_error_to_integration(exc, Phase.ESTABLISHMENT) from exc
        try:
            store.save_access(self.id, result, expires, self.within)
        except StoreError as err:
            raise store_error_to_integration(err) from err

    def maybe_renew(self, store: Store, current_result: bytes) -> None:
        renew_before = self.operation.renew_before()
        if not store.expires_within(self.id, renew_before):
            return
        renewed = self.operation.renew(current_result)
        if renewed is None:
            return
        result, expires = renewed
        store.renew_access(self.id, result, expires)

    def terminate(self, store: Store, reason: AccessEndReason) -> None:
        material = store.access_material(self.id)
        if material is not None:
            end_hook = getattr(self.operation, "end", None)
            if end_hook is not None:
                try:
                    end_hook(material)
                except Exception as exc:
                    raise client_error_to_integration(exc, Phase.ESTABLISHMENT) from exc
        store.end_access(self.id, reason)


@dataclass(slots=True)
class PeerAccess(Generic[A]):
    """Peer-initiated establishment (admit)."""

    id: str
    operation: A
    within: str | None = None

    def receive(
        self, store: Store, body: bytes, headers: list[tuple[str, str]]
    ) -> None:
        try:
            peer = self.operation.verify(body, headers)
            result, expires = self.operation.call(peer, body)
        except Exception as exc:
            raise client_error_to_integration(exc, Phase.ESTABLISHMENT) from exc
        try:
            store.save_access(self.id, result, expires, self.within)
        except StoreError as err:
            raise store_error_to_integration(err) from err

    def revoke(self, store: Store, reason: AccessEndReason) -> None:
        material = store.access_material(self.id)
        if material is not None:
            try:
                self.operation.end(material)
            except Exception as exc:
                raise client_error_to_integration(exc, Phase.ESTABLISHMENT) from exc
        store.end_access(self.id, reason)