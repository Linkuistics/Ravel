# Brindle signing keys: fact sheet

Notes collected from the Brindle 2.6 operator handbook and the on-call channel.

## What the key does

- Brindle is a message relay; it accepts batches of messages from producers and forwards them to consumers.
- Every batch that a relay forwards is signed with the relay's active signing key, which is an Ed25519 key pair.
- Consumers verify the signature of every batch against the public keys that are listed in their trust file, `/etc/brindle/trust.toml`, and a batch whose signature can't be verified is rejected and is not retried.
- A relay holds one active key and at most one standby key at any time; only the active key signs batches.
- Signing keys expire 90 days after they are generated, and an expired key can't sign, so the relay stops forwarding until a valid key is active.
- Rotation is the process of replacing the active key with a new one before it expires; the handbook recommends rotating every 60 days so that a failed rotation leaves 30 days to recover.
- Each key is identified by a key ID, a 12-character hexadecimal string that `brindlectl` prints.

## How rotation works

- `brindlectl key generate --standby` generates a new key pair, stores it as the standby key and prints its key ID.
- The standby public key must be added to the trust file of every consumer before it's promoted, because a consumer rejects every batch signed by a key that isn't in its trust file.
- A consumer re-reads its trust file every 5 minutes; to make it re-read immediately, run `brindlectl trust synchronize` on that consumer.
- Consumers older than version 2.4 read only the first key in the trust file and ignore the rest, so if any consumer runs a version older than 2.4 it must be upgraded before the standby key is added, otherwise it will keep trusting only the old key.
- `brindlectl trust status` is run on the relay and lists every connected consumer with the key IDs that it trusts.
- `brindlectl key promote <key-id>` makes the standby key the active key; the old active key is kept, unused, so that batches it already signed can still be verified while they're in flight.
- Batches stay in flight for at most 15 minutes, which is the maximum retention of the relay queue.
- `brindlectl key retire <key-id>` permanently deletes the private half of an old key; it can't be undone, and Brindle keeps no backup of private keys.
- After the old key is retired its public key can be removed from every consumer's trust file; leaving it there is harmless but it clutters the file.
- Retiring the old key while batches it signed are still in flight is safe for those batches, because consumers only need the public key, but the handbook says to wait the full 15 minutes anyway so that a promotion can be rolled back with `brindlectl key promote <old-key-id>` if the new key misbehaves.
