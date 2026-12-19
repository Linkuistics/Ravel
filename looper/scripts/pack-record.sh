#!/usr/bin/env bash
#
# Grove's pack record, and Git helpers for plain checkouts. SOURCED, never
# executed:
#
#   source "$(dirname "${BASH_SOURCE[0]}")/pack-record.sh"
#
# `plugins/packs.json` is Grove's record of the domain packs.
# `docs/specs/codex-skill-provisioning.md`, "The pack record and the release",
# states it. The record is one JSON object. Each key is a source ID, and each
# member holds exactly `path`, the pack's source directory in the Ravel
# repository that holds this Looper, relative to that repository's root:
#
#   {"research": {"path": "skills/research/plugins/research"}}
#
# The packs were separate repositories, and the record pinned a commit of
# each. Since the second merge stage, each pack is a skill folder in the same
# repository, so the record names a directory and no commit.
# This record drives Looper conformance. The product release has a separate
# inventory in launcher/scripts/release-payload.py that also includes process
# and looper.

if [[ -n "${GROVE_PACK_RECORD_SOURCED:-}" ]]; then
  return 0
fi
GROVE_PACK_RECORD_SOURCED=1

# pack_record_members <record>: one tab-separated line for each member, in
# record order. A valid member gives `ok<TAB>id<TAB>path`. A
# member that breaks the record's shape gives `bad<TAB>name<TAB>reason`, where
# name is the key in JSON form when the key breaks the grammar. A record that is
# missing, is not JSON, is not an object or repeats a key prints its error and
# returns 1. Python's JSON reader keeps the last of two equal keys, so a
# repeated key would otherwise hide a member.
#
# The source-ID grammar is Ravel's `id`. An ID is a lowercase ASCII token of 1
# to 64 characters. Single hyphens separate groups of letters and digits, and
# the first character is a letter. Ravel's docs/specs/skill-discovery.md,
# "Owner configuration", states it.
pack_record_members() {
  python3 -I - "$1" <<'PY'
import json, re, sys

ID = re.compile(r"[a-z][a-z0-9]*(-[a-z0-9]+)*\Z")
FIELDS = ("path",)

path = sys.argv[1]


class RepeatedKey(ValueError):
    pass


def unique(pairs):
    keys = [key for key, _ in pairs]
    repeated = sorted({key for key in keys if keys.count(key) > 1})
    if repeated:
        raise RepeatedKey("a key repeats: " + ", ".join(json.dumps(key) for key in repeated))
    return dict(pairs)


try:
    with open(path) as handle:
        record = json.load(handle, object_pairs_hook=unique)
except OSError as error:
    sys.exit(f"error: cannot read the pack record {path}: {error.strerror}")
except RepeatedKey as error:
    sys.exit(f"error: the pack record {path} is ambiguous: {error}")
except ValueError as error:
    sys.exit(f"error: the pack record {path} is not JSON: {error}")
if not isinstance(record, dict):
    sys.exit(f"error: the pack record {path} is not a JSON object keyed by source ID")


def problem(key, member):
    if not ID.match(key) or len(key) > 64:
        return "the key is not a source ID: 1 to 64 lowercase letters and digits, single hyphens between groups, a letter first"
    if not isinstance(member, dict):
        return "the member is not an object with a path"
    unknown = sorted(set(member) - set(FIELDS))
    if unknown:
        return "the member has a field outside path: " + ", ".join(unknown)
    for field in FIELDS:
        if not isinstance(member.get(field), str) or not member[field]:
            return f"the member has no {field}"
        if any(ord(c) < 0x20 for c in member[field]):
            return f"the member's {field} holds a control character"
    parts = member["path"].split("/")
    if member["path"].startswith("/") or any(p in ("", ".", "..") for p in parts):
        return f"the member's path is not a normalised relative path ({member['path']})"
    return None


for key in record:
    member = record[key]
    reason = problem(key, member)
    if reason is None:
        print("\t".join(["ok", key, member["path"]]))
    else:
        name = key if ID.match(key) and len(key) <= 64 else json.dumps(key)
        print("\t".join(["bad", name, reason]))
PY
}

# The helpers below make plain Git checkouts of a commit. The pack record no
# longer needs them. The release tests, the tap formula test and the owner's
# candidate keg still use them for their own checkouts.

# pack_checkout_dir <cache> <id> <sha>: where the checkout of a member lies.
pack_checkout_dir() {
  printf '%s/%s/%s\n' "$1" "$2" "$3"
}

# pack_git <arg>...: git with the global and system configuration off and no
# prompt, so the user's configuration cannot change a checkout.
pack_git() {
  GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0 git "$@"
}

# pack_checkout_is_clean <dir> <sha>: true when <dir> is a clean plain
# checkout of <sha>, which is the reuse rule: its HEAD is <sha> and `git status
# --porcelain --ignored` prints nothing. The release's archive manifest reads a
# checkout only under this rule, and it never makes one.
pack_checkout_is_clean() {
  local dir="$1" sha="$2" changes
  [[ -d "${dir}/.git" ]] || return 1
  [[ "$(pack_git -C "${dir}" rev-parse HEAD 2>/dev/null)" == "${sha}" ]] || return 1
  changes="$(pack_git -C "${dir}" status --porcelain --ignored)" || return 1
  [[ -z "${changes}" ]]
}

# pack_checkout <dir> <url> <sha>: a clean plain checkout of <sha> at <dir>.
# It reuses <dir> only when pack_checkout_is_clean accepts it. Otherwise it
# replaces <dir> by a fresh shallow fetch of <sha>. It reports what it did on
# stdout and returns 1 on failure.
pack_checkout() {
  local dir="$1" url="$2" sha="$3" head
  if pack_checkout_is_clean "${dir}" "${sha}"; then
    echo "  reusing the clean checkout of ${sha}"
    return 0
  fi
  rm -rf "${dir}"
  mkdir -p "${dir}"
  # A 64-hex ID names a SHA-256 repository, and only a SHA-256 repository can
  # fetch it.
  if ((${#sha} == 64)); then
    pack_git init --quiet --object-format=sha256 "${dir}"
  else
    pack_git init --quiet "${dir}"
  fi
  pack_git -C "${dir}" fetch --quiet --depth 1 "${url}" "${sha}" || return 1
  pack_git -C "${dir}" checkout --quiet --detach FETCH_HEAD || return 1
  head="$(pack_git -C "${dir}" rev-parse HEAD)"
  if [[ "${head}" != "${sha}" ]]; then
    echo "  error: the checkout is at ${head}, not ${sha}" >&2
    return 1
  fi
  echo "  checked out ${sha} from ${url}"
}
