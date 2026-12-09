# ProcessSkills provenance

The three skills of this pack came from Grove's common skill, `grove`. The
snapshot commit `d6f362ff` on Ravel's `main` holds the original files, at
`looper/plugins/grove/skills/grove/`. That commit holds Grove's `main` at
commit `a0e7825e`, the release commit of Grove v22.15.0. The task
`process-skills-k187` moved them here, and it made their Grove words
general.

| Skill | Original file | File now |
|---|---|---|
| `recording-decisions` | `ADR-FORMAT.md` | `decision-record-format.md` |
| `writing-specs` | `SPEC-FORMAT.md` | `spec-format.md` |
| `keeping-the-glossary` | `CONTEXT-FORMAT.md` | `glossary-format.md` |

Two files adapt upstream text under the MIT licence. Each keeps its
provenance comment, and its skill keeps the licence notice in `LICENSES/`.

- `spec-format.md` adapts the language of requirements and scenarios of
  OpenSpec, `Fission-AI/OpenSpec`, <https://openspec.dev/>.
  `writing-specs/LICENSES/openspec.LICENSE` holds the notice.
- `glossary-format.md` adapts `mattpocock/skills` at commit `b8be62ff`, with
  further rules from commit `d574778f`. Its provenance comment names each
  source file. `keeping-the-glossary/LICENSES/mattpocock-skills.LICENSE`
  holds the notice.

`decision-record-format.md` adapts no upstream text.
