#!/usr/bin/env bash
#
# List the double-quoted strings that a change added to the decomposition
# catalogue's entries and evidence register, one per line as
# `file<TAB>record<TAB>string`, then a summary on stderr. `record` is the
# heading of each section of the mining register that holds the string inside
# one of its own quotations, joined by ` // `, or `UNMATCHED`.
#
# An admission leaf's Done when asks that every added quotation be one of the
# mining register's checked quotations, mapped to the record behind it, with a
# control phrase that fails. Each slice had rebuilt this check by hand, and a
# check that is not kept cannot be rerun on the next slice's change.
#
# Usage: scripts/catalogue-quotes.sh REGISTER [BASE_REV] [FILE...]
#   REGISTER  the mining register to match against, such as
#             docs/research/catalogue-forces-a.md
#   BASE_REV  the jj revision the change is compared with (default: @-)
#   FILE...   files to read (default: every changed entry-*.md of the
#             catalogue, and the evidence register)
#
# WHAT IT DOES NOT DO.
#   - It does not gate. An `UNMATCHED` row is not a failure: a control phrase
#     and a quotation of the catalogue's own text come back unmatched, and each
#     is classified by hand.
#   - It matches a string against the register's quotations, not against its
#     prose, so a string the register only paraphrases is unmatched. The match
#     is by substring, so a short string, such as one word, matches wherever a
#     register quotation happens to contain it. Read short rows by hand.
#   - It checks text, not attribution. Read each row's record against the
#     candidate cited beside the string.
#   - "Added" means present in the file now and absent from the whole of the
#     same file at BASE_REV. A quotation that the file already held, reused
#     under a new attribution, is not listed.
#
# Whitespace is normalised on both sides, so a quotation wrapped across lines
# matches. Quotation marks are paired within one paragraph or one table row;
# a block with an odd number of them is reported, because a stray mark shifts
# every pairing after it.

set -euo pipefail
IFS=$'\n\t'
export LC_ALL=C

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT
readonly CATALOGUE="plugins/linkuistics/skills/decomposition-design/references/catalogue"
readonly EVIDENCE="docs/catalogue-evidence/README.md"

if (($# < 1)); then
  echo "usage: scripts/catalogue-quotes.sh REGISTER [BASE_REV] [FILE...]" >&2
  exit 2
fi
if [[ ! -f "$1" ]]; then
  echo "catalogue-quotes: no register at $1" >&2
  exit 2
fi
# Resolved before the cd below, so a path relative to the caller still works.
register_name="$1"
register="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
base="${2:-@-}"
shift
if (($# > 0)); then
  shift
fi
cd "$REPO_ROOT"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# A revision that does not resolve would otherwise read as "every file is new"
# below, and as "nothing changed" in the default file list.
if ! jj log --no-graph -r "$base" -T '""' >/dev/null 2>"$work/err"; then
  echo "catalogue-quotes: cannot resolve revision $base" >&2
  cat "$work/err" >&2
  exit 2
fi

files=("$@")
if ((${#files[@]} == 0)); then
  if ! jj diff --from "$base" --name-only >"$work/changed" 2>"$work/err"; then
    echo "catalogue-quotes: jj diff failed" >&2
    cat "$work/err" >&2
    exit 2
  fi
  while IFS= read -r f; do
    [[ -f "$f" ]] || continue
    case "$f" in
      "$CATALOGUE"/entry-*.md | "$EVIDENCE") files+=("$f") ;;
    esac
  done <"$work/changed"
fi
if ((${#files[@]} == 0)); then
  echo "catalogue-quotes: no changed entry or evidence file since $base" >&2
  exit 0
fi

# Every quoted string of the markdown file $2, one per line as
# `heading<TAB>string`, whitespace normalised. `heading` is the nearest
# heading above the string. $1 names the text in the odd-count report.
quotes_of() {
  awk -v label="$1" '
    function flush(   n, part, i) {
      if (block == "") return
      gsub(/[[:space:]]+/, " ", block)
      n = split(block, part, "\"")
      if (n % 2 == 0)
        printf "catalogue-quotes: odd number of quotation marks in %s near: %.60s\n",
          label, block > "/dev/stderr"
      # i < n: a part is a quotation only if a closing mark follows it.
      for (i = 2; i < n; i += 2) if (part[i] != "") print head "\t" part[i]
      block = ""
    }
    /^#+ / { flush(); head = $0; sub(/^#+ /, "", head); next }
    /^[[:space:]]*$/ { flush(); next }
    /^\|/ { flush(); block = $0; flush(); next }
    { block = block " " $0 }
    END { flush() }
  ' "$2"
}

quotes_of "$register" "$register" >"$work/register"

added=0
matched=0
for f in "${files[@]}"; do
  quotes_of "$f" "$f" | cut -f2- | sort -u >"$work/new"
  if jj file show -r "$base" "$f" >"$work/base.md" 2>/dev/null; then
    quotes_of "$f at $base" "$work/base.md" 2>/dev/null | cut -f2- | sort -u >"$work/old"
  else
    : >"$work/old"
  fi
  comm -23 "$work/new" "$work/old" >"$work/added"
  while IFS=$'\t' read -r record quote; do
    added=$((added + 1))
    [[ "$record" != UNMATCHED ]] && matched=$((matched + 1))
    printf '%s\t%s\t%s\n' "$f" "$record" "$quote"
  done < <(awk -F '\t' '
    # First file: the quotations of the register, each with its heading.
    FILENAME == ARGV[1] { n++; head[n] = $1; text[n] = $2; next }
    {
      found = ""
      for (i = 1; i <= n; i++)
        if (index(text[i], $0) && !seen[FNR, head[i]]++)
          found = found (found == "" ? "" : " // ") head[i]
      print (found == "" ? "UNMATCHED" : found) "\t" $0
    }
  ' "$work/register" "$work/added")
done
echo "catalogue-quotes: $added added strings in ${#files[@]} files, $matched matched in a quotation of $register_name, $((added - matched)) unmatched" >&2
