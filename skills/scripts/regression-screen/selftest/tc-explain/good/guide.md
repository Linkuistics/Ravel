# Rotate the Brindle signing key

## What the signing key does

Brindle is a message relay. It signs every batch that it forwards with its active signing key. Consumers check each signature against the public keys in their trust file. A consumer rejects a batch that it cannot check.

A signing key expires 90 days after the relay generates it. An expired key cannot sign, and the relay then stops forwarding. Rotate the key every 60 days, so that a failed rotation leaves 30 days to recover.

## Rotate the signing key

1. Run `brindlectl key generate --standby`. Note the key ID that it prints.
2. If a consumer runs a version older than 2.4, upgrade that consumer.
3. Add the standby public key to `/etc/brindle/trust.toml` on every consumer.
4. On each consumer, run `brindlectl trust synchronize`.
5. On the relay, run `brindlectl trust status`. Make sure that every consumer trusts the standby key ID.
6. Run `brindlectl key promote <key-id>` with the standby key ID.
7. Wait 15 minutes.
8. Warning: The next step deletes the private half of the old key. You cannot undo it.
9. Run `brindlectl key retire <old-key-id>`.
10. Delete the old public key from the trust file of every consumer.
