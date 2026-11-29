"""The ledger and its transfers."""

from __future__ import annotations

from collections.abc import Iterable, Mapping
from dataclasses import dataclass


class TransferError(Exception):
    """A transfer that the ledger cannot apply."""


@dataclass(frozen=True)
class Transfer:
    id: str
    source: str
    target: str
    amount: int


class Ledger:
    def __init__(self, balances: Mapping[str, int]) -> None:
        self.balances: dict[str, int] = dict(balances)
        self.applied: set[str] = set()

    def apply(self, transfer: Transfer) -> None:
        for account in (transfer.source, transfer.target):
            if account not in self.balances:
                raise TransferError(f"unknown account {account!r}")
        if transfer.amount <= 0:
            raise TransferError(f"amount must be positive: {transfer.amount}")
        if self.balances[transfer.source] < transfer.amount:
            raise TransferError(f"insufficient funds in {transfer.source!r}")
        self.balances[transfer.source] -= transfer.amount
        self.balances[transfer.target] += transfer.amount

    def apply_batch(self, transfers: Iterable[Transfer]) -> None:
        saved_balances = dict(self.balances)
        saved_applied = set(self.applied)
        try:
            for transfer in transfers:
                if transfer.id in self.applied:
                    continue
                self.apply(transfer)
                self.applied.add(transfer.id)
        except TransferError:
            self.balances = saved_balances
            self.applied = saved_applied
            raise
