from kernel import (
    Initiation,
    LEGACY_LABEL_TO_DIRECTION,
    Starter,
    Transmission,
    direction_name,
    who_starts,
)


def test_direction_slugs() -> None:
    assert direction_name(Transmission.INBOUND, Initiation.PULL) == "pull_in"
    assert direction_name(Transmission.OUTBOUND, Initiation.PULL) == "pull_out"


def test_who_starts_four_combinations() -> None:
    assert who_starts(Transmission.INBOUND, Initiation.PULL) == Starter.SELF
    assert who_starts(Transmission.INBOUND, Initiation.PUSH) == Starter.PEER
    assert who_starts(Transmission.OUTBOUND, Initiation.PUSH) == Starter.SELF
    assert who_starts(Transmission.OUTBOUND, Initiation.PULL) == Starter.PEER


def test_legacy_manifest_labels() -> None:
    assert LEGACY_LABEL_TO_DIRECTION["receive"] == "push_in"
    assert LEGACY_LABEL_TO_DIRECTION["serve"] == "pull_out"