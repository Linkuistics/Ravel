#!/usr/bin/env bash
#
# List every Relations row of the decomposition catalogue's entries whose target
# is not a link, one row per line as `entry<TAB>type<TAB>target`, then a summary
# on stderr. A seed leaf's Done when asks for this enumeration, and the register
# had recorded two consecutive counts that did not reproduce because the script
# behind them was not kept.
#
# Usage: scripts/catalogue-unlinked.sh [CATALOGUE_DIR]
#   CATALOGUE_DIR defaults to the skill's references/catalogue directory. Naming
#   another directory is how the instrument is checked: copy the entries, remove
#   one link, and the count must rise by one.
#
# It reads only the `## Relations` table of each `entry-*.md`. A row's target is
# its second cell; a link is a `](` in it. An entry with no Relations section is
# reported and fails the run, because a silent skip reads like a clean entry.

set -euo pipefail
IFS=$'\n\t'

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT
dir="${1:-$REPO_ROOT/plugins/linkuistics/skills/decomposition-design/references/catalogue}"

entries=0
missing=0
rows=0
baseline=0
shopt -s nullglob
files=("$dir"/entry-*.md)
if ((${#files[@]} == 0)); then
  echo "catalogue-unlinked: no entry-*.md under $dir" >&2
  exit 1
fi
for f in "${files[@]}"; do
  entries=$((entries + 1))
  name="$(basename "$f" .md)"
  name="${name#entry-}"
  if ! grep -q '^## Relations[[:space:]]*$' "$f"; then
    echo "catalogue-unlinked: $name has no Relations section" >&2
    missing=$((missing + 1))
    continue
  fi
  while IFS=$'\t' read -r _ type target; do
    rows=$((rows + 1))
    [[ "$target" == Baseline* ]] && baseline=$((baseline + 1))
    printf '%s\t%s\t%s\n' "$name" "$type" "$target"
  done < <(awk -v name="$name" '
    /^## Relations[[:space:]]*$/ { in_rel = 1; next }
    /^## / { in_rel = 0 }
    in_rel && /^\|/ && !/^\|[-| ]+\|?$/ && !/^\| Type / {
      n = split($0, cell, "|")
      type = cell[2]; target = cell[3]
      gsub(/^ +| +$/, "", type); gsub(/^ +| +$/, "", target)
      if (index(target, "](") == 0) print name "\t" type "\t" target
    }
  ' "$f")
done
echo "catalogue-unlinked: $entries entries, $rows unlinked rows ($baseline baseline, $((rows - baseline)) others)" >&2
((missing == 0))
