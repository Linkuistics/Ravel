# Recover an abandoned socket

Use this procedure for the following error on macOS with
`codebase-memory-mcp` 0.10.6.

```text
CBM CLI could not start because a pre-coordination or unverified CBM generation is active
```

A socket is the local connection to the graph server. The server gives
one socket two names, ending in `.anc` and `.sock`. It also writes a
record that identifies them. Both names can remain after the server
exits, even when no record remains. This can prevent startup.

| What you find | What to do |
|---|---|
| A live server, client, worker or holder of a lock | Leave it alone. Retry when the work finishes. Check that clients use the same build. |
| Another version, a custom runtime directory, a different error or uncertain ownership | Preserve the files. Diagnose that case separately. |
| One private pair, both connections refused, all locks free and no record | Use the tool below to confirm the pair. Remove it only with authority to repair that runtime. |

## Check the failure

1. Read the original stderr and exit status. Run `codebase-memory-mcp --version`
   and `command -v codebase-memory-mcp` in the affected environment.
   A working CLI and a failing MCP client may use different binaries or
   different values of `CBM_RUNTIME_DIR`. Compare them before intervening.
2. For the default directory, check the processes and open files below.
   Stop on a holder, a concurrent startup, a warning from `lsof`, a
   permission problem or an unexpected directory owner or access grant.
   A quiet process list alone cannot establish that the connection is dead.

   ```sh
   runtime="/private/tmp/cbm-daemon-$(id -u)"
   ps -axo pid,comm | grep '[c]odebase-memory-mcp'
   ls -ldne "$runtime"
   ls -line "$runtime"
   /usr/sbin/lsof -nP +d "$runtime"
   ```

3. From the directory that contains this skill's `SKILL.md`, run the
   inspection as the affected user. Use Python 3.10 or later.

   ```sh
   python3 -IB scripts/recover_socket.py
   ```

   The tool retries `cli list_projects`. Only the specific failure above
   lets it proceed. It opens the user's private directory without following
   a link. It requires exactly the seven expected lock files and one pair
   of private socket names. An identity record, a pending record or any
   extra entry stops recovery. It must take every lock without waiting.
   Both names must refer to the same socket and both connections must
   return `ECONNREFUSED`. Any other result stops the check.

## Remove only the verified pair

If inspection prints `Candidate only, no removal` and the owner has
authorised the repair, copy its last field in place of `TOKEN`. It
identifies the socket by name, device, inode and change time. Use only
the token from this inspection.

```sh
python3 -IB scripts/recover_socket.py --remove 'TOKEN'
```

The tool repeats the checks and compares the token under the locks.
It removes the two names while it holds those locks. It never removes
a lock file, a directory, a record or an index. If it stops, preserve
the diagnostic and inspect again. Never use a wildcard, delete the
whole directory, kill processes or remove an identity file to make the
check pass.

## Verify the normal connection

Run `codebase-memory-mcp cli list_projects` with the original environment.
Confirm the project root and run `index_status`, the original request and
the coverage check. A fresh socket and identity record during the call
are normal. Check the project and generation again after reconnecting an
MCP client.

If the cause remains uncertain, read the relevant source files directly.
For a diagnostic on an idle machine, a single command can use
`CBM_RUNTIME_DIR="$(mktemp -d /private/tmp/cbm.XXXXXXXX)" codebase-memory-mcp cli list_projects`.
This changes where clients meet. It can start a separate server over
the same data. Do not use it to bypass live work, start an index job
or change a shell profile. Success there leaves the normal connection
unproved.

## Evidence

The [CLI startup check](https://github.com/DeusData/codebase-memory-mcp/blob/v0.10.6/src/main.c#L2429-L2448)
can refuse an unverified server. The [endpoint names](https://github.com/DeusData/codebase-memory-mcp/blob/v0.10.6/src/daemon/ipc.c#L833-L842)
and [socket identity checks](https://github.com/DeusData/codebase-memory-mcp/blob/v0.10.6/src/daemon/ipc.c#L1905-L1939)
explain the two names and the records. The recovery tool covers the
specific layout verified on macOS on 13 December 2026. Recheck the
upstream implementation before extending it to another layout.
