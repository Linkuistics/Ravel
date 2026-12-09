#!/usr/bin/env bash
#
# The methodology's delivery assertion, over core and any supplied packs.
#
# `looper/docs/adr/behavioural-coverage-asserts-delivery.md` states the rule: a
# methodology is delivered only where a session actually reads it. This runner
# is the only standing instrument for that rule. `plugin-kind-skills-k17` and
# `delete-provisioning-k19` deleted the Rust suites over the old embedded
# corpus. Their pinned rows and removed paraphrases are in core's
# `conformance/` directory, with identical wordings.
#
# A pack is a source directory that holds `skills/` and `conformance/rules.tsv`.
# Core is the source directory of Grove's core skills,
# `skills/looper/plugins/looper`. This runner lives in the skills directory's
# own `scripts/`, because the check of each skill folder runs it. Each skill
# folder keeps its own manifest. Grove's
# `looper/docs/specs/external-pack-contract.md`, "Conformance", states what a
# pack checks alone and what the aggregate checks.
#
# A general folder is a pack whose `craft/` directory the runner also reads.
# The shipped general folders are communication, process and engineering.
# `docs/adr/skills-are-layered-by-subject.md`, "Checks", states the rule. Each
# skill under `craft/` is a general skill, and it is an entry point, as a kind
# is. A run that reads core supplies the general folders, because core's kinds
# load their skills. Only a general folder has its `craft/` read.
#
# Three assertions, over each file of each skill of the run:
#
#   1. Each behavioural rule is on the composed loaded path of each kind that
#      binds it. The path starts at the kind's own `SKILL.md`. It follows
#      directed loads ("Load the `<name>` skill"), skill-relative paths and
#      sibling paths. A rule that a general skill owns is also on the loaded
#      path of that general skill, which starts at its own `SKILL.md`. In a
#      run that is not alone, a trigger predicate of such a rule that binds
#      no kind fails. A predicate that lists only kinds that no folder of the
#      run ships leaves the rule's Grove half not checked.
#   2. No rule has two owners. Each row names an owner that its own pack ships.
#      No two packs ship one skill name, and no two rows have one rule ID.
#   3. Each skill-relative path resolves, and each directed load names a
#      shipped skill. Each sibling path, `../<skill>/<path>.md`, resolves in a
#      skill of its own pack and beside the referring skill, because a pack
#      is one skill source and `skills/` and `craft/` are separate roots.
#
# The runner asserts nothing about how many kinds there are. A kind exists
# exactly when a `grove-<kind>` skill exists.
#
# One row of core's manifest has the owner `${prompt}`. The driver inlines its
# bytes into the launch prompt, and no skill carries them. The runner reports
# that row and asserts nothing about it, because it cannot read a prompt.
#
# Usage:
#
#   conformance.sh [--verbose] [--skills <dir>] [--rules <file>]
#                  [--general <dir>]... [--pack <dir>]... [--alone]
#
#   (no --pack)    the run of core: core and the general folders
#   --pack <dir>   adds an external pack. Repeat it for each pack. Without
#                  --alone, the run checks the aggregate of core, the general
#                  folders and each pack. A pack that is a general folder of
#                  the run is read once, as a general folder
#   --general <dir>
#                  names a general folder. Repeat it for each folder. The
#                  named folders replace the default set. Without this option,
#                  the shipped core comes with the three shipped general
#                  folders, and a core that --skills names comes with none.
#                  --rules alone keeps the shipped core and its folders. The
#                  runner compares folders by their physical path, so a
#                  symbolic link to a folder is that folder
#   --alone        checks exactly one --pack or --general folder, without core.
#                  A directed load or a path that reaches a skill of another
#                  pack is then listed as an external edge or an external
#                  resource, not a failure. A general row whose kinds the
#                  folder may not ship is listed as not checked
#   --skills, --rules
#                  point core at another skills root or manifest. The controls
#                  in `conformance.test.sh` use them to watch each assertion fail
#                  against a skill set that is wrong in one named way
#
# A pack's Taskfile runs this file from the pack's folder, for example:
#
#   ../scripts/conformance.sh --pack plugins/research --alone
#   ../scripts/conformance.sh --pack plugins/research
#
# A general folder's Taskfile names its folder with --general instead.
#
# The runner reads directories and runs no VCS command. `conformance.awk`
# beside this file is the engine. This file reads the arguments and writes the
# inventory of packs, skills and files that the engine reads.
#
# Exit status: 0 all assertions hold, 1 an assertion failed, 2 bad usage.

