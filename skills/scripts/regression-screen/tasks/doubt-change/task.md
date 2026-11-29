Make `Ledger.apply_batch` idempotent. A client resends a batch after a timeout, and the resent batch can overlap batches that the ledger already applied. A transfer whose `id` the ledger already applied must not move money again. The other transfers of a resent batch apply as usual.

Keep the contract in `README.md` otherwise, and add tests.
