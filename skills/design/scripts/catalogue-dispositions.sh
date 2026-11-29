#!/usr/bin/env bash
#
# Check that a mining register's disposition block names every unit of the
# register exactly once. Prints one line per unit as `count<TAB>unit`, then
# every row of the block that is no unit as `extra<TAB>first cell`, then a
# summary on stderr. Exits 1 if any unit has no row or more than one.
#
# An admission node closes with a check that enumerates the register, not a
# list written beforehand, and that is seen to fail on a mutated copy. Each
# node had rebuilt that check by hand.
#
# Usage: scripts/catalogue-dispositions.sh [OPTION VALUE]... REGISTER HEADING [EVIDENCE]
#   REGISTER  the mining register, such as docs/research/catalogue-forces-a.md
#   HEADING   the text of the block's `###` heading in the evidence register,
#             up to but not including any ` (` suffix, such as
#             "Catalogue-forces register"
#   EVIDENCE  defaults to docs/catalogue-evidence/README.md. Naming another
#             file is how the instrument is checked: delete one row from a
#             copy, or duplicate one, and the run must fail and name it.
#
# OPTIONS, each of which adds units and none of which changes the default run.
# A register whose screened rows or prose limits are not in the shapes above
# (catalogue-solutions-a.md is the first) names the sections to read:
#   --source-tables SECTIONS  comma-separated top-level section numbers. Each
#             row after a table's header, under a `### N.M` subsection of one
#             of them, is a unit `§N.M, <first cell>`. A markdown link in the
#             cell is read as its text, so `[File Transfer](url)` is `File
#             Transfer`.
#   --kinds SECTIONS  each `###` heading under those sections whose title is a
#             backticked key is a unit `§N, kind <key>`, with or without
#             candidates beneath it.
#   --prose SECTIONS  in those sections, before the first `###` heading, each
#             paragraph is a unit `§N, paragraph K`, each list item `§N,
#             bullet K` and each table `§N, table K`, numbered in reading order
#             from 1. A `###` heading that is neither a kind nor a numbered
#             subsection is a unit `§N, heading <text>`, and its link
#             definitions are not.
#
# THE UNITS IT ENUMERATES, all from the register:
#   - every candidate: each `#### <PREFIX>-<id> ` heading. It also fails if an
#     identifier of that prefix occurs anywhere in the register with no
#     heading, so a candidate that is only mentioned is not missed.
#   - in each `### 5.N` subsection, each row of a table whose first header
#     cell is `Row`, as `§5.N, <first cell>`;
#   - in each `### 5.N` subsection, each paragraph that opens with a bold
#     lead, once for each catalogue key of §1's table that the paragraph
#     names, as `§5.N, <lead>: <KEY>`.
#
# WHAT IT DOES NOT DO.
#   - A `### 5.N` subsection with neither shape is reported and enumerated as
#     nothing. Read it by hand: an accounting table has no units, and a
#     register that lists its screened rows another way needs its shape added
#     here before this check says anything about them.
#   - It matches a row's first cell to a unit by exact text. It does not read
#     the disposition, and a row that names a unit says nothing about whether
#     the disposition is right.
#   - An `extra` row is not a failure. Rows for a register's other sections
#     (a contraindication it hands forward, a disputed test) are expected, and
#     each is classified by hand.

set -euo pipefail
IFS=$'\n\t'
export LC_ALL=C

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT

source_tables=""
kind_sections=""
prose_sections=""
while (($# > 0)); do
  case "$1" in
    --source-tables | --kinds | --prose)
      if (($# < 3)); then
        echo "catalogue-dispositions: $1 needs sections, a register and a heading" >&2
        exit 2
      fi
      case "$1" in
        --source-tables) source_tables="$2" ;;
        --kinds) kind_sections="$2" ;;
        --prose) prose_sections="$2" ;;
      esac
      shift 2
      ;;
    *) break ;;
  esac
done

