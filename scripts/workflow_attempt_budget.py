"""Attempt budget decision for the future command-workflow runner."""

MAX_ATTEMPTS = 3
READY = "ready"
RUNNING = "running"
FAILED = "failed"
DONE = "done"


def has_attempt_budget(consumed: int) -> bool:
    """Return whether the recorded attempt count leaves room for another."""
    if not isinstance(consumed, int) or isinstance(consumed, bool):
        raise TypeError("attempt count must be an integer")
    if consumed < 0:
        raise ValueError("attempt count must be nonnegative")
    return consumed < MAX_ATTEMPTS


def start_attempt(consumed: int, status: str) -> tuple[int, str]:
    """Calculate a claim that must be persisted atomically before execution."""
    if not has_attempt_budget(consumed):
        raise ValueError("attempt budget exhausted")
    if status != READY:
        raise ValueError("only a ready item can start an attempt")
    return consumed + 1, RUNNING


def finish_attempt(consumed: int, status: str, succeeded: bool) -> tuple[int, str]:
    """Calculate the result of a running attempt without resetting its budget."""
    budget_remains = has_attempt_budget(consumed)
    if consumed == 0 or consumed > MAX_ATTEMPTS or status != RUNNING:
        raise ValueError("invalid running attempt")
    if not isinstance(succeeded, bool):
        raise TypeError("attempt result must be a boolean")
    if succeeded:
        return consumed, DONE
    return consumed, READY if budget_remains else FAILED
