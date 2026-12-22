# 012 — Portable SDLC Harness v2

## Purpose

Upgrade the repository's local SDLC harness so every engineering increment is
strictly spec-driven and test-driven, works across standard Linux/macOS dev
environments (not only the original author's conda machine), and verifies both
the Rust core and the VS Code extension in one gate.

## Requirements

- `scripts/env.sh` must remain compatible with the conda `rustbuild` setup when
  `$HOME/anaconda3/etc/profile.d/conda.sh` and the `rustbuild` env exist, and
  gracefully fall back to the host system compiler (`cc`/`gcc`) and `~/.cargo/bin`
  + `/opt/cargo/bin` when conda is absent.
- `harness/gate.sh` must verify:
  1. `state/tasks.json` integrity (unique IDs, contiguous priorities, valid
     statuses, `completed_at` on `done`, existing `spec` path, valid acyclic
     `depends_on` references, non-empty `verification.tests`).
  2. Stale `in_progress` tasks and `state/progress.md` freshness (warnings).
  3. Git working tree status (warning if dirty).
  4. Shell syntax (`bash -n` / `sh -n`) across `init.sh`, `install.sh`,
     `scripts/*.sh`, `harness/*.sh`, and `tests/*.sh`.
  5. Zero placeholder markers (`TODO`, `FIXME`, `unimplemented!`, `todo!`) in
     `src/` and `vscode/src/`.
  6. Rust quality gates: `cargo fmt --check`,
     `cargo clippy --all-targets --all-features -- -D warnings`, and
     `cargo test --all-features`.
  7. Repository contract scripts: `tests/package.sh`, `tests/install.sh`,
     `tests/docs.sh`, `tests/workflows.sh`.
  8. VS Code extension gate when `vscode/node_modules` is present (or when
     `AGENTGLOSS_GATE_FULL=1` is set): `npm run check`, `npm test`,
     `npm run build`.
- `harness/tdd-check.sh <task-id>` validates that a task exists in
  `state/tasks.json`, its referenced spec exists and contains `## Requirements`
  and `## Tests` sections, and prints its verification checklist before coding.
- `specs/` files remain the single source of truth for every new task added to
  `state/tasks.json`.

## Acceptance

- `source scripts/env.sh` exits 0 on standard Linux without Anaconda installed.
- `./harness/gate.sh` runs all 8 checks and exits 0 on a passing repo.
- `./harness/tdd-check.sh <id>` exits 0 for valid tasks and non-zero for missing
  tasks or specs without test sections.
- `bash -n harness/*.sh scripts/*.sh init.sh` and `sh -n install.sh tests/*.sh`
  pass cleanly.

## Tests

- Run `./harness/gate.sh` against the repository and confirm all layers execute
  and report PASS.
- Run `./harness/tdd-check.sh` against a registered task and against an invalid
  task ID (must fail).
- Verify `tests/workflows.sh` and `tests/package.sh` pass with the updated
  harness files excluded from the crates.io package.
