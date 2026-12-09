#!/usr/bin/env bash
#
# Check each pack that Grove's pack record names against Grove's core skills.
#
# `docs/specs/external-pack-contract.md`, "The checker without a copy", states
# this check. `plugins/packs.json` is Grove's record of the domain packs, and
# `scripts/pack-record.sh` reads it. Each member names its source directory in
# the Ravel repository that holds this Looper, such as
# `skills/research/plugins/research`. For each member, this script runs the
# conformance runner `skills/scripts/conformance.sh` over the pack alone and
# over the aggregate of core and the pack. Core is the skill folder
# `skills/looper`. The check reads the working tree, so it needs no checkout
# and no network. The release build copies each source directory from the same
# tree.
#
# The record names the five domain packs only. Each ships kind skills and a
# rules manifest, so every member goes to the runner. A source with no kind
# skill and no manifest is not a member, and the runner refuses it.
#
# Each run reads core, so the runner supplies the three general folders,
# communication, process and engineering, to each aggregate. A member that is
# a general folder is read once, as a general folder, and its alone run reads
# its craft skills too. The process folder is not a member, and each aggregate
# still checks it.
#
# A key outside the source-ID grammar fails, and so does a member whose
# directory does not exist. A missing, malformed or empty record fails.
#
# Usage: scripts/check-packs.sh [--record <file>] [--root <dir>]
#
#   --record  the pack record to read. The default is this tree's
#             plugins/packs.json
#   --root    the directory that each member's path is relative to. The
#             default is the root of the Ravel repository, the parent of this
#             Looper
#
# The controls in scripts/check-packs.test.sh use both options.
#
# Exit status: 0 every recorded pack passes, 1 a pack fails or its directory is
# missing, or the record is unusable, 2 bad usage.

set -euo pipefail
IFS=$'\n\t'

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
record="${repo_root}/plugins/packs.json"
root="$(cd "${repo_root}/.." && pwd)"
runner="${root}/skills/scripts/conformance.sh"

# shellcheck source=scripts/pack-record.sh
source "${repo_root}/scripts/pack-record.sh"

while (($#)); do
  case "$1" in
    --record | --root)
      if (($# < 2)); then
        echo "error: $1 needs a value" >&2
        exit 2
      fi
      if [[ "$1" == --record ]]; then record="$2"; else root="$2"; fi
      shift 2
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      echo "usage: scripts/check-packs.sh [--record <file>] [--root <dir>]" >&2
      exit 2
      ;;
  esac
done

if ! members="$(pack_record_members "${record}")"; then
  echo "check-packs: FAILED — the pack record ${record} cannot be read"
  exit 1
fi

if [[ -z "${members}" ]]; then
  echo "error: the pack record ${record} names no pack" >&2
  echo "check-packs: FAILED — nothing checked is not every pack checked"
  exit 1
fi

failed=()
checked=0

while IFS=$'\t' read -r status id path; do
  checked=$((checked + 1))
  echo "=== pack ${id}"
  if [[ "${status}" != ok ]]; then
    # A bad line holds the reason in the third column.
    echo "  error: ${path}" >&2
    failed+=("${id}")
    continue
  fi
  pack="${root}/${path}"
  if [[ ! -d "${pack}" ]]; then
    echo "  error: ${root} holds no source directory ${path}" >&2
    failed+=("${id}")
    continue
  fi
  if ! bash "${runner}" --pack "${pack}" --alone; then
    failed+=("${id} (alone)")
    continue
  fi
  if ! bash "${runner}" --pack "${pack}"; then
    failed+=("${id} (aggregate)")
  fi
done <<<"${members}"

if ((${#failed[@]})); then
  echo "check-packs: FAILED — ${#failed[@]} of ${checked} recorded pack(s)"
  printf 'check-packs:   ✗ %s\n' "${failed[@]}"
  exit 1
fi
echo "check-packs: ${checked} recorded pack(s) pass alone and in the aggregate"
