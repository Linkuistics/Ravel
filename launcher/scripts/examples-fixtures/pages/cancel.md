# Fixture page: cancellation by a signal

Complete example: the agent cancels the session by sending its parent, the
front, SIGINT.

**`config.lua`**

```lua
return {
  contract = 1,
  version = "book-example",
  kinds = {},
  otherwise = {
    program = "claude",
    args = {},
    provider = "fixture",
    model = "fixture",
    effort = "fixture",
    reason = "route every request to the fake claude",
  },
}
```

**`bin/claude`**

```sh
#!/bin/sh
kill -INT "$PPID"
sleep 5
```

**Command**

```console
$ PATH="$PWD/bin:$PATH" ravel start-session --kind check --config config.lua --prompt "Review the change."
```

**Standard output**

```text
```

**Standard error includes**

```text
ravel: refused (session_cancelled, stage exec): session selected by <scratch>/work/config.lua was cancelled by SIGINT
  signal: SIGINT, re-raised once this is reported
```

**Exit status**

```text
130
```

Complete example: the configuration script requests a fake harness that cancels selection
by sending the front SIGINT. Only the first line of the refusal is claimed,
because teardown details further down vary from run to run.

**`settings.json`**

```json
{"harnesses":{"cancel":{"program":"cancel-selection"}},"budgets":{"harnessRuns":1}}
```

**`config.lua`**

```lua
return {
  contract = 1,
  version = "book-example",
  kinds = {},
  otherwise = function(request)
    ravel.run_harness { harness = "cancel", args = ravel.array() }
    return ravel.refuse { code = "unreachable", message = "unreachable", remedy = "none" }
  end,
}
```

**`bin/cancel-selection`**

```sh
#!/bin/sh
kill -INT "$PPID"
while :; do sleep 1; done
```

**Command**

```console
$ mkdir -p "$HOME/.config/ravel" && cp settings.json "$HOME/.config/ravel/settings.json" && PATH="$PWD/bin:$PATH" ravel start-session --kind check --config config.lua --prompt "Review the change."
```

**Standard output**

```text
```

**Standard error includes**

```text
ravel: refused (selection_cancelled, stage evaluation): selection with the configuration script <scratch>/work/config.lua was cancelled by SIGINT: worker teardown was attempted and nothing was launched
```

**Exit status**

```text
130
```
