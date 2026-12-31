from kernel.errors import Failure, FailureKind, Recovery, Sublayer
from kernel.service.control import decide_recovery
from kernel.service.interaction.vocabulary import Phase


def test_bad_data_stops() -> None:
    failure = Failure(
        sublayer=Sublayer.MAPPING,
        phase=Phase.TRANSFER,
        kind=FailureKind.BAD_DATA,
        recovery=Recovery.RETRY,
    )
    assert decide_recovery(failure) == Recovery.STOP


def test_timeout_unknown_outcome_waits() -> None:
    failure = Failure(
        sublayer=Sublayer.OPERATION,
        phase=Phase.TRANSFER,
        kind=FailureKind.TIMEOUT,
        recovery=Recovery.RETRY,
        outcome_known=False,
    )
    assert decide_recovery(failure) == Recovery.WAIT