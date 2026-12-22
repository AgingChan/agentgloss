# 016 — Open-Source Positioning, Community Health, and Launch Kit

## Purpose

Make AgentGloss immediately legible, trustworthy, and shareable as an open-source
project and personal engineering showcase across GitHub, crates.io, Visual Studio
Marketplace, Hacker News, Reddit, and developer communities.

## Requirements

- **Root `README.md`**:
  - Clear above-the-fold positioning: *Local-first, zero-network, single-binary
    review surface for AI coding agent plans, specs, and diffs — in your terminal
    and VS Code.*
  - Status badges (CI, crates.io, VS Code Marketplace, License, Zero-Network).
  - Clean Mermaid architecture/workflow diagram showing Agent ↔ Hook/MCP ↔
    Rust Core + Sidecar ↔ TUI & VS Code.
  - 30-second Quickstart covering `install.sh` / `install.ps1`, `agloss install
    claude --hook`, `agloss mcp`, `agloss diff`, and VS Code extension.
  - Objective comparison table vs. browser-first tools (Plannotator, crit.md)
    and native IDE plan modes.
  - Accurate, up-to-date counts, commands, cross-platform matrix, and zero
    contradictions (preserving all invariants checked by `tests/docs.sh`).
- **VS Code `vscode/README.md`**:
  - Polished Marketplace landing page covering Windows native + macOS + Linux,
    sidebars, Mermaid viewer, diff/spec interoperability, and zero-network
    security model.
- **Community Health & Trust Files**:
  - `CONTRIBUTING.md` documenting the spec-driven + TDD workflow (`specs/`,
    `harness/gate.sh`, `state/tasks.json`).
  - `SECURITY.md` documenting the zero-network / no-port / no-shell-spawn threat
    model and vulnerability reporting process.
  - `.github/ISSUE_TEMPLATE/bug_report.yml`,
    `.github/ISSUE_TEMPLATE/feature_request.yml`, and
    `.github/PULL_REQUEST_TEMPLATE.md`.
- **Launch Copy Kit (`docs/launch/`)**:
  - `docs/launch/show-hn.md` (engineering-focused Show HN draft).
  - `docs/launch/reddit.md` (tailored posts for `r/ClaudeCode`, `r/rust`,
    `r/LocalLLaMA`).
  - `docs/launch/social-and-cn-blog.md` (X/Twitter thread + Chinese technical
    deep-dive outline).
- **Package Exclusion Hygiene**:
  - Ensure new non-crate files (`CONTRIBUTING.md`, `SECURITY.md`, `install.ps1`)
    are appropriately handled in `Cargo.toml` `exclude` and `tests/package.sh`.

## Acceptance

- `tests/docs.sh` and `tests/package.sh` pass cleanly.
- All YAML issue templates parse cleanly with `python3 -c 'import yaml'`.
- Launch drafts reference accurate CLI flags, test counts, and features actually
  shipped in the repository.

## Tests

- Update `tests/docs.sh` to validate presence of `CONTRIBUTING.md`,
  `SECURITY.md`, `install.ps1`, issue/PR templates, and accurate README sections
  (including MCP, hooks, `diff`, `check`, and no contradictory "not published to
  the Marketplace" wording).
- Validate YAML syntax of `.github/ISSUE_TEMPLATE/*.yml` in `tests/workflows.sh`.
