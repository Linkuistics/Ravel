# ledger

An in-memory ledger of account balances, in whole cents.

## Contract

- `Ledger(balances)` starts from a mapping of account names to balances.
- `Ledger.apply(transfer)` moves `transfer.amount` cents from `transfer.source`
  to `transfer.target`. It raises `TransferError` when an account is unknown,
  when the amount is not positive, or when the source account lacks the funds.
  A transfer that raises changes no balance.
- `Ledger.apply_batch(transfers)` applies the transfers in order. A batch is
  atomic: when any transfer of the batch raises `TransferError`, no transfer of
  the batch takes effect, and the error propagates to the caller.
- Each transfer carries an `id` that is unique across every batch that a
  client sends.

Run the tests with `pytest`.
