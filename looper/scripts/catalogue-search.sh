#!/usr/bin/env bash
#
# Search the selection text of the decomposition catalogue's entries: the
# Choose-when text of every route and every item of every Signals field. One
# hit per line as `where<TAB>entry<TAB>pattern<TAB>text`, then a summary on
# stderr. An admission that writes "no route holds" or "no signal states it"
# owes a search of every route and signal in the candidate's own terms. Each
# mining slice rebuilt that search by hand, and two of them first counted an
# entry's name as a hit, because their scratch files held the name beside the
# text.
#
# Usage: scripts/catalogue-search.sh [--whole] PATTERN...
#   PATTERN  an extended regular expression, as awk reads it, matched without
#            regard to case.
#   --whole  search each whole entry, with whitespace normalised, and print
#            each occurrence with the text around it, as
#            `whole<TAB>entry<TAB>pattern<TAB>context`. A result, a remedy or a
#            cost is in fields that the routes and signals do not hold.
#
# It matches the text and never the entry's id: `edge` does not hit
# intercept-at-the-edge unless that entry's own text has the word.
#
# WHAT IT DOES NOT DO.
#   - It does not match whole words. `edge` hits "knowledge", and `reason` hits
#     "reasoning". Read every hit; the text is printed for that.
#   - It finds words, not a structure. A route that states the candidate's
#     situation in other words is not found, so a clean result is no evidence
#     that no route holds.
#   - It does not gate on hits.
#
# CONTROLS, run every time. A broken search reads clean everywhere.
#   - Extraction: every entry must yield a route and a signal. An entry that
#     yields neither would otherwise read as an entry with no hit.
#   - Empty: a term that occurs nowhere must return no hit.
# Either control failing fails the run.
#
# CATALOGUE_SEARCH_DIR names another catalogue directory. That is how the
# instrument is checked: copy the entries, add a term to one route, and the
# hits for that term must rise by one.

set -euo pipefail
IFS=$'\n\t'

mode=selection
if [[ "${1:-}" == "--whole" ]]; then
  mode=whole
  shift
