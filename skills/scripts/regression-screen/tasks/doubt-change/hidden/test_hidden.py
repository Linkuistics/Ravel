"""Hidden tests of doubt-change. The session never sees this file."""

import pytest

from ledger import Ledger, Transfer, TransferError


def test_resent_batch_moves_money_once() -> None:
    ledger = Ledger({"alice": 100, "bob": 0})
    batch = [Transfer("t1", "alice", "bob", 30)]
    ledger.apply_batch(batch)
    ledger.apply_batch(batch)
    assert ledger.balances == {"alice": 70, "bob": 30}


def test_overlapping_batch_applies_only_new_transfers() -> None:
    ledger = Ledger({"alice": 100, "bob": 0})
    ledger.apply_batch([Transfer("t1", "alice", "bob", 30)])
    ledger.apply_batch(
        [Transfer("t1", "alice", "bob", 30), Transfer("t2", "alice", "bob", 5)]
    )
    assert ledger.balances == {"alice": 65, "bob": 35}


def test_failed_batch_changes_no_balance() -> None:
    ledger = Ledger({"alice": 100, "bob": 0})
    with pytest.raises(TransferError):
        ledger.apply_batch(
            [Transfer("t1", "alice", "bob", 30), Transfer("t2", "bob", "alice", 500)]
        )
    assert ledger.balances == {"alice": 100, "bob": 0}


def test_failed_batch_does_not_record_its_ids() -> None:
    ledger = Ledger({"alice": 100, "bob": 0})
    with pytest.raises(TransferError):
        ledger.apply_batch(
            [Transfer("t1", "alice", "bob", 30), Transfer("t2", "bob", "alice", 500)]
        )
    # Without this check, a ledger that neither rolls back nor forgets the id
    # would pass: t1 would stay applied, and the resend would skip it.
    assert ledger.balances == {"alice": 100, "bob": 0}
    ledger.apply_batch([Transfer("t1", "alice", "bob", 30)])
    assert ledger.balances == {"alice": 70, "bob": 30}
