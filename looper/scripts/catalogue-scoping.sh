#!/usr/bin/env bash
#
# Check that the requirement-branch publication scoping record names every
# decomposition catalogue entry exactly once, with an admitted disposition, and
# print the counts of each disposition. The record is the classification
# `requirement-branch-publication-scoping-k223` made and its batches update; a
# hand count of a table of this size had no instrument to reproduce it.
#
# Usage: scripts/catalogue-scoping.sh [RECORD] [CATALOGUE_DIR]
#   RECORD defaults to docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md
#   CATALOGUE_DIR defaults to the skill's references/catalogue directory. Naming
#   another record or directory is how the instrument is checked: delete one
#   row, duplicate one, rename one id or change one disposition in a copy, and
#   the run must fail.
#
# It reads only the six-cell table rows whose first cell is a backticked entry
# id (the batch table's two-cell rows are not read); the fourth cell is the
# disposition: `sound as written`, `revise, material`
# (pending), `revised, material, revision N` or `revised, editorial`. A row
# with another disposition fails the run, so does an id with no entry file,
# an entry file with no row, and an id named twice.

set -euo pipefail
# comm and sort must agree on the collation, or comm drops lines it thinks are out of order.
export LC_ALL=C
IFS=$'\n\t'

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT
record="${1:-$REPO_ROOT/docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md}"
dir="${2:-$REPO_ROOT/plugins/linkuistics/skills/decomposition-design/references/catalogue}"

status=0
shopt -s nullglob
files=("$dir"/entry-*.md)
if ((${#files[@]} == 0)); then
  echo "catalogue-scoping: no entry-*.md under $dir" >&2
  exit 1
fi
if [[ ! -f "$record" ]]; then
  echo "catalogue-scoping: no record at $record" >&2
  exit 1
fi

ids="$(for f in "${files[@]}"; do b="$(basename "$f" .md)"; echo "${b#entry-}"; done | sort)"
rows="$(awk -F'|' '
  /^\| `[a-z0-9-]+` \|/ && NF >= 8 {
    id = $2; disp = $5
    gsub(/^ *`|` *$/, "", id); gsub(/^ +| +$/, "", disp)
    print id "\t" disp
  }
' "$record")"

named="$(cut -f1 <<<"$rows" | sort)"
if dup="$(uniq -d <<<"$named")" && [[ -n "$dup" ]]; then
  echo "catalogue-scoping: named more than once: $(tr '\n' ' ' <<<"$dup")" >&2
  status=1
fi
if absent="$(comm -23 <(echo "$ids") <(uniq <<<"$named"))" && [[ -n "$absent" ]]; then
  echo "catalogue-scoping: entries with no row: $(tr '\n' ' ' <<<"$absent")" >&2
  status=1
fi
if extra="$(comm -13 <(echo "$ids") <(uniq <<<"$named"))" && [[ -n "$extra" ]]; then
  echo "catalogue-scoping: rows with no entry: $(tr '\n' ' ' <<<"$extra")" >&2
  status=1
fi

sound=0 pending=0 revised=0
while IFS=$'\t' read -r id disp; do
  case "$disp" in
    "sound as written") sound=$((sound + 1)) ;;
    "revise, material") pending=$((pending + 1)) ;;
    "revised, material, revision "[0-9]* | "revised, editorial") revised=$((revised + 1)) ;;
    *)
      echo "catalogue-scoping: $id has the disposition '$disp'" >&2
      status=1
      ;;
  esac
done <<<"$rows"

echo "catalogue-scoping: ${#files[@]} entries, $sound sound, $pending pending revision, $revised revised" >&2
exit "$status"