fi
if (($# < 1)); then
  echo "usage: scripts/catalogue-search.sh [--whole] PATTERN..." >&2
  exit 2
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT
dir="${CATALOGUE_SEARCH_DIR:-$REPO_ROOT/plugins/linkuistics/skills/decomposition-design/references/catalogue}"

shopt -s nullglob
files=("$dir"/entry-*.md)
if ((${#files[@]} == 0)); then
  echo "catalogue-search: no entry-*.md under $dir" >&2
  exit 1
fi

readonly EMPTY_CONTROL='zqxj-no-such-text-in-the-catalogue'
patterns="$(printf '%s\n' "$@" "$EMPTY_CONTROL")"
export CATALOGUE_SEARCH_PATTERNS="$patterns"
export CATALOGUE_SEARCH_MODE="$mode"
export CATALOGUE_SEARCH_EMPTY="$EMPTY_CONTROL"

awk '
  function squeeze(s) {
    gsub(/[ \t]+/, " ", s)
    sub(/^ /, "", s)
    sub(/ $/, "", s)
    return s
  }
  function entry_of(path,    n, part, name) {
    n = split(path, part, "/")
    name = part[n]
    sub(/^entry-/, "", name)
    sub(/\.md$/, "", name)
    return name
  }
  # Test one text against every pattern, and print a line for each that hits.
  function probe(where, text,    i, low) {
    text = squeeze(text)
    if (text == "") return
    low = tolower(text)
    for (i = 1; i <= npat; i++) {
      if (low ~ pat[i]) {
        hits[i]++
        if (!((i, entry) in seen)) {
          seen[i, entry] = 1
          entries_hit[i]++
        }
        printf "%s\t%s\t%s\t%s\n", where, entry, shown[i], text
      }
    }
  }
  # Print each occurrence of every pattern in a whole entry, with context. The
  # context is cut at spaces: this awk counts bytes, and a cut inside a
  # character of several bytes would print text that is not valid UTF-8.
  function probe_whole(text,    i, low, rest, off, from, to, total) {
    text = squeeze(text)
    low = tolower(text)
    total = length(text)
    for (i = 1; i <= npat; i++) {
      rest = low
      off = 0
      while (match(rest, pat[i]) && RLENGTH > 0) {
        hits[i]++
        if (!((i, entry) in seen)) {
          seen[i, entry] = 1
          entries_hit[i]++
        }
        from = off + RSTART - 100
        if (from < 1) from = 1
        while (from > 1 && substr(text, from - 1, 1) != " ") from--
        to = off + RSTART + RLENGTH + 99
        if (to > total) to = total
        while (to < total && substr(text, to + 1, 1) != " ") to++
        printf "whole\t%s\t%s\t%s\n", entry, shown[i], substr(text, from, to - from + 1)
        off += RSTART + RLENGTH - 1
        rest = substr(rest, RSTART + RLENGTH)
      }
    }
  }
  function end_route() {
    if (in_route) {
      if (route_text != "") {
        routes++
        has_route[entry] = 1
        if (mode == "selection") probe("route:" kind, route_text)
      }
      in_route = 0
      in_choose = 0
      route_text = ""
    }
  }
  function end_item() {
    if (item != "") {
      signals++
      has_signal[entry] = 1
      if (mode == "selection") probe("signal", item)
    }
    item = ""
  }
  function end_entry() {
    end_route()
    end_item()
    in_signals = 0
    if (entry != "" && mode == "whole") probe_whole(whole)
    whole = ""
  }
  BEGIN {
    mode = ENVIRON["CATALOGUE_SEARCH_MODE"]
    npat = split(ENVIRON["CATALOGUE_SEARCH_PATTERNS"], shown, "\n")
    for (i = 1; i <= npat; i++) pat[i] = tolower(shown[i])
  }
  FNR == 1 {
    end_entry()
    entry = entry_of(FILENAME)
    entries++
    order[entries] = entry
  }
  { whole = whole " " $0 }
  /^### Route: / {
    end_route()
    end_item()
    in_signals = 0
    kind = $3
    in_route = 1
    next
  }
  in_route && /^\*\*Predicate origin/ { end_route(); next }
  in_route {
    line = $0
    if (index(line, "**Choose when:**")) {
      in_choose = 1
      sub(/.*\*\*Choose when:\*\*/, "", line)
    }
    if (in_choose) route_text = route_text " " line
    next
  }
  /^\*\*Signals:\*\*/ { end_item(); in_signals = 1; next }
  in_signals && (/^\|/ || /^#/ || /^\*\*/) { end_item(); in_signals = 0; next }
  in_signals && /^- / { end_item(); item = substr($0, 3); next }
  in_signals && NF { item = item " " $0 }
  END {
    end_entry()
    bare = 0
    for (i = 1; i <= entries; i++) {
      if (!(order[i] in has_route) || !(order[i] in has_signal)) {
        printf "catalogue-search: %s yields no route or no signal\n", order[i] > "/dev/stderr"
        bare++
      }
    }
    printf "catalogue-search: %d entries, %d routes, %d signals; searched %s\n", entries, routes, signals, (mode == "whole" ? "whole entries" : "routes and signals") > "/dev/stderr"
    empty_ok = "yes"
    for (i = 1; i <= npat; i++) {
      if (shown[i] == ENVIRON["CATALOGUE_SEARCH_EMPTY"]) {
        if (hits[i] > 0) empty_ok = "NO"
        continue
      }
      printf "catalogue-search: %s: %d hit(s) in %d entr%s\n", shown[i], hits[i], entries_hit[i], (entries_hit[i] == 1 ? "y" : "ies") > "/dev/stderr"
    }
    printf "catalogue-search: every entry yields a route and a signal: %s; a term that occurs nowhere came back empty: %s\n", (bare == 0 ? "yes" : "NO"), empty_ok > "/dev/stderr"
    exit (bare == 0 && empty_ok == "yes") ? 0 : 1
  }
' "${files[@]}"
