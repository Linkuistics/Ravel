# product-archives-k267

## Goal

Build and smoke the three target archives of the combined Ravel product
locally. Give the formula work a verified set of release inputs. Publish nothing.

## Context

Use the launcher's release tasks, its release channels and the payload
from combined-package-k240. Read pack-shipping-k12 and the product release
decision. The launcher's workspace is below the repository root and has
a different toolchain from the Looper. The old Looper release scripts
show its target and smoke requirements. Coordinate the archive change
with the existing formula renderer and fixtures so each check stays usable.

## Done when

- The repeatable build takes one source revision for all targets, the
  launcher and both Looper programs from their respective workspaces,
  the seven sources and policy examples. Keep the command names,
  version admission, .grove/ and session ending protocol.
- Verify each archive against that revision, including resources, links,
  modes, licences, third-party notices for both workspaces and the
  existing launcher assets. Reject stale or mixed inputs on retry.
  Exclude build caches, private trial material and authoring tools.
- Run the archive smoke without system Lua. Record the actual targets
  exercised and repeatable commands. Check the affected components.
  Keep Ravel recovery usable without a second cut.
