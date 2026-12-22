# Contributing to AgentGloss

Thanks for your interest in contributing to AgentGloss! This repository follows a
**Spec-Driven + Test-Driven (SDD + TDD)** development workflow backed by a local
SDLC harness.

## Core Principles

- **Local-first & zero-network by default**: Do not add telemetry, remote image
  fetches, background HTTP servers, or cloud dependencies.
- **Single source of truth in Rust**: Parsing, anchors, re-anchoring, rounds,
  locking, and signoff policy live in `src/`. Editor front ends (such as
  `vscode/`) talk to the binary through the stateless `agloss bridge` contract.
- **No placeholders**: Never commit `TODO`, `FIXME`, `todo!()`, or
  `unimplemented!()`.

## Development Workflow

1. **Read or write the spec first** in `specs/` (`specs/NNN-feature.md`) with
   clear `## Requirements`, `## Acceptance`, and `## Tests` sections.
2. **Register a task** (for non-trivial features) with `./harness/add-task.sh`
   and verify readiness with `./harness/tdd-check.sh <TASK-ID>`.
3. **Write failing tests first (Red)**:
   - Unit tests live beside the module (`src/**`).
   - Integration tests live in `tests/` (`cli.rs`, `tui.rs`, `bridge.rs`,
     `mcp.rs`, `hook.rs`, `living_spec.rs`, `diff.rs`).
   - VS Code extension tests live in `vscode/test/`.
4. **Implement and iterate until Green**.
5. **Run the full SDLC gate before opening a PR**:

```sh
./init.sh
./harness/gate.sh
```

The gate enforces:
- `state/tasks.json` integrity and spec traceability
- Shell syntax (`bash -n` / `sh -n`) across all scripts
- Zero placeholder markers across `src/` and `vscode/src/`
- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features`
- Contract suites (`tests/harness.sh`, `tests/package.sh`, `tests/install.sh`,
  `tests/docs.sh`, `tests/workflows.sh`)
- VS Code extension checks (`cd vscode && npm ci && npm run check && npm test`)

## Building Locally

```sh
# Linux (static musl default via .cargo/config.toml)
cargo build --release

# macOS Apple Silicon (override musl default)
cargo build --target aarch64-apple-darwin
cargo test --all-features --target aarch64-apple-darwin

# Windows MSVC
cargo build --target x86_64-pc-windows-msvc
cargo test --all-features --target x86_64-pc-windows-msvc
```

## Pull Requests

- Keep PRs focused on one feature or fix.
- Update the relevant spec in `specs/` and user docs in `README.md` /
  `vscode/README.md` when behavior changes.
- Confirm `./harness/gate.sh` exits `0`.
