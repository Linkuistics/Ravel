#!/usr/bin/env bash
#
# Controls over `conformance.sh`.
#
# A control that has never been seen to fail is not a control. An instrument
# that reads clean everywhere is indistinguishable from a broken one, and these
# controls exist to rule that out. Each control therefore reads its fixture
# clean first, makes one mutation, and requires the runner to fail about that
# specific thing.
#
# A clean reading asserts the exit status 0. A dirty reading asserts the exit
# status 1 and the intended diagnostic. A runner that prints the diagnostic and
# exits 0 therefore fails the control, and so does a usage error.
#
# Each fixture ships the owner of each row in each manifest that its run reads.
# A core fixture copies the spine and some kinds, and it reads a manifest of
# only those rows of core's manifest whose owner skills it ships. The external
# pack is a fixture too, never the real research pack, and so are the general
# folders. A core fixture gets only the general folders that `--general`
# names. The spine loads general skills of the communication, process and
# engineering folders, so each core fixture also gets a fixture general folder
# `documents`. It holds copies of the eleven general skills that moved out of
# the spine, and of `writing-in-controlled-english`, whose file on decision requests
# one of them names. "Controls that must fail" in
# `looper/docs/specs/external-pack-contract.md` lists the pack controls.
#
# Dependency-free bash: a scratch directory per case, no network, no package
# manager, nothing written outside the temporary tree.
#
# Usage: skills/scripts/conformance.test.sh

# The fixtures and the needles hold literal Markdown code spans.
# shellcheck disable=SC2016

set -euo pipefail
IFS=$'\n\t'

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
skills_root="$(cd "${script_dir}/.." && pwd)"
core_dir="${skills_root}/looper/plugins/looper"
runner="${script_dir}/conformance.sh"
spine_source="${core_dir}/skills/grove"
core_manifest="${core_dir}/conformance/rules.tsv"
communication_dir="${skills_root}/communication/plugins/communication"
process_dir="${skills_root}/process/plugins/process"
engineering_dir="${skills_root}/engineering/plugins/engineering"

scratch="$(mktemp -d "${TMPDIR:-/tmp}/grove-conformance.XXXXXX")"
trap 'rm -rf "${scratch}"' EXIT

passed=0
failed=0
out=""
status=0

ok() {
  echo "ok     $*"
  passed=$((passed + 1))
}

bad() {
  echo "FAIL   $*" >&2
  printf '%s\n' "${out}" | sed 's/^/       /' >&2
  failed=$((failed + 1))
}

# run <argument>...: the runner's combined output in `out`, its exit status
# in `status`. It never stops the test file.
run() {
  status=0
  out="$(bash "${runner}" "$@" 2>&1)" || status=$?
}

# assert_clean <label>: the last run held every assertion.
assert_clean() {
  if ((status == 0)) && printf '%s\n' "${out}" | command grep -q '^ok  '; then
    ok "$1"
  else
    bad "$1 — expected exit status 0 and a clean run, got ${status}:"
  fi
}

# assert_dirty <needle> <label>: the last run failed an assertion, and its
# output names the needle.
assert_dirty() {
  if ((status == 1)) && printf '%s\n' "${out}" | command grep -qF -- "$1"; then
    ok "$2"
  else
    bad "$2 — expected exit status 1 and a failure that names \"$1\", got ${status}:"
  fi
}

# assert_output <needle> <label>: the last run's output names the needle.
assert_output() {
  if printf '%s\n' "${out}" | command grep -qF -- "$1"; then
    ok "$2"
  else
    bad "$2 — expected output that names \"$1\":"
  fi
}

# assert_usage <label>: the last run refused its arguments.
assert_usage() {
  if ((status == 2)); then
    ok "$1"
  else
    bad "$1 — expected exit status 2, got ${status}:"
  fi
}

# ---------------------------------------------------------------------------
# Core fixtures
# ---------------------------------------------------------------------------

# new_skill_set <name>: a fresh copy of the spine under its own skills root,
# and beside it the fixture general folder `documents`. That folder holds
# copies of the general skills that the spine and its kinds load:
# `communicating-clearly`, `asking-a-person-to-decide`, `drawing-figures` and
# `writing-documents` from the communication folder, and
# `recording-decisions`, `writing-specs` and `maintaining-the-glossary` from the
# process folder, and `maintaining-a-taskfile`,
# `checking-a-repository-wide-claim`, `taking-a-measurement` and
# `supervising-delegated-work` from the engineering folder. It also holds
# `writing-in-controlled-english`, because
# `asking-a-person-to-decide` names a file of that skill. Prints the skills
# root.
new_skill_set() {
  local root="${scratch}/$1/core" docs="${scratch}/$1/documents" skill
  mkdir -p "${root}" "${docs}/craft" "${docs}/conformance"
  cp -R "${spine_source}" "${root}/grove"
  for skill in communicating-clearly asking-a-person-to-decide drawing-figures writing-documents \
    writing-in-controlled-english; do
    cp -R "${communication_dir}/craft/${skill}" "${docs}/craft/"
  done
  for skill in recording-decisions writing-specs maintaining-the-glossary; do
    cp -R "${process_dir}/craft/${skill}" "${docs}/craft/"
  done
  for skill in maintaining-a-taskfile checking-a-repository-wide-claim taking-a-measurement \
    supervising-delegated-work; do
    cp -R "${engineering_dir}/craft/${skill}" "${docs}/craft/"
  done
  printf '%s\n' "${root}"
}

