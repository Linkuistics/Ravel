#!/usr/bin/env bash
#
# List where the authored sources of the decomposition catalogue use a phrase
# of one entry, one hit per line as `pattern<TAB>count<TAB>file`, then a
# summary on stderr. An entry whose clause changes owes a search for a
# neighbour that reads that clause, with a positive control and a mutated
# pattern. Three leaves in a row rebuilt that search by hand, and a search
# that is not kept cannot be rerun on the next entry's change.
#
# Usage: scripts/catalogue-readers.sh ENTRY_ID [PATTERN...]
#   ENTRY_ID  the id of the entry that changed, such as
#             state-the-compatibility-promise
#   PATTERN   fixed strings to search for, such as a clause's name. The
#             entry's id is always searched for as well.
#
# It reads every other `entry-*.md` of the catalogue, its `guide.md`, the
# skill's `SKILL.md`, `references/*.md` and `examples/`, and `docs/specs/*.md`.
# It does not read the generated views (`card-*`, `key-*`, `kind-*`,
# `index.md`, `lookup.md`), which project an entry's own text.
#
# Whitespace is normalised, so a phrase wrapped across lines matches. The match
# is a fixed string and is case-sensitive.
#
# WHAT IT DOES NOT DO.
#   - It does not gate on hits. A hit is a line to read, and most are a use of
#     the words that reads no clause of the entry.
#   - It finds a phrase, not a dependence. A neighbour that relies on a clause
#     in other words is not found; choose the patterns from the changed text.
#
# CONTROLS, run every time. A broken search reads clean everywhere, so a clean
# result alone is no evidence.
#   - Positive: each pattern is also counted in the entry itself, and the id
#     must be found there. A pattern absent from the entry is reported.
#   - Mutated: the id with its last letter changed must be found nowhere.
# Either control failing fails the run.
#
# CATALOGUE_READERS_ROOT names another repository root. That is how the
# instrument is checked: copy the sources, plant the mutated id in one file,
# and the run must fail.

set -euo pipefail
IFS=$'\n\t'

if (($# < 1)); then
  echo "usage: scripts/catalogue-readers.sh ENTRY_ID [PATTERN...]" >&2
  exit 2
fi

REPO_ROOT="${CATALOGUE_READERS_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
readonly REPO_ROOT
readonly SKILL="$REPO_ROOT/plugins/linkuistics/skills/decomposition-design"
readonly CATALOGUE="$SKILL/references/catalogue"

id="$1"
shift
own="$CATALOGUE/entry-$id.md"
if [[ ! -f "$own" ]]; then
  echo "catalogue-readers: no entry file $own" >&2
  exit 1
fi

# Occurrences of a fixed string in a file, with whitespace normalised.
count_in() {
  local file="$1" pattern="$2"
  tr -s '[:space:]' ' ' <"$file" | { grep -oF -- "$pattern" || true; } | wc -l | tr -d ' '
}

shopt -s nullglob
files=()
for f in "$CATALOGUE"/entry-*.md; do
  [[ "$f" == "$own" ]] || files+=("$f")
done
files+=("$CATALOGUE/guide.md" "$SKILL/SKILL.md")
files+=("$SKILL"/references/*.md "$REPO_ROOT"/docs/specs/*.md)
if [[ -d "$SKILL/examples" ]]; then
  while IFS= read -r f; do
    files+=("$f")
  done < <(find "$SKILL/examples" -type f -name '*.md' | sort)
fi

last="${id: -1}"
if [[ "$last" == "z" ]]; then
  mutated="${id%?}y"
else
  mutated="${id%?}z"
fi

positive=yes
clean=yes
outside=0
for pattern in "$id" "$@"; do
  in_own="$(count_in "$own" "$pattern")"
  if ((in_own == 0)); then
    echo "catalogue-readers: pattern not in the entry itself: $pattern" >&2
    if [[ "$pattern" == "$id" ]]; then
      positive=NO
    fi
  fi
  for f in "${files[@]}"; do
    n="$(count_in "$f" "$pattern")"
    if ((n > 0)); then
      outside=$((outside + 1))
      printf '%s\t%s\t%s\n' "$pattern" "$n" "${f#"$REPO_ROOT"/}"
    fi
  done
done

for f in "$own" "${files[@]}"; do
  if (($(count_in "$f" "$mutated") > 0)); then
    echo "catalogue-readers: mutated id $mutated found in ${f#"$REPO_ROOT"/}" >&2
    clean=NO
  fi
done

echo "catalogue-readers: ${#files[@]} files beside the entry, $(($# + 1)) pattern(s), $outside hit(s) outside the entry; id found in the entry: $positive; mutated id $mutated found nowhere: $clean" >&2
[[ "$positive" == yes && "$clean" == yes ]]
