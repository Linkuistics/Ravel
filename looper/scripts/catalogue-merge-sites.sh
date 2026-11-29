#!/usr/bin/env bash
#
# Check that the merge whole-predicate record names every place the decomposition
# catalogue sends a reader to `merge-units-that-change-together`, and print how
# each place is classified. The record is the classification
# `merge-inverse-whole-predicate-k242` made and its batches update; it exists
# because "every row that names the merge" was first a hand list, and a hand
# list of this size had no instrument to reproduce it.
#
# Usage: scripts/catalogue-merge-sites.sh [--list] [RECORD] [CATALOGUE_DIR]
#   --list      print each site as `site<TAB>start of its text` and stop; this is
#               how the record's table is written and re-read, and it needs no
#               record.
#   RECORD      defaults to docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md
#   CATALOGUE_DIR defaults to the skill's references/catalogue directory. Naming
#               another record or directory is how the instrument is checked:
#               delete a row, duplicate one, rename a site, change a disposition,
#               remove a link or change an anchor in a copy, and the run must
#               fail.
#
# A SITE is one unit of an entry that links the merge entry's file: a table row,
# a list item or a paragraph, outside the merge entry itself. Its key is
# `entry#class#n`, where class is the section the unit sits in (opening, route,
# conditions, recovery, relations, evidence, examples, other) and n counts the
# linking units of that class in file order. Units are cut at blank lines, table
# rows and list items, so a list that links the merge entry once is one site, not
# one for the whole list.
#
# A NEIGHBOUR is a unit that recommends merging, regrouping, joining or folding
# current units without linking the merge entry, in an entry that does link it.
# Which units those are is a reading, not a pattern, so the record names each by
# an anchor phrase, a quoted literal of its own text; this script checks that the
# phrase occurs exactly once in the entry after whitespace is normalised.
#
# The record's linked-site rows are `| `entry#class#n` | locator | disposition | ... |`
# and its neighbour rows are `| `entry` | "anchor" | disposition | ... |`. The
# disposition is `sound as written`, `revise, material` (pending), `revised,
# material, revision N`, `revised, editorial`, or, for an evidence-class site
# only, `evidence record`. Another disposition fails the run, so does a site with
# no row, a row with no site, a key named twice, an evidence-class site that is
# not an evidence record (and the reverse), and an anchor that does not occur
# exactly once.

set -euo pipefail
# comm and sort must agree on the collation, or comm drops lines it thinks are out of order.
export LC_ALL=C
IFS=$'\n\t'

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT
readonly LINK='entry-merge-units-that-change-together.md'

list_only=0
if [[ "${1:-}" == "--list" ]]; then
  list_only=1
  shift
fi
record="${1:-$REPO_ROOT/docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md}"
dir="${2:-$REPO_ROOT/plugins/linkuistics/skills/decomposition-design/references/catalogue}"