# write_documents_manifest <docs> <kinds>: the manifest of the fixture folder
# `documents`. It holds the rows of the communication, process and
# engineering manifests whose owner skills the folder ships. <kinds> is the kinds of the run, separated by
# spaces, or `alone` for an alone run, which takes every such row.
#
# A run of core fails a general row that binds no kind of the run, and a
# spine-only fixture has no kind. So a run of core takes a behavioural row
# only when its predicate can bind a kind of the run. A structural row binds
# no kind, so every run takes it.
write_documents_manifest() {
  local docs="$1" kinds="$2" skills
  skills="$(cd "${docs}/craft" && for dir in */; do printf '%s ' "${dir%/}"; done)"
  awk -F'\t' -v skills="${skills}" -v kinds="${kinds}" '
    BEGIN {
      n = split(skills, list, " "); for (k = 1; k <= n; k++) shipped[list[k]] = 1
      nk = split(kinds, klist, " "); for (k = 1; k <= nk; k++) run_kind[klist[k]] = 1
    }
    /^#/ || /^[ \t]*$/ { next }
    {
      skill = $2
      sub(/\/.*/, "", skill)
      if (!(skill in shipped)) next
      keep = (kinds == "alone" || $3 !~ /B/)
      if (!keep && nk > 0) {
        if ($4 ~ /^on\(/ || $4 == "static(all)") keep = 1
        else if ($4 ~ /^static\(\{.*\}\)$/) {
          set = substr($4, 9, length($4) - 10)
          m = split(set, names, ",")
          for (j = 1; j <= m; j++) if (names[j] in run_kind) keep = 1
        }
      }
      if (keep) print
    }
  ' "${communication_dir}/conformance/rules.tsv" "${process_dir}/conformance/rules.tsv" \
    "${engineering_dir}/conformance/rules.tsv" \
    >"${docs}/conformance/rules.tsv"
}

# fixture_documents <root> <argument>...: the fixture folder `documents` of a
# core fixture, with the manifest for a run of core over that fixture and the
# named packs and folders. Prints the folder.
fixture_documents() {
  local root="$1" docs="${1%/core}/documents" kinds="" dir arg previous=""
  shift
  for dir in "${root}"/grove-*/; do
    [[ -d "${dir}" ]] || continue
    dir="${dir%/}"
    kinds+="${dir##*/grove-} "
  done
  for arg in "$@"; do
    if [[ "${previous}" == "--pack" || "${previous}" == "--general" ]]; then
      for dir in "${arg}"/skills/grove-*/; do
        [[ -d "${dir}" ]] || continue
        dir="${dir%/}"
        kinds+="${dir##*/grove-} "
      done
    fi
    previous="${arg}"
  done
  write_documents_manifest "${docs}" "${kinds}"
  printf '%s\n' "${docs}"
}

# run_documents_alone <root>: the fixture folder `documents` of a core
# fixture, alone, with every row of its skills.
run_documents_alone() {
  local docs="${1%/core}/documents"
  write_documents_manifest "${docs}" alone
  run --general "${docs}" --alone
}

# add_kind <root> <kind>: the real shipped `grove-<kind>` skill, copied in. A
# stub would not do. The manifest's kind-owned rows name that skill's own file
# as their owner, so a stub makes each of them fail for the wrong reason.
add_kind() {
  cp -R "${core_dir}/skills/grove-$2" "$1/grove-$2"
}

# print_fixture_manifest <root>: the path of a manifest that holds the rows of
# core's manifest whose owner skills the fixture ships. The filter works at the
# grain of the skill, so a deleted owner file inside a shipped skill still
# fails. It runs again before each run, because `add_kind` adds skills.
print_fixture_manifest() {
  local root="$1" skills
  skills="$(cd "${root}" && for dir in */; do printf '%s ' "${dir%/}"; done)"
  awk -F'\t' -v skills="${skills}" '
    BEGIN { n = split(skills, list, " "); for (k = 1; k <= n; k++) shipped[list[k]] = 1 }
    /^#/ || /^[ \t]*$/ { next }
    {
      keep = 1
      m = split($2, owners, ",")
      for (k = 1; k <= m; k++) {
        if (owners[k] == "${prompt}") continue
        skill = owners[k]
        sub(/\/.*/, "", skill)
        if (!(skill in shipped)) keep = 0
      }
      if (keep) print
    }
  ' "${core_manifest}" >"${root}.rules.tsv"
  printf '%s\n' "${root}.rules.tsv"
}

# run_core <root> <argument>...: the runner over a core fixture.
run_core() {
  local root="$1" docs
  shift
  docs="$(fixture_documents "${root}" "$@")"
  run --skills "${root}" --rules "$(print_fixture_manifest "${root}")" --general "${docs}" "$@"
}

# expect_clean <root> <label>
expect_clean() {
  run_core "$1"
  assert_clean "$2"
}

# expect_dirty <root> <needle> <label>
expect_dirty() {
  run_core "$1"
  assert_dirty "$2" "$3"
}

# drop_lines <file> <fixed string>: the file without each line that holds it.
drop_lines() {
  command grep -vF -- "$2" "$1" >"$1.tmp" || true
  mv "$1.tmp" "$1"
}

# replace_text <file> <old> <new>: each occurrence of a fixed string replaced.
replace_text() {
  awk -v old="$2" -v new="$3" '
    {
      line = $0
      result = ""
      while ((at = index(line, old)) > 0) {
        result = result substr(line, 1, at - 1) new
        line = substr(line, at + length(old))
      }
      print result line
    }
  ' "$1" >"$1.tmp"
  mv "$1.tmp" "$1"
}

# -- The run of core, over the shipped skills ---------------------------------

run
assert_clean "the run of core reads clean over the shipped skills"
for folder in communication process engineering; do
  assert_output "general ${folder} " "the run of core supplies the shipped ${folder} folder"
done

# -- The clean readings of a spine-only fixture ------------------------------

root="$(new_skill_set clean)"
expect_clean "${root}" "an untouched spine reads clean"
assert_output "no grove-<kind> skill is in this run" \
  "a run without kinds says that no kind binds a row"

root="$(new_skill_set node-file-references)"
expect_clean "${root}" "node-file references: the fixture reads clean"
printf '\nRead `_BRIEF.md` and `_extract.md`; their shape is in `brief-format.md`.\n' \
  >>"${root}/grove/SKILL.md"
expect_clean "${root}" "root and titled node files are working-tree references"
run_core "${root}" --verbose
assert_output 'ref tree grove/brief-format.md -> .grove/_BRIEF.md' \
  "a path under .grove/ is a working-tree reference"

root="$(new_skill_set leaf-position-reference)"
expect_clean "${root}" "leaf positions: the fixture reads clean"
printf '\nRead `100-impl--extract-k101.md`.\n' >>"${root}/grove/SKILL.md"
expect_clean "${root}" "leaf positions may use more than two digits"

root="$(new_skill_set instruction-file-reference)"
expect_clean "${root}" "instruction files: the fixture reads clean"
printf '\nA project keeps its rules in `AGENTS.md` or `CLAUDE.md`.\n' >>"${root}/grove/SKILL.md"
run_core "${root}" --verbose
assert_clean "a harness's instruction file is a reference into the project"
assert_output 'ref repo grove/SKILL.md -> AGENTS.md' \
  "the instruction file AGENTS.md is in the repo class"
replace_text "${root}/grove/SKILL.md" '`AGENTS.md`' '`AGENT.md`'
expect_dirty "${root}" 'missing file: grove/SKILL.md names `AGENT.md`' \
  "a name beside an instruction file's is still a skill-relative path"

# -- Assertion 3: a named path that does not exist ---------------------------

root="$(new_skill_set missing-brief-format)"
expect_clean "${root}" "missing brief format: the fixture reads clean"
rm "${root}/grove/brief-format.md"
expect_dirty "${root}" 'names `brief-format.md`' \
  "the brief format remains a checked skill reference"

root="$(new_skill_set dangling)"
expect_clean "${root}" "dangling path: the fixture reads clean"
printf '\nWhen in doubt, read `references/does-not-exist.md`.\n' >>"${root}/grove/SKILL.md"
expect_dirty "${root}" 'missing file: grove/SKILL.md names `references/does-not-exist.md`' \
  "a skill naming a file that does not exist is caught"

# -- Assertion 2: a rule removed from its owner ------------------------------

root="$(new_skill_set missing-node-rule)"
expect_clean "${root}" "missing node rule: the fixture reads clean"
drop_lines "${root}/grove/brief-format.md" 'The node file is mandatory; its body is freeform'
expect_dirty "${root}" "every-node-carries-a-brief" \
  "removing the mandatory node-file rule is caught"

root="$(new_skill_set missing-chain-refusal)"
expect_clean "${root}" "missing chain refusal: the fixture reads clean"
drop_lines "${root}/grove/references/bootstrap.md" 'It refuses malformed levels'
expect_dirty "${root}" "brief-chain-refuses-gaps" \
  "removing the brief-chain refusal instruction is caught"

root="$(new_skill_set deleted-rule)"
expect_clean "${root}" "deleted rule: the fixture reads clean"
drop_lines "${root}/grove/references/execute.md" 'Routine checks have no per-leaf reviewer quota'
expect_dirty "${root}" "review-budget: stated in [nowhere]" \
  "a rule its owner no longer states is caught"

# -- Assertion 2: a second owner ---------------------------------------------
#
# `review-budget`'s canonical wording, restated in a file that does not own it.
# This is the duplication that the single-source sweep exists to find.

root="$(new_skill_set second-owner)"
expect_clean "${root}" "second owner: the fixture reads clean"
printf '\nRoutine checks have no per-leaf reviewer quota.\n' \
  >>"${root}/grove/references/decompose.md"
expect_dirty "${root}" "review-budget: stated in [grove/references/decompose.md,grove/references/execute.md]" \
  "a rule stated by a second file is caught"

root="$(new_skill_set register-states-procedure)"
expect_clean "${root}" "condition register: the fixture reads clean"
printf '\nRoutine checks have no per-leaf reviewer quota.\n' \
  >>"${root}/grove/SKILL.md"
expect_dirty "${root}" "condition register" \
  "the spine's SKILL.md stating a procedure is caught"

root="$(new_skill_set paraphrase-returns)"
expect_clean "${root}" "removed paraphrase: the fixture reads clean"
printf '\nThe glossary is the Ubiquitous Language — read every session, appended inline.\n' \
  >>"${root}/grove/references/retire.md"
expect_dirty "${root}" "glossary-is-the-forcing-function" \
  "a removed paraphrase returning is caught"

# -- Assertion 1: a bound kind that cannot reach the rule --------------------
#
# With a kind skill present, a `SKILL.md`-triggered row binds it. `SKILL.md` is
# the only file that names `references/bootstrap.md`, so severing that one
# pointer puts the rules that bootstrap.md owns off the kind's composed loaded
# path, while the file still states them. Severing a pointer that several files
# carry proves nothing, because the closure reaches the file another way.

root="$(new_skill_set unreachable)"
add_kind "${root}" planning
expect_clean "${root}" "a kind skill that reaches the spine reads clean"
drop_lines "${root}/grove/SKILL.md" 'references/bootstrap.md'
expect_dirty "${root}" "is not on grove-planning's composed loaded path" \
  "a behavioural rule no bound kind can reach is caught"

# -- Assertion 1: a kind reaches the document contract through its loads ----
#
# The contract format is in the general skill `writing-documents`. Two spine
# files load that skill: the register line of `grove/SKILL.md` on a document
# contract, and the section of `decompose.md` on the tasks of a document.
# Each is on every kind's path. The spine also loads
# `communicating-clearly` and `asking-a-person-to-decide` in every session.
# The first loads `writing-documents` for its teaching rules and house style.
# The second loads `drawing-figures`, which loads `writing-documents` for its
# dated facts. The fixture removes every one of those loads and the paths
# beside them. Without them, the contract rules leave each kind's composed
# path.

root="$(new_skill_set contract-trigger)"
add_kind "${root}" planning
expect_clean "${root}" "contract trigger: the fixture reads clean"
for file in SKILL.md references/decompose.md; do
  replace_text "${root}/grove/${file}" 'load the `writing-documents`' 'load the documents'
  replace_text "${root}/grove/${file}" '`document-contract-format.md`' 'the contract format'
done
for file in communicating-clearly/SKILL.md drawing-figures/figure-format.md; do
  replace_text "${root%/core}/documents/craft/${file}" 'load the `writing-documents`' 'load the documents'
  for path in references/teaching-the-reader.md references/house-style.md references/documentation-toolchain.md; do
    replace_text "${root%/core}/documents/craft/${file}" "\`${path}\`" 'its file'
  done
done
expect_dirty "${root}" "contract-declared-by-path: writing-documents/document-contract-format.md is not on grove-planning's composed loaded path" \
  "a document contract that no load reaches is caught"

# -- Assertion 2: each contract and teaching rule is pinned at its owner -----
#
# Each case drops one line of a pinned statement. The teaching rule
# `establish-actors-before-labels` pins both of its tests, so dropping the
# passage test alone must fail. The rules of the general skills run in an
# alone run of the fixture folder `documents`, which takes every row of its
# skills. The rules that stay in the spine run in a run of core.

root="$(new_skill_set contract-and-teaching)"
expect_clean "${root}" "contract and teaching rules: the fixture reads clean"
run_documents_alone "${root}"
assert_clean "contract and teaching rules: the fixture folder documents reads clean alone"
while IFS='|' read -r rule file line; do
  root="$(new_skill_set "pinned-${rule}")"
  drop_lines "${root}/grove/${file}" "${line}"
  expect_dirty "${root}" "${rule}: stated in [nowhere]" \
    "removing the statement of ${rule} is caught"
done <<'CASES'
document-task-names-its-contract-path|references/decompose.md|node brief of a document's task names the path
reader-checkpoint-leaf-follows-proof|references/decompose.md|document's `proof` by the session
CASES
while IFS='|' read -r rule file line; do
  root="$(new_skill_set "pinned-${rule}")"
  drop_lines "${root%/core}/documents/craft/${file}" "${line}"
  run_documents_alone "${root}"
  assert_dirty "${rule}: stated in [nowhere]" \
    "removing the statement of ${rule} is caught"
done <<'CASES'
clear-communication-cites-writing-in-controlled-english-with-fallback|communicating-clearly/SKILL.md|this section binds as it stands
vocabulary-before-trade-off|communicating-clearly/SKILL.md|asking about a term is not that evidence
exchange-prose-follows-the-house-style|communicating-clearly/SKILL.md|house style's points wherever
exchange-reaches-the-teaching-rules|communicating-clearly/SKILL.md|reach every part the person reads
escalation-names-the-tradeoff|asking-a-person-to-decide/SKILL.md|name the trade-off you want input on
problem-before-proposal|asking-a-person-to-decide/SKILL.md|states the problem and what it costs
restate-agreement-point-decisions|asking-a-person-to-decide/SKILL.md|asks the person to restate the decision in
questions-for-a-later-session-are-plain|asking-a-person-to-decide/SKILL.md|as the code of an item or an option
contract-declared-by-path|writing-documents/document-contract-format.md|declares its contract by path
contract-structure-decided-by-the-human|writing-documents/document-contract-format.md|locations they identify
contract-outcome-is-find-understand-use|writing-documents/document-contract-format.md|gates nothing
contract-structure-brief-fields|writing-documents/document-contract-format.md|reader outcome and these fields
contract-prose-contract-fields|writing-documents/document-contract-format.md|term list, code typography and
contract-absent-parts-default|writing-documents/document-contract-format.md|blocks no stage
teach-the-model-before-notation|writing-documents/references/teaching-the-reader.md|Explain the subject model
establish-actors-before-labels|writing-documents/references/teaching-the-reader.md|intended reader can say who acts
explain-what-the-reader-cannot-infer|writing-documents/references/teaching-the-reader.md|back into jargon
compare-then-principle-then-limit|writing-documents/references/teaching-the-reader.md|where the comparison breaks
one-name-one-entity|writing-documents/references/teaching-the-reader.md|uses one name for one entity
domain-roles-and-choices-kept-distinct|writing-documents/references/teaching-the-reader.md|producer and consumer roles
normative-text-traces-and-ambiguity-surfaces|writing-documents/references/teaching-the-reader.md|a rejected form names
no-invented-observations|writing-documents/references/teaching-the-reader.md|no tool produced
positive-subject-restrictions-recoverable|writing-documents/references/teaching-the-reader.md|condition stays recoverable from its rule
format-per-set-with-the-human|writing-documents/document-contract-format.md|part (format, media, renderers or viewing environments) turns on a dated
format-declares-media-and-environments|writing-documents/document-contract-format.md|versions, any generation step, and the viewing environments readers use
prose-contract-builds-on-its-base|writing-documents/document-contract-format.md|contract on the walk that states the point governs it
reader-checkpoints-scheduled-after-proof|writing-documents/document-contract-format.md|No editorial result stands for reader
house-style-task-headings|writing-documents/references/house-style.md|A task heading starts with a bare infinitive
house-style-introducing-steps|writing-documents/references/house-style.md|Introducing steps.** A complete sentence introduces a procedure
house-style-register|writing-documents/references/house-style.md|tone, with no slang
house-style-length|writing-documents/references/house-style.md|No length target
house-style-steps|writing-documents/references/house-style.md|needs first comes before the action
house-style-demonstratives|writing-documents/references/house-style.md|be unclear. It is a check
house-style-voice|writing-documents/references/house-style.md|reader does not need the actor
house-style-front-loading|writing-documents/references/house-style.md|their information-carrying words
house-style-keywords|writing-documents/references/house-style.md|states once that they carry their BCP 14 meaning
house-style-terms|writing-documents/references/house-style.md|first use on each page
house-style-code|writing-documents/references/house-style.md|literal values. A code block is fenced
house-style-example-labels|writing-documents/references/house-style.md|or "Fragment", and a fragment's label says what it omits
house-style-stock-phrasing|writing-documents/references/house-style.md|("leverage", "robust", "seamless"), and no reflexive list of three
house-style-simple-layout|writing-documents/references/house-style.md|least two subsections
house-style-normative-text-and-aids|writing-documents/references/house-style.md|before any text that follows
figure-answers-a-question-at-a-level|drawing-figures/figure-format.md|model and renderer distinct
decompose-where-levels-add-value|drawing-figures/figure-format.md|Run from context to detail
figure-states-scope-omissions-entry|drawing-figures/figure-format.md|labels sit on the elements they name
conventions-identifiable-notation-per-reader|drawing-figures/figure-format.md|colour never carries meaning alone
one-visual-vocabulary|drawing-figures/figure-format.md|adds a new diagram kind
text-reaches-figure-information|drawing-figures/figure-format.md|without narrating notation
place-by-question|drawing-figures/figure-format.md|lookup destination
derived-figure-agrees-with-its-source|drawing-figures/figure-format.md|notation cannot show
rendered-figure-ships-with-its-source|drawing-figures/figure-format.md|tool-generated SVG together
checks-establish-different-properties|drawing-figures/figure-format.md|none stands in for another
sketch-clauses|drawing-figures/figure-format.md|sketch in the simplest dialect
CASES

# -- Assertion 3: a house-style point keeps its wording and its one home -----
#
# The house-style points are values of a prose contract, so no kind binds
# them. Each point is pinned in `house-style.md` alone. A reworded point, and
# a point copied into another skill file, must both fail.

root="$(new_skill_set house-style-reworded)"
replace_text "${root%/core}/documents/craft/writing-documents/references/house-style.md" 'No length target' 'No length limit'
expect_dirty "${root}" "house-style-length: stated in [nowhere]" \
  "rewording a pinned house-style point is caught"

root="$(new_skill_set house-style-copied)"
printf '\nA task heading starts with a bare infinitive.\n' >>"${root%/core}/documents/craft/writing-documents/document-contract-format.md"
expect_dirty "${root}" "house-style-task-headings: stated in [" \
  "a house-style point copied into another file is caught"

# -- Assertion 1: an exchange reaches the figure contract and the house style -
#
# The spine loads `communicating-clearly` in every session, and that skill
# loads `writing-documents` for the house style and the teaching rules. The
# kinds of an exchange load `drawing-figures` themselves, and
# `asking-a-person-to-decide` loads it for a view drawn for a question. No
# core kind binds the figure rules, so a stub `requirements` kind stands in for
# the session kinds that do. Without both loads, the figure contract leaves
# that kind's path. The verbose run shows the edge from
# `communicating-clearly` to `writing-documents`.

# exchange_kind <root>: a stub `grove-requirements` that loads the spine and
# `drawing-figures`.
exchange_kind() {
  mkdir -p "$1/grove-requirements"
  cat >"$1/grove-requirements/SKILL.md" <<'EOF'
---
name: grove-requirements
description: A fixture kind of the conformance controls, bound by the exchange rules.
---

# requirements

**Load the `grove` skill now** — it is the shared spine and holds everything
this kind does not own. `grove` is the bare skill name. Then load the
`drawing-figures` skill.
EOF
}

root="$(new_skill_set exchange-edges)"
exchange_kind "${root}"
expect_clean "${root}" "exchange edges: the fixture reads clean"
run_core "${root}" --verbose
assert_output 'load     communicating-clearly/SKILL.md -> writing-documents' \
  "communicating-clearly gives an edge to writing-documents"
replace_text "${root%/core}/documents/craft/communicating-clearly/SKILL.md" \
  'load the `writing-documents`' 'load the documents'
run_core "${root}" --verbose
if printf '%s\n' "${out}" | command grep -qF 'communicating-clearly/SKILL.md -> writing-documents'; then
  bad "communicating-clearly without the load gives no edge to writing-documents"
else
  ok "communicating-clearly without the load gives no edge to writing-documents"
fi

root="$(new_skill_set exchange-figures)"
exchange_kind "${root}"
replace_text "${root}/grove-requirements/SKILL.md" 'Then load the' 'Then read the'
expect_clean "${root}" "the load of asking-a-person-to-decide alone reaches the figure contract"
replace_text "${root%/core}/documents/craft/asking-a-person-to-decide/SKILL.md" \
  'load the `drawing-figures`' 'load the figures'
expect_dirty "${root}" "figure-answers-a-question-at-a-level: drawing-figures/figure-format.md is not on grove-requirements's composed loaded path" \
  "a figure contract that no load of an exchange kind reaches is caught"

# -- Assertion 1: the spine is on a kind's path only through its load --------

root="$(new_skill_set kind-without-load)"
add_kind "${root}" planning
expect_clean "${root}" "kind without load: the fixture reads clean"
replace_text "${root}/grove-planning/SKILL.md" '**Load the `grove` skill now.**' '**Read the spine now.**'
expect_dirty "${root}" "bootstrap-order: grove/SKILL.md is not on grove-planning's composed loaded path" \
  "a kind that no longer loads the spine is caught"

# -- Assertion 3: a supporting file resolves through its skill's loads -------
#
# `grove-interview/procedure.md` names `brief-format.md` and loads no skill
# itself. It resolves in the spine because `grove-interview/SKILL.md` loads it,
# and a session reads the supporting file only after that `SKILL.md`. No core
# kind ships a supporting file, so the kind is a fixture.

root="$(new_skill_set inherited-load)"
mkdir -p "${root}/grove-interview"
cat >"${root}/grove-interview/SKILL.md" <<'EOF'
---
name: grove-interview
description: A fixture kind of the conformance controls, with a supporting file.
---

# interview

**Load the `grove` skill now** — it is the shared spine and holds everything
this kind does not own. `grove` is the bare skill name.

When the interview starts, read `procedure.md`.
EOF
cat >"${root}/grove-interview/procedure.md" <<'EOF'
# The interview procedure

When an answer settles a decision, write it into the brief by `brief-format.md`.
EOF
expect_clean "${root}" "a supporting file resolves through its skill's load"
replace_text "${root}/grove-interview/SKILL.md" '**Load the `grove` skill now**' '**Read the spine now**'
expect_dirty "${root}" 'missing file: grove-interview/procedure.md names `brief-format.md`' \
  "a supporting file loses the spine with its skill's load"

# -- Assertion 2: two kinds stating one kind-owned rule ----------------------
#
# The grain control. `finish-records-teardown-before-exit` is owned by
# `grove-finish/SKILL.md`. Its wording restated in `grove-planning/SKILL.md`
# gives it two owners. Both sites are a file called `SKILL.md`, so a sweep that
# reported sites skill-relative would collapse them to one site and read clean.
# Both kinds are core kinds, because core keeps them after every move.

root="$(new_skill_set two-kinds-one-rule)"
add_kind "${root}" finish
add_kind "${root}" planning
expect_clean "${root}" "two real kind skills side by side read clean"
printf '\nRecord the teardown before sending the exit signal.\n' \
  >>"${root}/grove-planning/SKILL.md"
expect_dirty "${root}" "finish-records-teardown-before-exit" \
  "one kind-owned rule stated by a second kind is caught"

# -- The finish ending: the record precedes the signal -----------------------

root="$(new_skill_set finish-ending)"
add_kind "${root}" finish
expect_clean "${root}" "the finish ending reads clean"
drop_lines "${root}/grove-finish/SKILL.md" 'Record the teardown before sending the exit signal'
expect_dirty "${root}" "finish-records-teardown-before-exit" \
  "removing the teardown-before-exit instruction is caught"

# -- The node close: its last step is present ---------------------------------
#
# `node-close-four-steps` pins the opening of the step that finishes a close.

root="$(new_skill_set node-close-step-missing)"
expect_clean "${root}" "node close step: the fixture reads clean"
drop_lines "${root}/grove/references/retire.md" 'If the check passes, finish the close'
expect_dirty "${root}" "node-close-four-steps" \
  "a node close without its finishing step is caught"

# -- A retired rule: its wording stays out --------------------------------------
#
# The owner retired `finishing-session-names-its-evidence`. Its wording is in
# the removed paraphrases, so its return to any file is caught.

root="$(new_skill_set retired-evidence-rule-returns)"
expect_clean "${root}" "retired rule: the fixture reads clean"
printf "\nThe session that finishes a producer names its provider evidence on that producer's reviews.\n" \
  >>"${root}/grove/references/decompose.md"
expect_dirty "${root}" "finishing-session-names-its-evidence" \
  "the retired evidence rule returning is caught"

# -- Load predicates ----------------------------------------------------------

root="$(new_skill_set bad-predicate)"
rules="${scratch}/bad-predicate/rules.tsv"
printf 'invented-rule\tgrove/SKILL.md\tB\tstatic(all)\t\n' >"${rules}"
run --skills "${root}" --rules "${rules}" --general "$(fixture_documents "${root}")"
assert_clean "load predicate: the fixture reads clean"
printf 'invented-rule\tgrove/SKILL.md\tB\twhenever\t\n' >"${rules}"
run --skills "${root}" --rules "${rules}" --general "$(fixture_documents "${root}")"
assert_dirty 'neither static(K) nor on(t) @ F' "an unreadable load predicate is caught"
printf 'invented-rule\tgrove/SKILL.md\tB\tstatic(22)\t\n' >"${rules}"
run --skills "${root}" --rules "${rules}" --general "$(fixture_documents "${root}")"
assert_dirty 'load predicate `static(22)` is neither' "the dropped kind count static(22) is unreadable"

# -- The forms of a directed load --------------------------------------------
#
# A core fixture without a general folder is the aggregate of core only, so a
# directed load of a skill that core does not ship fails. Each case shows that one form gives an edge, or
# that one form gives none until its mutation.

root="$(new_skill_set load-across-lines)"
expect_clean "${root}" "load across lines: the fixture reads clean"
printf '\nThen load the\n`absent-wrapped` skill.\n' >>"${root}/grove/SKILL.md"
expect_dirty "${root}" 'unresolved load: grove/SKILL.md loads `absent-wrapped`' \
  "a directed load that wraps across a line break is an edge"

root="$(new_skill_set load-with-emphasis)"
expect_clean "${root}" "load with emphasis: the fixture reads clean"
printf '\n**Load the** `absent-emphasised` _skill_.\n' >>"${root}/grove/SKILL.md"
expect_dirty "${root}" 'unresolved load: grove/SKILL.md loads `absent-emphasised`' \
  "a directed load with emphasis inside the phrase is an edge"

root="$(new_skill_set load-in-comment)"
printf '\n<!--\nLoad the `absent-commented` skill.\n-->\n' >>"${root}/grove/SKILL.md"
expect_clean "${root}" "a directed load inside an HTML comment is no edge"
drop_lines "${root}/grove/SKILL.md" '<!--'
drop_lines "${root}/grove/SKILL.md" '-->'
expect_dirty "${root}" 'unresolved load: grove/SKILL.md loads `absent-commented`' \
  "the same load outside the comment is an edge"

root="$(new_skill_set load-in-quote)"
printf '\n> Load the `absent-quoted` skill.\n' >>"${root}/grove/SKILL.md"
expect_clean "${root}" "a directed load inside a block quote is no edge"
replace_text "${root}/grove/SKILL.md" '> Load the `absent-quoted`' 'Load the `absent-quoted`'
expect_dirty "${root}" 'unresolved load: grove/SKILL.md loads `absent-quoted`' \
  "the same load outside the block quote is an edge"

# ---------------------------------------------------------------------------
# The fixture external pack
# ---------------------------------------------------------------------------
#
# Two members of one family, `grove-survey-a` and `grove-survey-b`, open with
# the exact text of the research kinds, so "Then load the `surveying-literature-and-prior-art`
# skill" gives an edge. `grove-survey-c` opens with the exact text of the
# combine step: it loads `grove` and names `references/review.md`, a resource
# of core. Its two fenced examples each name a skill that no pack ships.
#
# A backtick fence holds three backticks, so it flips the parity of the split
# on backticks. Inside such a fence, the name of an example falls outside the
# code span, and the parity alone hides the load. Only the tilde fence makes
# the fence rule itself load-bearing, so each fence has its own control.

# write_member <file> <kind> <last paragraph>
write_member() {
  {
    printf -- '---\nname: grove-%s\ndescription: A fixture kind of the conformance controls.\n---\n\n# %s\n\n' "$2" "$2"
    cat <<'EOF'
**Load the `grove` skill now.** Then load the `surveying-literature-and-prior-art` skill. These
are bare skill names. If your harness requires a plugin namespace, use the
namespace under which each skill is actually installed. Do not assume one. If
you cannot find or read a skill named here, follow the launch prompt's rule for
a missing kind skill.

`research-a` and `research-b` are one family with one procedure, and the
`surveying-literature-and-prior-art` skill is it: the goal, what the survey owes, what the pair
owes each other, and which output path each half writes. This skill states none
of it a second time. Everything else — the constraints, the bootstrap, and the
execute, decompose, retire and commit procedures — is the spine's.

EOF
    printf '%s\n' "$3"
  } >"$1"
}

# new_pack_fixture <name>: a core fixture and a fixture pack beside it. Prints
# the fixture directory, which holds `core/` and `pack/`.
new_pack_fixture() {
  local fixture="${scratch}/$1" pack skills
  new_skill_set "$1" >/dev/null
  pack="${fixture}/pack"
  skills="${pack}/skills"
  mkdir -p "${skills}/surveying-literature-and-prior-art/references" "${skills}/grove-survey-a" \
    "${skills}/grove-survey-b" "${skills}/grove-survey-c" "${pack}/conformance"

  cat >"${skills}/surveying-literature-and-prior-art/SKILL.md" <<'EOF'
---
name: surveying-literature-and-prior-art
description: The procedure of the fixture survey pair. Use when grove-survey-a or grove-survey-b directs you here.
---

# surveying-literature-and-prior-art

Each half of the fixture pair writes its own survey before it reads the other
half. The rest of the pair procedure is in `references/pair.md`.
EOF
  cat >"${skills}/surveying-literature-and-prior-art/references/pair.md" <<'EOF'
# The pair

Neither half of the fixture pair copies a finding from the other half.
EOF

  write_member "${skills}/grove-survey-a/SKILL.md" survey-a "This half writes the first survey."
  write_member "${skills}/grove-survey-b/SKILL.md" survey-b "This half writes the second survey."

  cat >"${skills}/grove-survey-c/SKILL.md" <<'EOF'
---
name: grove-survey-c
description: The fixture combine step of the conformance controls.
---

# survey-c

**Load the `grove` skill now.** It is the shared spine and holds everything
this kind does not own: the constraints, the bootstrap, and the execute,
decompose, retire and commit procedures. `grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill. What follows is
`survey-c`'s, and is stated nowhere else.

The fixture combine step reads `references/review.md` before it compares the
two surveys.

An example of the phrase, which is not an edge:

```markdown
Load the `no-such-skill` skill.
```

A second example uses a tilde fence:

~~~text
Load the `no-such-tilde-skill` skill.
~~~

The fixture combine step states each disagreement once.
EOF

  printf '%s\n' \
    '# The fixture pack'"'"'s rules.' \
    "$(printf 'fixture-family-writes-first\tsurveying-literature-and-prior-art/SKILL.md\tB\tstatic({survey-a,survey-b})\tEach half of the fixture pair writes its own survey before it reads the other half')" \
    "$(printf 'fixture-pair-copies-nothing\tsurveying-literature-and-prior-art/references/pair.md\tB\tstatic({survey-a,survey-b})\tNeither half of the fixture pair copies a finding from the other half')" \
    "$(printf 'fixture-combine-states-once\tgrove-survey-c/SKILL.md\tB\tstatic({survey-c})\tThe fixture combine step states each disagreement once')" \
    >"${pack}/conformance/rules.tsv"
  printf '%s\n' "${fixture}"
}

# run_alone <fixture>: the fixture pack alone.
run_alone() { run --pack "$1/pack" --alone; }

# run_aggregate <fixture> <argument>...: core's fixture with the fixture pack.
run_aggregate() {
  local fixture="$1"
  shift
  run_core "${fixture}/core" --pack "${fixture}/pack" "$@"
}

# -- The clean readings of the fixture pack ----------------------------------

fixture="$(new_pack_fixture pack-clean)"
run_aggregate "${fixture}" --verbose
assert_clean "the fixture aggregate reads clean"
assert_output 'load     grove-survey-a/SKILL.md -> surveying-literature-and-prior-art' \
  "the research kinds' opening text gives an edge to the family skill"
assert_output 'ref ok   grove-survey-c/SKILL.md -> grove/references/review.md' \
  "the aggregate resolves a resource of core in the spine"
run_alone "${fixture}"
assert_clean "the fixture pack alone reads clean"
assert_output 'external resource: grove-survey-c/SKILL.md names `references/review.md`, which resolves in `grove`' \
  "the pack alone lists a resource of core as an external resource"
assert_output 'external edge: grove-survey-a/SKILL.md loads `grove`' \
  "the pack alone lists the load of the spine as an external edge"

# -- Controls that must fail --------------------------------------------------

fixture="$(new_pack_fixture pack-missing-own-resource)"
run_alone "${fixture}"
assert_clean "missing pack resource: the pack alone reads clean"
run_aggregate "${fixture}"
assert_clean "missing pack resource: the aggregate reads clean"
printf '\nThe pair also keeps `references/absent.md`.\n' >>"${fixture}/pack/skills/surveying-literature-and-prior-art/SKILL.md"
run_alone "${fixture}"
assert_dirty 'missing file: surveying-literature-and-prior-art/SKILL.md names `references/absent.md`' \
  "alone, a pack resource that the pack does not ship is a missing file"
run_aggregate "${fixture}"
assert_dirty 'missing file: surveying-literature-and-prior-art/SKILL.md names `references/absent.md`' \
  "in the aggregate, a pack resource that the pack does not ship is a missing file"

fixture="$(new_pack_fixture pack-missing-core-resource)"
run_aggregate "${fixture}"
assert_clean "missing core resource: the aggregate reads clean"
printf '\nIt also reads `references/absent-core.md`.\n' >>"${fixture}/pack/skills/grove-survey-c/SKILL.md"
run_aggregate "${fixture}"
assert_dirty 'missing file: grove-survey-c/SKILL.md names `references/absent-core.md`' \
  "in the aggregate, a resource that core does not ship is a missing file"
run_alone "${fixture}"
assert_clean "alone, the same resource reads clean"
assert_output 'external resource: grove-survey-c/SKILL.md names `references/absent-core.md`' \
  "alone, the same resource is listed as an external resource"

fixture="$(new_pack_fixture pack-member-without-family)"
run_alone "${fixture}"
assert_clean "member without family: the pack alone reads clean"
run_aggregate "${fixture}"
assert_clean "member without family: the aggregate reads clean"
replace_text "${fixture}/pack/skills/grove-survey-a/SKILL.md" ' Then load the `surveying-literature-and-prior-art` skill.' ''
run_alone "${fixture}"
assert_dirty "fixture-family-writes-first: surveying-literature-and-prior-art/SKILL.md is not on grove-survey-a's composed loaded path" \
  "alone, a member that no longer loads its family skill is caught"
run_aggregate "${fixture}"
assert_dirty "fixture-family-writes-first: surveying-literature-and-prior-art/SKILL.md is not on grove-survey-a's composed loaded path" \
  "in the aggregate, a member that no longer loads its family skill is caught"

fixture="$(new_pack_fixture pack-kind-without-spine)"
run_aggregate "${fixture}"
assert_clean "pack kind without spine: the aggregate reads clean"
replace_text "${fixture}/pack/skills/grove-survey-b/SKILL.md" '**Load the `grove` skill now.** ' ''
run_aggregate "${fixture}"
assert_dirty "bootstrap-order: grove/SKILL.md is not on grove-survey-b's composed loaded path" \
  "a pack kind that no longer loads the spine puts the static(all) rows off its path"

fixture="$(new_pack_fixture pack-unknown-load)"
run_aggregate "${fixture}"
assert_clean "unknown load: the aggregate reads clean"
printf '\nLoad the `absent-skill` skill.\n' >>"${fixture}/pack/skills/grove-survey-c/SKILL.md"
run_aggregate "${fixture}"
assert_dirty 'unresolved load: grove-survey-c/SKILL.md loads `absent-skill`' \
  "in the aggregate, a load of a skill that no pack ships is unresolved"
run_alone "${fixture}"
assert_clean "alone, the same load reads clean"
assert_output 'external edge: grove-survey-c/SKILL.md loads `absent-skill`' \
  "alone, the same load is listed as an external edge"

fixture="$(new_pack_fixture pack-unfenced-example)"
run_aggregate "${fixture}"
assert_clean "a backtick-fenced example of a directed load is no edge"
drop_lines "${fixture}/pack/skills/grove-survey-c/SKILL.md" '```'
run_aggregate "${fixture}"
assert_dirty 'unresolved load: grove-survey-c/SKILL.md loads `no-such-skill`' \
  "the example without its backtick fence is an unresolved load"

fixture="$(new_pack_fixture pack-unfenced-tilde-example)"
run_aggregate "${fixture}"
assert_clean "a tilde-fenced example of a directed load is no edge"
drop_lines "${fixture}/pack/skills/grove-survey-c/SKILL.md" '~~~'
run_aggregate "${fixture}"
assert_dirty 'unresolved load: grove-survey-c/SKILL.md loads `no-such-tilde-skill`' \
  "the example without its tilde fence is an unresolved load"

fixture="$(new_pack_fixture pack-states-core-phrase)"
run_aggregate "${fixture}"
assert_clean "pack states core phrase: the aggregate reads clean"
printf '\nRoutine checks have no per-leaf reviewer quota.\n' \
  >>"${fixture}/pack/skills/grove-survey-c/SKILL.md"
run_aggregate "${fixture}"
assert_dirty "review-budget: stated in [grove-survey-c/SKILL.md,grove/references/execute.md]" \
  "a pack file that states a pinned phrase of core is a second owner"

fixture="$(new_pack_fixture core-states-pack-phrase)"
run_aggregate "${fixture}"
assert_clean "core states pack phrase: the aggregate reads clean"
printf '\nThe fixture combine step states each disagreement once.\n' \
  >>"${fixture}/core/grove/references/decompose.md"
run_aggregate "${fixture}"
assert_dirty "fixture-combine-states-once: stated in [grove-survey-c/SKILL.md,grove/references/decompose.md]" \
  "a core file that states a pinned phrase of the pack is a second owner"

fixture="$(new_pack_fixture pack-duplicate-skill)"
second="${fixture}/second"
mkdir -p "${second}/skills/other-skill" "${second}/conformance"
printf -- '---\nname: other-skill\ndescription: A second fixture pack.\n---\n\nA skill of a second pack.\n' \
  >"${second}/skills/other-skill/SKILL.md"
printf '# A second fixture pack, with no rows.\n' >"${second}/conformance/rules.tsv"
run_aggregate "${fixture}" --pack "${second}"
assert_clean "duplicate skill: the aggregate of two packs reads clean"
mv "${second}/skills/other-skill" "${second}/skills/surveying-literature-and-prior-art"
run_aggregate "${fixture}" --pack "${second}"
assert_dirty 'duplicate skill: `surveying-literature-and-prior-art` is shipped by pack' \
  "two packs that ship one skill name are caught"

fixture="$(new_pack_fixture pack-duplicate-row)"
run_aggregate "${fixture}"
assert_clean "duplicate row: the aggregate reads clean"
printf 'review-budget\tsurveying-literature-and-prior-art/SKILL.md\tS\tstatic(all)\t\n' >>"${fixture}/pack/conformance/rules.tsv"
run_aggregate "${fixture}"
assert_dirty 'duplicate row: rule `review-budget` is in the manifest of core and in the manifest of pack' \
  "two manifests that hold one rule ID are caught"

fixture="$(new_pack_fixture pack-absent-owner)"
run_alone "${fixture}"
assert_clean "absent owner: the pack alone reads clean"
run_aggregate "${fixture}"
assert_clean "absent owner: the aggregate reads clean"
printf 'fixture-absent-owner\tsurveying-literature-and-prior-art/references/absent.md\tS\tstatic(all)\t\n' \
  >>"${fixture}/pack/conformance/rules.tsv"
run_alone "${fixture}"
assert_dirty 'unshipped owner: fixture-absent-owner names the owner `surveying-literature-and-prior-art/references/absent.md`' \
  "alone, a row whose owner file is absent is caught"
run_aggregate "${fixture}"
assert_dirty 'unshipped owner: fixture-absent-owner names the owner `surveying-literature-and-prior-art/references/absent.md`' \
  "in the aggregate, a row whose owner file is absent is caught"

fixture="$(new_pack_fixture pack-foreign-owner)"
run_alone "${fixture}"
assert_clean "foreign owner: the pack alone reads clean"
run_aggregate "${fixture}"
assert_clean "foreign owner: the aggregate reads clean"
printf 'fixture-core-owner\tgrove/references/execute.md\tS\tstatic(all)\t\n' \
  >>"${fixture}/pack/conformance/rules.tsv"
run_alone "${fixture}"
assert_dirty 'unshipped owner: fixture-core-owner names the owner `grove/references/execute.md`' \
  "alone, a row whose owner is in another pack is caught"
run_aggregate "${fixture}"
assert_dirty 'unshipped owner: fixture-core-owner names the owner `grove/references/execute.md`' \
  "in the aggregate, a row whose owner is in another pack is caught"

# -- Assertion 3: a sibling path into another skill of the pack --------------
#
# `discussing-designs-with-diagrams` in the design pack reads `grove-design`'s guide
# through `../grove-design/...`. A pack is one skill source, and a `../` path
# that stays inside the source works. With `grove-design` beside it, the path
# resolves.
#
# Without it, the token must fail. It must not fall into the grammar class,
# whose case for a leading `.` once took every `../` token, and so read clean
# over any sibling path. These controls come from Grove's `2482666b456`.

design_pack="$(cd "${script_dir}/../design/plugins/design" && pwd)"

# new_sibling_pack <name>: an empty fixture pack with a manifest of no rows.
# Prints the pack directory.
new_sibling_pack() {
  local pack="${scratch}/$1/pack"
  mkdir -p "${pack}/skills" "${pack}/conformance"
  printf '# A fixture pack of the sibling controls, with no rows.\n' >"${pack}/conformance/rules.tsv"
  printf '%s\n' "${pack}"
}

pack="${scratch}/sibling-resolves/pack"
mkdir -p "${pack%/pack}"
cp -R "${design_pack}" "${pack}"
run --pack "${pack}" --alone --verbose
assert_clean "the design pack alone reads clean"
assert_output 'ref ok   discussing-designs-with-diagrams/SKILL.md -> grove-design/references/visual-design-discussion.md' \
  "a non-kind skill's sibling path that resolves in its own pack is an edge"

pack="$(new_sibling_pack sibling-dangling)"
cp -R "${design_pack}/skills/discussing-designs-with-diagrams" "${pack}/skills/discussing-designs-with-diagrams"
run --pack "${pack}" --alone
assert_dirty 'sibling path `../grove-design/references/visual-design-discussion.md`' \
  "a sibling path that does not resolve is caught"

pack="$(new_sibling_pack sibling-escapes-source)"
mkdir -p "${pack}/skills/entry"
printf -- '---\nname: entry\n---\n\nRead `../../PROVENANCE.md`.\n' >"${pack}/skills/entry/SKILL.md"
run --pack "${pack}" --alone
assert_dirty "cannot classify" \
  "a path that climbs out of the skills directory is not a sibling"

pack="$(new_sibling_pack sibling-other-pack)"
root="$(new_skill_set sibling-other-pack)"
mkdir -p "${pack}/skills/entry"
printf -- '---\nname: entry\n---\n\nRead `../grove/references/execute.md`.\n' >"${pack}/skills/entry/SKILL.md"
run_core "${root}" --pack "${pack}"
assert_dirty 'sibling path `../grove/references/execute.md`' \
  "a sibling path into a skill of another pack is caught where that skill exists"

# ---------------------------------------------------------------------------
# General folders
# ---------------------------------------------------------------------------
#
# `docs/adr/skills-are-layered-by-subject.md`, "Checks", states the rule. No
# row has moved into a general folder yet, so these controls use fixture
# general folders. A fixture core gets only the general folders that
# `--general` names.
#
# The fixture core is the spine with the real `grove-planning`. The planning
# kind loads `fixture-asking`, and the spine loads `fixture-records` under a
# condition and `fixture-practice` always. Each of the three general folders
# holds one of those skills under `craft/`:
#
#   asking    `fixture-asking`, whose `SKILL.md` names the owner file of its
#             rows, and the kind `grove-ask` that loads it
#   records   `fixture-records`, with no kind directory, as the process folder
#   practice  `fixture-practice`, whose row binds every kind
#
# The asking folder has two rows. One binds only its own kind, so its alone
# run checks the whole Grove half. The other also binds `planning`, which
# the folder does not ship, so its alone run reports that half as not checked.

# write_general <source> <manifest rows>: an empty general folder with a
# manifest that holds the rows.
write_general() {
  mkdir -p "$1/craft" "$1/conformance"
  printf '%s\n' "# A fixture general folder of the conformance controls." "$2" >"$1/conformance/rules.tsv"
}

# new_general_fixture <name>: a core fixture and three general folders beside
# it. Prints the fixture directory, which holds `core/`, `asking/`,
# `records/` and `practice/`.
new_general_fixture() {
  local fixture="${scratch}/$1" root
  root="$(new_skill_set "$1")"
  add_kind "${root}" planning
  printf '\nBefore you ask a person to decide, load the `fixture-asking` skill.\n' \
    >>"${root}/grove-planning/SKILL.md"
  printf '\nWhen considering a fixture record, load the `fixture-records` skill.\n\nAt your first step of work, load the `fixture-practice` skill.\n' \
    >>"${root}/grove/SKILL.md"

  write_general "${fixture}/asking" "$(printf '%s\n' \
    "$(printf 'fixture-asking-states-the-cost\tfixture-asking/references/rules.md\tB\tstatic({ask})\tA fixture request states what the problem costs')" \
    "$(printf 'fixture-asking-names-the-trade-off\tfixture-asking/references/rules.md\tB\tstatic({planning,ask})\tA fixture request names the trade-off it wants input on')")"
  mkdir -p "${fixture}/asking/craft/fixture-asking/references" "${fixture}/asking/skills/grove-ask"
  cat >"${fixture}/asking/craft/fixture-asking/SKILL.md" <<'EOF'
---
name: fixture-asking
description: Ask a fixture person to decide. Use before you ask a person to decide.
---

# fixture-asking

Before you ask, read `references/rules.md`.
EOF
  cat >"${fixture}/asking/craft/fixture-asking/references/rules.md" <<'EOF'
# The rules for a request

A fixture request states what the problem costs. A fixture request names the
trade-off it wants input on.
EOF
  cat >"${fixture}/asking/skills/grove-ask/SKILL.md" <<'EOF'
---
name: grove-ask
description: A fixture kind of the conformance controls, in a general folder.
---

# ask

**Load the `grove` skill now.** Then load the `fixture-asking` skill.
EOF

  write_general "${fixture}/records" \
    "$(printf 'fixture-record-names-its-decision\tfixture-records/SKILL.md\tB\ton(considering a fixture record) @ grove/SKILL.md\tA fixture record names its decision in its title')"
  mkdir -p "${fixture}/records/craft/fixture-records"
  cat >"${fixture}/records/craft/fixture-records/SKILL.md" <<'EOF'
---
name: fixture-records
description: Keep a fixture record. Use when you consider a fixture record.
---

# fixture-records

A fixture record names its decision in its title.
EOF

  write_general "${fixture}/practice" \
    "$(printf 'fixture-practice-runs-the-task-file\tfixture-practice/SKILL.md\tB\tstatic(all)\tA fixture practice runs through the fixture task file')"
  mkdir -p "${fixture}/practice/craft/fixture-practice"
  cat >"${fixture}/practice/craft/fixture-practice/SKILL.md" <<'EOF'
---
name: fixture-practice
description: Run fixture work through its task file. Use at your first step of work.
---

# fixture-practice

A fixture practice runs through the fixture task file.
EOF
  printf '%s\n' "${fixture}"
}

# run_general_core <fixture> <argument>...: the run of core over the fixture
# core and its three general folders.
run_general_core() {
  local fixture="$1"
  shift
  run_core "${fixture}/core" --general "${fixture}/asking" --general "${fixture}/records" \
    --general "${fixture}/practice" "$@"
}

# run_general_alone <fixture> <folder>: one fixture general folder alone.
run_general_alone() { run --general "$1/$2" --alone; }

# -- The clean readings of the general folders -------------------------------

fixture="$(new_general_fixture general-clean)"
run_general_core "${fixture}" --verbose
assert_clean "the run of core with three general folders reads clean"
assert_output 'path     fixture-asking: 2 files' \
  "a general skill's loaded path starts at its own SKILL.md"
# The three fixture skills hold 4 rows. The folder `documents` adds its twelve
# skills and its 48 behavioural rows that a trigger binds, because the run has
# kinds. Its rows that list kinds name no kind of this run, so the fixture
# manifest leaves them out.
assert_output '15 general skill(s), 52 entry-path checked, 0 with the Grove half not checked' \
  "the run of core checks the entry half of each general row"
run_general_alone "${fixture}" asking
assert_clean "the asking folder alone reads clean"
assert_output 'not checked: the Grove half of fixture-asking-names-the-trade-off' \
  "alone, a row that binds a kind of another folder has its Grove half not checked"
if printf '%s\n' "${out}" | command grep -qF 'not checked: the Grove half of fixture-asking-states-the-cost'; then
  bad "alone, a row whose kinds the folder ships has its Grove half checked"
else
  ok "alone, a row whose kinds the folder ships has its Grove half checked"
fi
assert_output '1 general skill(s), 2 entry-path checked, 1 with the Grove half not checked' \
  "alone, a row whose Grove half is not checked is counted apart"
# The kind `ask` passes both rows. Only the row whose kinds the folder ships
# counts as delivered.
assert_output 'rules  2 single-source checked, 1 loaded-path checked' \
  "alone, a row whose Grove half is not checked is not counted as delivered"
run_general_alone "${fixture}" records
assert_clean "a general folder without a kind directory reads clean alone"
assert_output 'not checked: the Grove half of fixture-record-names-its-decision' \
  "alone, a row that a trigger binds has its Grove half not checked"

# -- Controls that must fail --------------------------------------------------

fixture="$(new_general_fixture general-kind-without-load)"
run_general_core "${fixture}"
assert_clean "kind without general load: the run of core reads clean"
drop_lines "${fixture}/core/grove-planning/SKILL.md" 'load the `fixture-asking` skill'
run_general_core "${fixture}"
assert_dirty "fixture-asking-names-the-trade-off: fixture-asking/references/rules.md is not on grove-planning's composed loaded path" \
  "a Grove skill without its directed load of a general skill fails the run of core"

fixture="$(new_general_fixture general-entry-unreached)"
run_general_alone "${fixture}" asking
assert_clean "entry half: the asking folder alone reads clean"
drop_lines "${fixture}/asking/craft/fixture-asking/SKILL.md" 'references/rules.md'
run_general_alone "${fixture}" asking
assert_dirty "fixture-asking-states-the-cost: fixture-asking/references/rules.md is not on the loaded path of the general skill fixture-asking" \
  "a general skill whose SKILL.md no longer reaches a rule's owner fails its alone run"

fixture="$(new_general_fixture general-unseen-local-kind)"
run_general_alone "${fixture}" asking
assert_clean "local kind of an unchecked row: the asking folder alone reads clean"
drop_lines "${fixture}/asking/skills/grove-ask/SKILL.md" 'fixture-asking'
run_general_alone "${fixture}" asking
assert_dirty "fixture-asking-names-the-trade-off: fixture-asking/references/rules.md is not on grove-ask's composed loaded path" \
  "alone, a row whose Grove half is not checked still checks the kinds that the folder ships"

fixture="$(new_general_fixture general-folder-missing)"
run_general_core "${fixture}"
assert_clean "missing general folder: the run of core reads clean"
run_core "${fixture}/core" --general "${fixture}/asking" --general "${fixture}/records"
assert_dirty 'unresolved load: grove/SKILL.md loads `fixture-practice`, which no supplied pack ships' \
  "a run of core without one of the general folders fails on the unanswered load"

fixture="$(new_general_fixture general-row-binds-no-kind)"
run_general_core "${fixture}"
assert_clean "row that binds no kind: the run of core reads clean"
replace_text "${fixture}/records/conformance/rules.tsv" '@ grove/SKILL.md' '@ grove/references/absent-trigger.md'
run_general_core "${fixture}"
assert_dirty 'fixture-record-names-its-decision: load predicate `on(considering a fixture record) @ grove/references/absent-trigger.md` binds no kind of the run' \
  "a general row whose predicate binds no kind fails the run of core"
run_general_alone "${fixture}" records
assert_clean "alone, the same row reads clean"
assert_output 'not checked: the Grove half of fixture-record-names-its-decision' \
  "alone, the same row has its Grove half not checked"

# -- A listed kind that no folder of the run ships --------------------------
#
# A run of core lacks the packs that ship some kinds, such as the
# requirements pack. A general row that lists only such kinds has its Grove
# half not checked, as in an alone run. A trigger that binds no kind still
# fails, by the control above.

fixture="$(new_general_fixture general-listed-kind-absent)"
printf 'fixture-record-for-an-absent-kind\tfixture-records/SKILL.md\tB\tstatic({absent})\tA fixture record for an absent kind\n' \
  >>"${fixture}/records/conformance/rules.tsv"
printf '\nA fixture record for an absent kind names that kind.\n' \
  >>"${fixture}/records/craft/fixture-records/SKILL.md"
run_general_core "${fixture}"
assert_clean "a general row that lists only an absent kind reads clean in the run of core"
assert_output 'not checked: the Grove half of fixture-record-for-an-absent-kind, whose predicate `static({absent})` lists only kinds that no folder of the run ships' \
  "a general row that lists only an absent kind has its Grove half not checked"
assert_output '15 general skill(s), 53 entry-path checked, 1 with the Grove half not checked' \
  "a general row that lists only an absent kind is counted apart"

# -- A general folder named twice is read once --------------------------------
#
# The pack record names communication and engineering, so `check-packs.sh`
# names a general folder with --pack. A copy of the folder at another path is
# a second folder, and its skills are duplicates.

fixture="$(new_general_fixture general-named-twice)"
run_general_core "${fixture}" --pack "${fixture}/asking"
assert_clean "a --pack that is a general folder of the run is read once"
cp -R "${fixture}/asking" "${fixture}/asking-copy"
run_general_core "${fixture}" --general "${fixture}/asking-copy"
assert_dirty 'duplicate skill: `fixture-asking` is shipped by asking' \
  "a copy of a general folder at another path is a duplicate"

# A symbolic link names the same directory, so it is the same folder. The
# runner compares source directories by their physical path.
fixture="$(new_general_fixture general-named-by-alias)"
ln -s "${fixture}/asking" "${fixture}/asking-alias"
run_general_core "${fixture}" --pack "${fixture}/asking-alias"
assert_clean "a --pack alias of a general folder of the run is read once"
ln -s "${skills_root}/communication/plugins/communication" "${scratch}/communication-alias"
run --pack "${scratch}/communication-alias" --alone
assert_output 'general communication ' \
  "alone, a --pack alias of a shipped general folder is read as that general folder"

# -- A manifest alone does not make core a fixture ----------------------------
#
# Only a core that --skills names is a fixture. With --rules alone the run
# still reads the shipped core, so it supplies the shipped general folders.

run --rules "${core_manifest}"
assert_clean "the shipped manifest named by --rules reads clean"
for folder in communication process engineering; do
  assert_output "general ${folder} " \
    "the shipped core with --rules alone supplies the ${folder} folder"
done

# -- Only a general folder has its craft directory read -----------------------

fixture="$(new_general_fixture general-craft-of-a-pack)"
run_core "${fixture}/core" --general "${fixture}/asking" --general "${fixture}/records" \
  --pack "${fixture}/practice"
assert_dirty 'unresolved load: grove/SKILL.md loads `fixture-practice`' \
  "the craft directory of a folder that is not general is not read"

# -- A sibling path stays in its own root --------------------------------------
#
# `skills/` and `craft/` are separate roots. A sibling path from a general
# skill reaches another general skill. The same path into a kind skill of the
# folder does not resolve on disk.

fixture="$(new_general_fixture general-sibling)"
mkdir -p "${fixture}/asking/craft/fixture-helper"
printf -- '---\nname: fixture-helper\ndescription: A fixture helper.\n---\n\n# fixture-helper\n' \
  >"${fixture}/asking/craft/fixture-helper/SKILL.md"
printf '\nThe helper is `../fixture-helper/SKILL.md`.\n' \
  >>"${fixture}/asking/craft/fixture-asking/SKILL.md"
run_general_alone "${fixture}" asking
assert_clean "a sibling path into another general skill resolves"
replace_text "${fixture}/asking/craft/fixture-asking/SKILL.md" '`../fixture-helper/SKILL.md`' '`../grove-ask/SKILL.md`'
run_general_alone "${fixture}" asking
assert_dirty 'missing file: fixture-asking/SKILL.md names the sibling path `../grove-ask/SKILL.md`' \
  "a sibling path from a general skill into the kind directory is caught"

# -- Usage --------------------------------------------------------------------

run --alone
assert_usage "--alone without a pack is refused"
fixture="$(new_pack_fixture usage-two-alone)"
run --pack "${fixture}/pack" --pack "${fixture}/pack" --alone
assert_usage "--alone with two packs is refused"
run --pack "${fixture}/pack" --alone --skills "${fixture}/core"
assert_usage "--alone with core's --skills is refused"
run --pack "${fixture}/pack" --general "${fixture}/pack" --alone
assert_usage "--alone with a pack and a general folder is refused"
mkdir -p "${scratch}/usage-empty/conformance"
printf '# No rows.\n' >"${scratch}/usage-empty/conformance/rules.tsv"
run --general "${scratch}/usage-empty"
assert_usage "a general folder without skills/ or craft/ is refused"
rm "${fixture}/pack/conformance/rules.tsv"
run --pack "${fixture}/pack"
assert_usage "a pack without a manifest is refused"

# -- Report ------------------------------------------------------------------

echo "controls ${passed} passed, ${failed} failed"
((failed == 0))