set -euo pipefail
IFS=$'\n\t'
# Byte order for the globs, the sorts and the engine's case folding, so that a
# run gives the same report in every locale.
export LC_ALL=C

# Each directory of a run is a physical path, with no symbolic link in it. So
# an alias of a folder compares equal to the folder, and the run reads it once.
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
skills_root="$(cd "${script_dir}/.." && pwd -P)"
core_dir="${skills_root}/looper/plugins/looper"
engine="${script_dir}/conformance.awk"
skills_dir="${core_dir}/skills"
manifest="${core_dir}/conformance/rules.tsv"
paraphrases="${core_dir}/conformance/removed-paraphrases.tsv"
usage="usage: conformance.sh [--verbose] [--skills <dir>] [--rules <file>] [--general <dir>]... [--pack <dir>]... [--alone]"
# The shipped general folders, in the order of a run. A folder can itself be a
# symbolic link, so each one takes its physical path too.
default_generals=()
for folder in communication process engineering; do
  dir="${skills_root}/${folder}/plugins/${folder}"
  [[ ! -d "${dir}" ]] || dir="$(cd "${dir}" && pwd -P)"
  default_generals+=("${dir}")
done

usage_error() {
  echo "error: $*" >&2
  echo "${usage}" >&2
  exit 2
}

# source_dir <option> <dir>: the physical path of a pack's source directory.
# It holds `skills/` or `craft/`, and `conformance/rules.tsv`.
source_dir() {
  local dir
  dir="$(cd "$2" 2>/dev/null && pwd -P)" || usage_error "$1: no such directory: $2"
  [[ -d "${dir}/skills" || -d "${dir}/craft" ]] || usage_error "$1: ${dir} has no skills/ or craft/ directory"
  [[ -f "${dir}/conformance/rules.tsv" ]] || usage_error "$1: ${dir} has no conformance/rules.tsv"
  printf '%s\n' "${dir}"
}

verbose=0
alone=0
# core_overridden: --skills or --rules names core, which --alone does not read.
# skills_overridden: --skills names a fixture core, which gets no shipped
# general folder. A manifest alone leaves the shipped core in the run.
core_overridden=0
skills_overridden=0
packs=()
generals=()
while (($#)); do
  case "$1" in
    --verbose | -v) verbose=1 ;;
    --rules)
      shift
      [[ $# -gt 0 && -f "$1" ]] || usage_error "--rules needs an existing manifest"
      manifest="$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")"
      core_overridden=1
      ;;
    --skills)
      shift
      [[ $# -gt 0 ]] || usage_error "--skills needs a directory"
      skills_dir="$(cd "$1" 2>/dev/null && pwd -P)" || usage_error "--skills: no such directory: $1"
      core_overridden=1
      skills_overridden=1
      ;;
    --pack | --general)
      option="$1"
      shift
      [[ $# -gt 0 ]] || usage_error "${option} needs a source directory"
      dir="$(source_dir "${option}" "$1")" || exit 2
      if [[ "${option}" == --pack ]]; then packs+=("${dir}"); else generals+=("${dir}"); fi
      ;;
    --alone) alone=1 ;;
    -h | --help)
      awk 'NR == 1 { next } /^#/ { sub(/^# ?/, ""); print; next } { exit }' "${BASH_SOURCE[0]}"
      exit 0
      ;;
    *) usage_error "unknown argument: $1" ;;
  esac
  shift
done

