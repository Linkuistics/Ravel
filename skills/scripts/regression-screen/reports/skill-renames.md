# What the skill renames changed

On 12 December 2026 the owner approved a one-time exception for the names
in [the screen's mapping](../README.md#the-tasks). Each screened skill
had to pass two checks. Reversing only its approved name substitutions had
to recover its files exactly. Ravel also had to deliver the same skills and
each load had to reach the same target.

All four passed. No new comparison of model behaviour ran. A name alone
might change when a model chooses a skill or how it follows the text.
The earlier screen reports describe only the versions that they measured.

## File comparison

The baseline was commit `51efc1c0f5b74490e5635f89af2cb147a92a680a`.
The other tree was the version of the packs in the change that added this
report. Both came from version control, without local caches. For each
pair, compare the relative paths and file modes under the skill directory.
In a copy of each new file, replace only the new name in the table with
its previous name. Compare every resulting file byte for byte with the
baseline. For the draft, replace only the name of its editorial procedure.

| Skill in the baseline | New name in the files | Files compared | Substitutions | Baseline and restored digest | Renamed digest |
| --- | --- | ---: | ---: | --- | --- |
| `technical-communication` | `writing-in-controlled-english` | 17 | 14 | `1598fa93be8d` | `24f3faa1596e` |
| `coding-style-python` | `applying-python-coding-conventions` | 1 | 1 | `f26312a39858` | `e51b15ee41bb` |
| `doubt-driven-development` | `challenging-decisions-during-development` | 4 | 1 | `a5bd5bd96d00` | `2dc8d8bd3cc6` |
| `grove-draft` | `coordinating-editorial-stages` for `editorial-family` | 1 | 3 | `82c028851df2` | `d09662414c01` |
| `editorial-family` (draft dependency) | `coordinating-editorial-stages` | 1 | 1 | `424f059dc0b5` | `7d12e883fed8` |

The digests use the first 12 hexadecimal digits of the screen's
`tree_digest` in `harness.py`. That SHA-256 includes each relative path,
execute flag, byte length and file content in sorted path order.

The writing rules changed in the name, description and heading, the two
always-on messages and the three scripts. The state path, including
`technical-communication/off`, stayed intact. The Python skill, the
decision challenge and the editorial procedure changed only in the name
field. The upstream credit in the decision challenge kept the upstream
name. The three draft references were in `SKILL.md` at lines 9, 17 and 141.
As a control, changing "Then load" to "Then skip" as well failed the byte
comparison.

## Delivery and loads

Use the seven sources of `skills/scripts/pack-form.py` for both trees,
including `process`. Select the writing rules by the name in that tree.
For each tree, `ravel inspect-config --json` gave the same 55 bare-name
mappings on the Claude Code and Codex routes. Applying the 17 approved
renames to the baseline mappings reproduced every candidate identifier
with its namespace. Using the new writing name on the baseline instead
gave `skill_not_found`.

For each tree, run the conformance checker from `skills/` with the three
external packs and the default general folders.

```sh
bash scripts/conformance.sh --verbose --pack design/plugins/design \
  --pack research/plugins/research --pack requirements/plugins/requirements
```

Compare the sorted `load` and `ref ok` rows after replacing each renamed
skill directory or target in the baseline. All 66 directed loads and 136
file references matched individually. Each target skill was in Ravel's
map. Each target file existed in the indicated pack.

- The writing rules kept their reference files. The decision skill still
  reaches the writing rules' `references/decision-requests.md`.
- The Python skill has no directed load. The decision challenge kept both
  its spawn and measurement references.
- The draft still loads `grove`, the editorial procedure and
  `writing-documents`. The common skill loads `maintaining-the-glossary`.
  Restoring just the old editorial load in a scratch draft failed the
  aggregate check with an unresolved load.

The root tasks `check:pack-form` and `check:regression-screen` use a
development build of Ravel with stand-ins for the harnesses. The first
checks the delivered names and the hooks, including the off switch.
The second checks the selections in Ravel's previews for the original,
simplified and unguided variants of `tc-readme`, `py-module`,
`doubt-rename` and `draft-missing`. Both guided drafts receive the same
common skill and eleven general skills. The editorial procedure follows
the name that each draft actually loads.