if (($# < 2)); then
  echo "usage: scripts/catalogue-dispositions.sh [OPTION VALUE]... REGISTER HEADING [EVIDENCE]" >&2
  exit 2
fi
register="$1"
heading="$2"
evidence="${3:-$REPO_ROOT/docs/catalogue-evidence/README.md}"
for f in "$register" "$evidence"; do
  if [[ ! -f "$f" ]]; then
    echo "catalogue-dispositions: no file at $f" >&2
    exit 2
  fi
done

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Every unit of the register, one per line. The candidate identifiers also go
# to $work/headed, for the mentioned-but-not-headed comparison below.
awk -v headed="$work/headed" '
  function first_cell(line,   cell) {
    split(line, cell, "|")
    gsub(/^ +| +$/, "", cell[2])
    return cell[2]
  }
  function flush(   lead, i) {
    if (para != "" && sec != "" && match(para, /^\*\*[^*]+\.\*\*/)) {
      lead = substr(para, 3, RLENGTH - 5)
      shaped[sec] = 1
      for (i = 1; i <= nkeys; i++)
        if (para ~ ("(^|[^A-Za-z0-9])" key[i] "([^A-Za-z0-9]|$)"))
          print "§" sec ", " lead ": " key[i]
    }
    para = ""
  }
  /^## / { flush(); in_keys = ($0 ~ /^## 1\. /); sec = ""; in_rows = 0; next }
  /^### / {
    flush(); sec = ""; in_rows = 0
    if ($0 ~ /^### 5\.[0-9]+ /) { sec = $2; seen[++nsec] = sec }
    next
  }
  /^#### [A-Z]+-U?[0-9]+ / { flush(); print $2; print $2 > headed; next }
  /^#/ { flush(); next }
  /^[[:space:]]*$/ { flush(); in_rows = 0; next }
  /^\|/ {
    flush()
    if ($0 ~ /^\|[-| ]+\|?$/) next
    if (in_keys && first_cell($0) ~ /^[A-Z][A-Z0-9]*$/) key[++nkeys] = first_cell($0)
    if (sec != "" && first_cell($0) == "Row") { in_rows = 1; shaped[sec] = 1; next }
    if (in_rows) print "§" sec ", " first_cell($0)
    next
  }
  { para = (para == "" ? $0 : para " " $0) }
  END {
    flush()
    for (i = 1; i <= nsec; i++)
      if (!(seen[i] in shaped))
        printf "catalogue-dispositions: §%s has no row table and no bold-lead paragraph; enumerated as nothing\n",
          seen[i] > "/dev/stderr"
  }
' "$register" >"$work/units"

# The optional units. One pass over the register, one reading order, so the
# numbering of paragraphs, bullets and tables is the same on every run.
if [[ -n "$source_tables$kind_sections$prose_sections" ]]; then
  awk -v tables="$source_tables" -v kinds="$kind_sections" -v prose="$prose_sections" '
    function listed(list, n,   parts, i, k) {
      k = split(list, parts, ",")
      for (i = 1; i <= k; i++) if (parts[i] == n) return 1
      return 0
    }
    function first_cell(line,   cell) {
      split(line, cell, "|")
      gsub(/^ +| +$/, "", cell[2])
      return cell[2]
    }
    function unlink(cell,   m, text, pre, post) {
      while (match(cell, /\[[^]]*\](\([^)]*\)|\[[^]]*\])/)) {
        m = substr(cell, RSTART, RLENGTH)
        pre = substr(cell, 1, RSTART - 1)
        post = substr(cell, RSTART + RLENGTH)
        text = m
        sub(/\]\(.*$/, "", text)
        sub(/\]\[.*$/, "", text)
        sub(/^\[/, "", text)
        cell = pre text post
      }
      return cell
    }
    function flush() {
      if (buf != "" && prose_on && !past_prose) {
        if (buf_kind == "bullet") print "§" top ", bullet " ++nbullet
        else print "§" top ", paragraph " ++npara
      }
      buf = ""
      buf_kind = ""
    }
    function reset_section() {
      npara = 0; nbullet = 0; ntable = 0
      in_table = 0; past_prose = 0; sub_sec = ""
      prose_on = listed(prose, top)
    }
    /^## / { flush(); top = $2; sub(/\.$/, "", top); reset_section(); next }
    /^### / {
      flush(); in_table = 0; sub_sec = ""; past_prose = 1
      if ($2 ~ /^[0-9]+\.[0-9]+$/) {
        if (listed(tables, top)) sub_sec = $2
      } else if ($2 ~ /^`/) {
        key = $2
        gsub(/`/, "", key)
        if (listed(kinds, top)) print "§" top ", kind " key
      } else if (prose_on) {
        head = $0
        sub(/^### +/, "", head)
        print "§" top ", heading " head
      }
      next
    }
    /^####+ / { flush(); in_table = 0; past_prose = 1; next }
    /^[[:space:]]*$/ { flush(); in_table = 0; next }
    /^\[[^]]+\]: / { next }
    /^\|/ {
      flush()
      if ($0 ~ /^\|[-| :]+\|?$/) next
      if (!in_table) {
        in_table = 1
        if (prose_on && !past_prose) print "§" top ", table " ++ntable
        next
      }
      if (sub_sec != "") print "§" sub_sec ", " unlink(first_cell($0))
      next
    }
    /^- / { flush(); buf = $0; buf_kind = "bullet"; next }
    /^[[:space:]]+[^[:space:]]/ && buf_kind == "bullet" { buf = buf " " $0; next }
    { buf = (buf == "" ? $0 : buf " " $0); if (buf_kind == "") buf_kind = "paragraph" }
    END { flush() }
  ' "$register" >>"$work/units"
