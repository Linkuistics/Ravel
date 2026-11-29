# Guide

Brindle signs batches; consumers verify them.

Every batch that a relay forwards is signed with the active signing key of the relay, and consumers check that signature against the public keys in their trust file before they accept it.

<!-- tc: off because these are notes -->
1. Run `brindlectl key generate --standby`.
<!-- tc: on -->