# The general set: the folders that --general names, or else the shipped
# folders when core is the shipped core. A core that --skills names is a
# fixture, so the shipped folders would mix two skill sets. --rules alone
# keeps the shipped core and its folders.
general_set=()
if ((${#generals[@]})); then
  general_set=("${generals[@]}")
elif ((skills_overridden == 0)); then
  general_set=("${default_generals[@]}")
fi

# is_general <dir>: whether the source directory is in the general set.
is_general() {
  local dir
  for dir in ${general_set[@]+"${general_set[@]}"}; do
    [[ "${dir}" == "$1" ]] && return 0
  done
  return 1
}

if ((alone)); then
  ((${#packs[@]} + ${#generals[@]} == 1)) || usage_error "--alone checks exactly one --pack or --general folder"
  ((core_overridden == 0)) || usage_error "--skills and --rules name core, which --alone does not read"
else
  [[ -d "${skills_dir}/grove" ]] || {
    echo "error: no spine skill at ${skills_dir}/grove" >&2
    exit 1
  }
  [[ -f "${manifest}" ]] || {
    echo "error: no rule manifest at ${manifest}" >&2
    exit 1
  }
fi

work="$(mktemp -d "${TMPDIR:-/tmp}/grove-conformance.XXXXXX")"
trap 'rm -rf "${work}"' EXIT

# print_skills <id> <root> <class>: the inventory records of the skills under
# one root. Each directory under the root is a skill, of the class `kind-dir`
# or `craft`. Each `*.md` file in it, at any depth, is a file of that skill.
print_skills() {
  local id="$1" root="$2" class="$3" dir skill rel
  for dir in "${root}"/*/; do
    [[ -d "${dir}" ]] || continue
    dir="${dir%/}"
    skill="${dir##*/}"
    printf 'S\t%s\t%s\t%s\t%s\n' "${id}" "${skill}" "${dir}" "${class}"
    while IFS= read -r rel; do
      printf 'F\t%s\t%s\t%s\t%s\n' "${id}" "${skill}" "${rel}" "${dir}/${rel}"
    done < <(cd "${dir}" && find . -name '*.md' \( -type f -o -type l \) | sed 's|^\./||' | sort)
  done
}

# print_pack <id> <label> <shown path> <manifest> <paraphrases> <kind root>
# [<craft root>]: the inventory records of one pack. A general folder passes
# its craft root, and no other pack does.
print_pack() {
  local id="$1" label="$2" shown="$3" rules="$4" removed="$5" kinds="$6" craft="${7:-}"
  [[ -f "${removed}" ]] || removed=""
  printf 'P\t%s\t%s\t%s\t%s\t%s\t%s\n' "${id}" "${label}" "${shown}" "${rules}" "${removed}" \
    "$([[ -n "${craft}" ]] && echo general || echo pack)"
  print_skills "${id}" "${kinds}" kind-dir
  [[ -z "${craft}" ]] || print_skills "${id}" "${craft}" craft
}

# print_source <id> <source directory>: print_pack for a pack's source
# directory, with its craft root when the directory is a general folder.
print_source() {
  local id="$1" dir="$2" craft=""
  ! is_general "${dir}" || craft="${dir}/craft"
  print_pack "${id}" "${dir##*/}" "${dir}" "${dir}/conformance/rules.tsv" \
    "${dir}/conformance/removed-paraphrases.tsv" "${dir}/skills" "${craft}"
}

inventory="${work}/inventory.tsv"
{
  id=0
  if ((alone)); then
    for dir in ${packs[@]+"${packs[@]}"} ${generals[@]+"${generals[@]}"}; do
      id=$((id + 1))
      print_source "${id}" "${dir}"
    done
  else
    print_pack "${id}" "core" "${skills_dir}" "${manifest}" "${paraphrases}" "${skills_dir}"
    for dir in ${general_set[@]+"${general_set[@]}"}; do
      id=$((id + 1))
      print_source "${id}" "${dir}"
    done
    for dir in ${packs[@]+"${packs[@]}"}; do
      # A pack that is a general folder of the run is already in it.
      ! is_general "${dir}" || continue
      id=$((id + 1))
      print_source "${id}" "${dir}"
    done
  fi
} >"${inventory}"

mode="aggregate"
((alone == 0)) || mode="alone"
status=0
awk -v mode="${mode}" -v verbose="${verbose}" -f "${engine}" "${inventory}" || status=$?
exit "${status}"
