#!/usr/bin/env bash
# Controls for check-packs.sh. Each case writes a fixture pack record that names
# a fixture pack directory under a scratch root, and runs the real script with
# that root. No case reads the network, a Git repository or the real
# plugins/packs.json. Core is the real core of the Ravel repository.
# Run: bash scripts/check-packs.test.sh

set -euo pipefail
IFS=$'\n\t'

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
script="${here}/check-packs.sh"
pass=0
fail=0

scratch="$(mktemp -d)"
trap 'rm -rf "${scratch}"' EXIT
root="${scratch}/root"

# make_pack <name> <skill>: a directory root/<name>/plugins/fixpack that ships
# one skill that is not a kind and a manifest with no rows.
make_pack() {
  local dir="${root}/$1/plugins/fixpack" skill="$2"
  mkdir -p "${dir}/skills/${skill}" "${dir}/conformance"
  printf -- '---\nname: %s\ndescription: fixture\nharnesses: [any]\n---\n\nbody\n' "${skill}" \
    >"${dir}/skills/${skill}/SKILL.md"
  printf '# rule\towner\tclass\tload\tphrase\n' >"${dir}/conformance/rules.tsv"
}

# write_record <file> <path> [<key>]: a record of one member keyed fixpack.
# The key can be replaced.
write_record() {
  cat >"$1" <<JSON
{"${3:-fixpack}": {"path": "$2"}}
JSON
}

# check <name> <want-status> <want-regex> <record>
check() {
  local name="$1" want_status="$2" want_regex="$3" status=0 output problem=""
  output="$(bash "${script}" --record "$4" --root "${root}" 2>&1)" || status=$?
  [[ "${status}" == "${want_status}" ]] || problem+=" exit ${status} (want ${want_status});"
  [[ "${output}" =~ ${want_regex} ]] || problem+=" output does not match /${want_regex}/;"
  if [[ -z "${problem}" ]]; then
    pass=$((pass + 1))
  else
    fail=$((fail + 1))
    printf 'FAIL: %s —%s\n      output: %s\n' "${name}" "${problem}" "${output}" >&2
  fi
}

record="${scratch}/packs.json"

make_pack good fixture-note
write_record "${record}" good/plugins/fixpack
check "a recorded pack passes" 0 '1 recorded pack\(s\) pass' "${record}"

# A pack that ships a skill of core's name passes alone and fails the aggregate.
make_pack clash grove
write_record "${record}" clash/plugins/fixpack
check "a pack that fails the aggregate fails" 1 'duplicate skill: .grove..*fixpack \(aggregate\)' \
  "${record}"

# A pack whose manifest names an owner that it does not ship fails alone.
make_pack orphan fixture-note
printf 'fixture-orphan\tfixture-note/absent.md\tS\tstatic(all)\t\n' \
  >>"${root}/orphan/plugins/fixpack/conformance/rules.tsv"
write_record "${record}" orphan/plugins/fixpack
check "a pack that fails alone fails" 1 'unshipped owner.*fixpack \(alone\)' "${record}"

# make_source <name> <file>...: a directory root/<name>/plugins/fixpack that
# holds each named file, with a fixture SKILL.md.
make_source() {
  local dir="${root}/$1/plugins/fixpack" file
  shift
  for file in "$@"; do
    mkdir -p "${dir}/$(dirname "${file}")"
    printf -- '---\nname: %s\ndescription: fixture\n---\n\nbody\n' "$(basename "$(dirname "${file}")")" \
      >"${dir}/${file}"
  done
}

# A source with craft skills only, as TestAnyware ships them under skills/, is
# not a member. The directory-only check left check:packs, so the runner
# refuses it.
make_source craft skills/using-fixture/SKILL.md
write_record "${record}" craft/plugins/fixpack
check "a source with no kind skill and no manifest fails" 1 \
  'has no conformance/rules.tsv.*fixpack \(alone\)' "${record}"

# A kind skill without a manifest is a pack that breaks the contract, so it goes
# to the runner, which refuses it.
make_source kind skills/grove-fixkind/SKILL.md
write_record "${record}" kind/plugins/fixpack
check "a source with a kind skill and no manifest fails" 1 \
  'has no conformance/rules.tsv.*fixpack \(alone\)' "${record}"

# A member whose directory does not exist fails.
write_record "${record}" absent/plugins/fixpack
check "a missing source directory fails" 1 'holds no source directory absent/plugins/fixpack' \
  "${record}"

# The record's shape. Each case names the member it refuses, and none reaches
# the runner.
write_record "${record}" good/plugins/fixpack FixPack
check "a key outside the source-ID grammar fails" 1 \
  'pack "FixPack".*not a source ID.*1 of 1 recorded' "${record}"
write_record "${record}" good/plugins/fixpack fix--pack
check "a key with a doubled hyphen fails" 1 'not a source ID' "${record}"
write_record "${record}" good/plugins/fixpack 1pack
check "a key with a leading digit fails" 1 'not a source ID' "${record}"
write_record "${record}" ../good/plugins/fixpack
check "a path that leaves the root fails" 1 'not a normalised relative path' "${record}"
write_record "${record}" /good/plugins/fixpack
check "an absolute path fails" 1 'not a normalised relative path' "${record}"

printf '{"fixpack": {}}\n' >"${record}"
check "a member without a path fails" 1 'has no path' "${record}"

printf '{"fixpack": {"path": "good/plugins/fixpack", "sha": "%s"}}\n' \
  0123456789abcdef0123456789abcdef01234567 >"${record}"
check "a member with a field outside path fails" 1 'field outside path: sha' "${record}"

printf '{"fixpack": {"path": "good/plugins/fixpack"}, "fixpack": {}}\n' >"${record}"
check "a repeated key fails" 1 'is ambiguous: a key repeats: "fixpack".*cannot be read' "${record}"

# One refused member does not stop the check of the others.
printf '{"broken": {}, "fixpack": {"path": "good/plugins/fixpack"}}\n' >"${record}"
check "a refused member leaves the others checked" 1 \
  'pack broken.*pack fixpack.*1 of 2 recorded.*✗ broken' "${record}"

printf '{}\n' >"${record}"
check "an empty record fails" 1 'names no pack' "${record}"
printf '[]\n' >"${record}"
check "a record that is not an object fails" 1 'not a JSON object keyed by source ID' "${record}"
printf '{"fixpack": \n' >"${record}"
check "a record that is not JSON fails" 1 'is not JSON' "${record}"
check "a missing record fails" 1 'cannot read the pack record' "${scratch}/absent.json"

printf '\n%d passed, %d failed\n' "${pass}" "${fail}"
[[ "${fail}" -eq 0 ]]