fi

if [[ ! -s "$work/headed" ]]; then
  echo "catalogue-dispositions: no candidate heading in $register" >&2
  exit 1
fi
prefix="$(head -n 1 "$work/headed")"
prefix="${prefix%%-*}"
unheaded="$(awk -v prefix="$prefix" '
  FILENAME == ARGV[1] { headed[$0] = 1; next }
  {
    line = $0
    while (match(line, prefix "-U?[0-9]+")) {
      id = substr(line, RSTART, RLENGTH)
      if (!(id in headed) && !said[id]++) printf "%s ", id
      line = substr(line, RSTART + RLENGTH)
    }
  }
' "$work/headed" "$register")"

# The first cell of every row of the block.
awk -v heading="$heading" '
  /^##+ / {
    in_block = ($0 == "### " heading || index($0, "### " heading " (") == 1)
    if (in_block) found = 1
    next
  }
  in_block && /^\|/ && !/^\|[-| ]+\|?$/ {
    split($0, cell, "|")
    gsub(/^ +| +$/, "", cell[2])
    if (++nrow > 1) print cell[2]
  }
  END { if (!found) exit 3 }
' "$evidence" >"$work/rows" || {
  echo "catalogue-dispositions: no block headed \"$heading\" in $evidence" >&2
  exit 2
}

status=0
awk -F '\t' '
  FILENAME == ARGV[1] { if (!rows[$0]++) order[++nrows] = $0; next }
  {
    unit[$0] = 1
    printf "%d\t%s\n", rows[$0], $0
    if (rows[$0] != 1) bad++
    n++
  }
  END {
    for (i = 1; i <= nrows; i++)
      if (!(order[i] in unit)) { printf "extra\t%s\n", order[i]; extra += rows[order[i]] }
    printf "catalogue-dispositions: %d units, %d not named exactly once, %d rows that are no unit\n",
      n, bad, extra > "/dev/stderr"
    exit (bad > 0)
  }
' "$work/rows" "$work/units" || status=1

if [[ -n "$unheaded" ]]; then
  echo "catalogue-dispositions: mentioned in $register with no heading: $unheaded" >&2
  status=1
fi
exit "$status"
