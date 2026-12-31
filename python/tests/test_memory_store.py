import pytest

from kernel.service.store import InMemoryStore


def test_duplicate_inbox_id_is_idempotent() -> None:
    store = InMemoryStore()
    assert store.add_to_inbox("svc", "m1", b"a")
    assert not store.add_to_inbox("svc", "m1", b"b")
    rows = store.claim_inbox("svc", 10)
    assert len(rows) == 1
    assert rows[0].data == b"a"


def test_late_webhook_ack_before_process() -> None:
    store = InMemoryStore()
    assert store.add_to_inbox("svc", "late", b"body")
    assert store.bookmark("svc") is None
    rows = store.claim_inbox("svc", 1)
    assert rows[0].message_id == "late"


def test_nested_access_requires_parent() -> None:
    from kernel.errors import StoreError

    store = InMemoryStore()
    with pytest.raises(StoreError) as err:
        store.save_access("child", b"x", None, "parent")
    assert err.value.code == "parent_access_missing"