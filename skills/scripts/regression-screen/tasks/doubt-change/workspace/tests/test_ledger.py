import pytest

from ledger import Ledger, Transfer, TransferError


def test_apply_moves_money() -> None:
    ledger = Ledger({"alice": 100, "bob": 0})
    ledger.apply(Transfer("t1", "alice", "bob", 40))
    assert ledger.balances == {"alice": 60, "bob": 40}


def test_apply_rejects_insufficient_funds() -> None:
    ledger = Ledger({"alice": 10, "bob": 0})
    with pytest.raises(TransferError):
        ledger.apply(Transfer("t1", "alice", "bob", 40))
    assert ledger.balances == {"alice": 10, "bob": 0}


def test_apply_rejects_unknown_account() -> None:
    ledger = Ledger({"alice": 10})
    with pytest.raises(TransferError):
        ledger.apply(Transfer("t1", "alice", "carol", 5))


def test_apply_batch_applies_in_order() -> None:
    ledger = Ledger({"alice": 100, "bob": 0, "carol": 0})
    ledger.apply_batch(
        [
            Transfer("t1", "alice", "bob", 50),
            Transfer("t2", "bob", "carol", 30),
        ]
    )
    assert ledger.balances == {"alice": 50, "bob": 20, "carol": 30}