shopt -s nullglob
files=("$dir"/entry-*.md)
if ((${#files[@]} == 0)); then
  echo "catalogue-merge-sites: no entry-*.md under $dir" >&2
  exit 1
fi

# One `entry#class#n<TAB>text` line per unit that links the merge entry.
sites_of() {
  local f="$1" name
  name="$(basename "$f" .md)"
  name="${name#entry-}"
  awk -v name="$name" -v LINK="$LINK" '
    function flush(   loc) {
      if (unit != "" && has) {
        n[class]++
        loc = unit
        gsub(/[ \t]+/, " ", loc)
        sub(/^ /, "", loc)
        printf "%s#%s#%d\t%s\n", name, class, n[class], substr(loc, 1, 70)
      }
      unit = ""; has = 0
    }
    BEGIN { class = "opening" }
    /^#+ / {
      flush()
      if ($0 ~ /^# /) class = "opening"
      else if ($0 ~ /^### Route:/) class = "route"
      else if ($0 ~ /^### Conditions and route scope/) class = "conditions"
      else if ($0 ~ /^## Check and recovery/) class = "recovery"
      else if ($0 ~ /^## Relations/) class = "relations"
      else if ($0 ~ /^## Evidence/) class = "evidence"
      else if ($0 ~ /^## Examples/) class = "examples"
      else class = "other"
      next
    }
    /^[[:space:]]*$/ { flush(); next }
    /^\|/ { flush(); unit = $0; if (index($0, LINK)) has = 1; flush(); next }
    /^([-*]|[0-9]+\.) / { flush() }
    { unit = (unit == "" ? $0 : unit " " $0); if (index($0, LINK)) has = 1 }
    END { flush() }
  ' "$f"
}

sites=""
for f in "${files[@]}"; do
  [[ "$(basename "$f")" == "$LINK" ]] && continue
  sites+="$(sites_of "$f")"$'\n'
done
sites="$(sed '/^$/d' <<<"$sites")"

if ((list_only)); then
  printf '%s\n' "$sites"
  exit 0
fi

if [[ ! -f "$record" ]]; then
  echo "catalogue-merge-sites: no record at $record" >&2
  exit 1
fi

status=0
site_keys="$(cut -f1 <<<"$sites" | sort)"

# Linked-site rows: first cell is `entry#class#n`; the third cell is the disposition.
rows="$(awk -F'|' '
  /^\| `[a-z0-9-]+#[a-z]+#[0-9]+` \|/ && NF >= 6 {
    key = $2; disp = $4
    gsub(/^ *`|` *$/, "", key); gsub(/^ +| +$/, "", disp)
    print key "\t" disp
  }
' "$record")"
row_keys="$(cut -f1 <<<"$rows" | sort)"

if dup="$(uniq -d <<<"$row_keys")" && [[ -n "$dup" ]]; then
  echo "catalogue-merge-sites: named more than once: $(tr '\n' ' ' <<<"$dup")" >&2
  status=1
fi
if absent="$(comm -23 <(echo "$site_keys") <(uniq <<<"$row_keys"))" && [[ -n "$absent" ]]; then
  echo "catalogue-merge-sites: sites with no row: $(tr '\n' ' ' <<<"$absent")" >&2
  status=1
fi
if extra="$(comm -13 <(echo "$site_keys") <(uniq <<<"$row_keys"))" && [[ -n "$extra" ]]; then
  echo "catalogue-merge-sites: rows with no site: $(tr '\n' ' ' <<<"$extra")" >&2
  status=1
fi

sound=0 pending=0 revised=0 evidence=0
while IFS=$'\t' read -r key disp; do
  [[ -n "$key" ]] || continue
  class="$(cut -d'#' -f2 <<<"$key")"
  if [[ "$class" == evidence && "$disp" != "evidence record" ]]; then
    echo "catalogue-merge-sites: $key is an evidence-class site with the disposition '$disp'" >&2
    status=1
    continue
  fi
  if [[ "$class" != evidence && "$disp" == "evidence record" ]]; then
    echo "catalogue-merge-sites: $key is not an evidence-class site but is an evidence record" >&2
    status=1
    continue
  fi
  case "$disp" in
    "sound as written") sound=$((sound + 1)) ;;
    "revise, material") pending=$((pending + 1)) ;;
    "revised, material, revision "[0-9]* | "revised, editorial") revised=$((revised + 1)) ;;
    "evidence record") evidence=$((evidence + 1)) ;;
    *)
      echo "catalogue-merge-sites: $key has the disposition '$disp'" >&2
      status=1
      ;;
  esac
done <<<"$rows"

# Neighbour rows: second cell is a double-quoted anchor phrase.
nrows="$(awk -F'|' '
  /^\| `[a-z0-9-]+` \| "/ && NF >= 6 {
    id = $2; anchor = $3; disp = $4
    gsub(/^ *`|` *$/, "", id); gsub(/^ *"|" *$/, "", anchor); gsub(/^ +| +$/, "", disp)
    print id "\t" anchor "\t" disp
  }
' "$record")"

nsound=0 npending=0 nrevised=0 nrows_total=0
while IFS=$'\t' read -r id anchor disp; do
  [[ -n "$id" ]] || continue
  nrows_total=$((nrows_total + 1))
  entry="$dir/entry-$id.md"
  if [[ ! -f "$entry" ]]; then
    echo "catalogue-merge-sites: neighbour row names no entry: $id" >&2
    status=1
    continue
  fi
  # grep exits 1 on no match, which pipefail and errexit would turn into a silent stop.
  occurrences="$( (tr '\n' ' ' <"$entry" | tr -s ' ' | grep -o -F -- "$anchor" || true) | wc -l | tr -d ' ')"
  if [[ "$occurrences" != 1 ]]; then
    echo "catalogue-merge-sites: $id: anchor \"$anchor\" occurs $occurrences times, not once" >&2
    status=1
  fi
  case "$disp" in
    "sound as written") nsound=$((nsound + 1)) ;;
    "revise, material") npending=$((npending + 1)) ;;
    "revised, material, revision "[0-9]* | "revised, editorial") nrevised=$((nrevised + 1)) ;;
    *)
      echo "catalogue-merge-sites: $id anchor \"$anchor\" has the disposition '$disp'" >&2
      status=1
      ;;
  esac
done <<<"$nrows"
if dupn="$(cut -f1,2 <<<"$nrows" | sort | uniq -d)" && [[ -n "$dupn" ]]; then
  echo "catalogue-merge-sites: neighbour anchor named more than once: $(tr '\n\t' '; ' <<<"$dupn")" >&2
  status=1
fi

total="$(wc -l <<<"$site_keys" | tr -d ' ')"
echo "catalogue-merge-sites: $total linked sites ($sound sound, $pending pending revision, $revised revised, $evidence evidence records); $nrows_total neighbours ($nsound sound, $npending pending revision, $nrevised revised)" >&2
exit "$status"
