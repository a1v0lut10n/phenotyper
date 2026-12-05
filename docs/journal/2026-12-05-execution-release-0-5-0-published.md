---
date: 2026-12-05
type: journal
components: []
aspects: []
---

# Execution: 0.5.0 published — both crates on crates.io, and a first GitHub release

- **When:** 2026-12-05 16:04 local

## Context

The release was prepared in PR #34 (the version, the how-to's
dependency line, a journal entry of what 0.5.0 holds). This entry is
what was done once it was merged.

## Details

- **Tag**: `v0.5.0`, annotated, on the merge commit `9a4a1c3`,
  pushed.
- **crates.io**: `phenotyper` 0.5.0, then `phenotyper-cli` 0.5.0,
  each published from a clean worktree of the tag. The CLI can only
  be verified once the library is in the index, which is why the
  order matters and why it had no dry run before.
- **Checked from the registry**: `cargo install phenotyper-cli
  --version 0.5.0` into an empty root builds (so the published
  library generates its parser from the packaged grammar, with
  grammr 0.2 and its `constraints` feature from crates.io), reports
  `phenotyper 0.5.0`, checks `docs/examples/csv.pht` without
  errors, and gives a syntax error with its line, column and what
  was expected.
- **GitHub release**: "Phenotyper 0.5.0" on the tag, the first
  release of this repository on GitHub (0.2.0 to 0.4.1 are tags
  only). Its notes give what changed, what breaks
  (`parser::phenotyper_actions` and `parser::parse_md` gone;
  `parser::ast`, `parser::Source`, `parser::Phenotype`; the
  output of `dump-ast`), how to install, and link ADR-0001 at the
  tag.

With this release no project of the workspace parses with Rustemo:
colap, claimr and phenotyper generate their parsers with grammr.

Not done, and nobody's task yet: a changelog file (the repository has
none; the GitHub release is the only account of a version besides
the journal).

## Links

- Release: <https://github.com/a1v0lut10n/phenotyper/releases/tag/v0.5.0>
- crates.io: <https://crates.io/crates/phenotyper/0.5.0>,
  <https://crates.io/crates/phenotyper-cli/0.5.0>
- `docs/journal/2026-12-05-execution-release-0-5-0-prepared.md`
- `docs/decisions/ADR-0001-lr1-parser-generated-by-grammr.md`
