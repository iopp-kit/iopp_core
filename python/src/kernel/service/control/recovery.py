"""Service-layer recovery decisions (no protocol kit imports)."""

from __future__ import annotations

from kernel.errors import Failure, FailureKind, Recovery


def decide_recovery(failure: Failure) -> Recovery:
    if failure.kind == FailureKind.BAD_DATA:
        return Recovery.STOP
    if failure.kind == FailureKind.PERMANENT:
        return Recovery.STOP
    if failure.kind == FailureKind.UNAUTHENTICATED:
        return Recovery.STOP
    if failure.kind == FailureKind.TIMEOUT and not failure.outcome_known:
        return Recovery.WAIT
    if failure.kind in (FailureKind.TIMEOUT, FailureKind.UNAVAILABLE):
        return Recovery.RETRY
    return failure.recovery