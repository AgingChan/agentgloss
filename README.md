<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/AgingChan/agentgloss/main/branding/agentgloss-logo-dark.svg">
    <img alt="AgentGloss" src="https://raw.githubusercontent.com/AgingChan/agentgloss/main/branding/agentgloss-logo-light.svg" width="440">
  </picture>
</p>

<p align="center">
  <strong>Local-first, zero-network review surface for AI coding agent plans, specs, and Git diffs — in your terminal and VS Code.</strong>
</p>

<p align="center">
  <a href="https://github.com/AgingChan/agentgloss/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AgingChan/agentgloss/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://crates.io/crates/agentgloss"><img alt="crates.io" src="https://img.shields.io/crates/v/agentgloss.svg"></a>
  <a href="https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss"><img alt="VS Code Marketplace" src="https://img.shields.io/visual-studio-marketplace/v/InnopiaPteLtd.agentgloss?label=VS%20Code"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
  <img alt="Zero Network" src="https://img.shields.io/badge/network-zero%20ports%20%2F%20offline-2ea44f">
</p>

---

Reviewing long Markdown specs, implementation plans, and code diffs from coding agents in terminal scrollback causes **review fatigue** — you skim a wall of text and rubber-stamp it.

**AgentGloss (`agloss`)** gives you a single static Rust binary with **two interchangeable review surfaces** (a fast terminal TUI + a native VS Code webview) sharing one `*.review.json` sidecar:

- **Zero network, zero open ports, zero Node runtime** — safe for air-gapped & enterprise repos.
- **Line/paragraph comments & suggested edits** with inline images and Mermaid diagrams.
- **Multi-round anchor re-anchoring** (exact → whitespace-normalized → English/CJK block Jaccard) + hash-bound approvals that auto-invalidate when the document changes.
- **Zero-friction agent integration**: native **stdio MCP server** (`agloss mcp`), **Claude Code `ExitPlanMode` hook** (`agloss hook claude-plan`), and cross-agent **Agent Skills** (`SKILL.md`).
- **Specs + Code Diffs + CI Gates**: review plans (`agloss review`), review local Git diffs (`agloss diff`), and enforce hash-bound spec signoff in CI (`agloss check` / `agloss summary`).

> Formerly mdreview. The crate and package remain `agentgloss`; the CLI command is `agloss`, with `agentgloss` kept as a compatibility alias.

## How It Works

```mermaid
flowchart LR
    Agent["Coding Agent\n(Claude Code / Codex / Cursor /\nGemini CLI / OpenCode)"]
    Hook["Hook / MCP / CLI\n(agloss hook · agloss mcp · agloss diff)"]
    Core["Single Static Rust Binary\n(Anchors · Multi-Round Re-Anchor · Locking)"]
    Sidecar[("*.review.json\nHash-Bound Sidecar")]
    TUI["Terminal TUI\n(ratatui · Vim/Mouse · Mermaid)"]
    VSCode["VS Code Webview\n(Sidebars · Zoomable Mermaid)"]
    CI["CI Spec Gate\n(agloss check · agloss summary)"]

    Agent <--> Hook
    Hook <--> Core
    Core <--> Sidecar
    Core <--> TUI
    Core <--> VSCode
    Sidecar --> CI
```

## 30-Second Quickstart

### 1. Install `agloss`

**macOS & Linux** (Linux `x86_64` / `arm64`, macOS Apple Silicon / Intel):

```sh
curl -fsSL https://raw.githubusercontent.com/AgingChan/agentgloss/main/install.sh | sh
```

**Windows (PowerShell)**:

```powershell
irm https://raw.githubusercontent.com/AgingChan/agentgloss/main/install.ps1 | iex
```

**Cargo (from crates.io)**:

```sh
cargo install agentgloss
```

**VS Code Extension**: install [**Agent Gloss**](https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss) (`InnopiaPteLtd.agentgloss`) from the Extensions view.

### 2. Connect Your Coding Agent

```sh
# Option A: Zero-port stdio MCP (works with Claude Code, Codex, Cursor, OpenCode, Gemini CLI)
claude mcp add --scope user agentgloss -- agloss mcp

# Option B: Auto-intercept Claude Code's ExitPlanMode
agloss install claude --hook          # project .claude/settings.json
agloss install claude --hook --global # user ~/.claude/settings.json

# Option C: Cross-agent Skill or recipe
agloss install skill   # .agents/skills/agentgloss-review/SKILL.md
agloss install claude  # .claude/commands/agentgloss-review.md
agloss install codex   # AGENTS.md marker block
agloss install gemini  # GEMINI.md marker block
agloss install generic # agentgloss-agent.md
```

### 3. Review Plans, Specs, and Local Git Diffs

```sh
# Review any Markdown spec or plan in the terminal (or open in VS Code)
agloss review docs/specs/checkout.md

# Review local working-tree, staged, or branch Git diffs
agloss diff
agloss diff --staged
agloss diff main...HEAD

# Enforce hash-bound spec approval in CI and emit a PR signoff card
agloss check docs/specs/checkout.md
agloss summary docs/specs/checkout.md
```

## Why AgentGloss?

| Capability | AgentGloss (`agloss`) | Browser-first tools (Plannotator / crit.md) | Native IDE Plan Mode |
| --- | :---: | :---: | :---: |
| **Zero network & zero open HTTP ports** | Yes (stdio + files) | No (local HTTP server) | Varies |
| **Single static binary (no Node/browser required)** | Yes (Rust) | No / Partial | Tied to IDE |
| **Both Terminal TUI + VS Code Webview sharing one state** | Yes | Browser-first | IDE-only |
| **Multi-round comment re-anchoring (incl. CJK)** | Yes (3-tier + stale reattach) | Partial / Diff-only | Limited |
| **Local Git diff code review (`agloss diff`)** | Yes | Yes | Diff-focused |
| **Claude `ExitPlanMode` Hook + stdio MCP** | Yes | Yes | Single-vendor |
| **Hash-bound CI spec approval gate (`agloss check`)** | Yes | No | No |

## Status

Verified by the local SDLC harness (`./harness/gate.sh`, Spec-Driven + TDD):

- **221 Rust tests** (140 library, 17 CLI, 35 TUI, 11 bridge, 4 MCP, 5 hook, 4 Living Spec, 4 Git diff, 1 performance) + **36 VS Code extension tests** (**257 automated tests total**) plus 5 contract shell suites (`harness`, `package`, `install`, `docs`, `workflows`)
- `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test --all-features` pass
- Static `x86_64-unknown-linux-musl` binary; CI verifies Linux, macOS, and Windows MSVC

## Features

- Rendered Markdown with a raw-source toggle (`F3`) and CJK-aligned tables
- Line, paragraph, and block selection with comments and suggested edits
- Multi-round reviews: unresolved items carry forward, re-anchor by quote, context, and Latin/CJK token Jaccard similarity, and become `stale` when unfindable (never silently dropped)
- Sidecar JSON persistence (`<file>.review.json`) with atomic writes, exclusive locking, and corrupt-state recovery
- Numbered prompt export, JSON export, CI approval check (`agloss check`), and PR signoff summary (`agloss summary`)
- Local Git diff code review (`agloss diff`) with multi-round comment re-anchoring across code edits
- Built-in local stdio MCP server (`agloss mcp`) and Claude Code `ExitPlanMode` hook (`agloss hook claude-plan`)
- Outline, search, help, and review panels with Vim modal keys, standard keys, and mouse support
- Local images, SVG rasterization, and Mermaid diagrams (compiled Rust renderer, optional `mmdc` fallback, bounded 64-entry LRU cache)
- Standalone, file-handshake, and tmux popup/detach launch paths
- Hidden stateless JSON bridge (`agloss bridge state|apply`) and VS Code extension with Contents/Comments sidebars and a full-screen zoomable Mermaid v11 viewer

## Commands

| Command | Purpose |
| --- | --- |
| `review <file>` | Open the terminal TUI (`--tmux`, `--detach`) |
| `diff [target]` | Review local Git diffs (`--staged`, `--out`, `--no-tui`, `--tmux`) |
| `request <file>` | Mark a review requested and print handoff commands |
| `wait <file>` | Block until signoff, then print the review |
| `export <file>` | Print the numbered prompt or JSON (`--format prompt\|json`, `--all`) |
| `status <file>` | Show round, counts, request, and hash-bound approval |
| `resolve <file> <ids...>` | Mark addressed items resolved |
| `check <files...>` | CI gate: verify all specs have valid approvals for their current hashes (`--json`) |
| `summary <file>` | Emit a PR-ready Markdown or JSON review signoff summary |
| `mcp` | Run the local zero-port stdio MCP server (JSON-RPC 2.0) |
| `hook claude-plan` | Intercept Claude Code's `ExitPlanMode` `PermissionRequest` hook |
| `install <agent>` | Write Claude/Codex/Gemini/generic recipes, `skill`, or `claude --hook [--global]` |
| `__tui <file>` | Hidden tmux entry point |
| `bridge state\|apply <file>` | Hidden JSON bridge for editor integrations (spec 010) |

Common flags: `--keys vim|standard`, `--no-mouse`, `--protocol auto|kitty|iterm2|sixel|halfblocks`, `--theme auto|dark|light`, `--sidecar <path>`, `--tmux`, `--detach`, `--format prompt|json`, `--all`.

Exit codes: `0` approved/no open items, `10` open feedback / failed `check`, `1` aborted, `2` error, `3` wait timeout.

## Install Details

Prebuilt binaries are published on the [Releases](https://github.com/AgingChan/agentgloss/releases) page for:

- **Linux**: `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`
- **macOS**: `aarch64-apple-darwin` (Apple Silicon), `x86_64-apple-darwin` (Intel)
- **Windows**: `x86_64-pc-windows-msvc` (`.zip` with `agloss.exe`)

Pin a version or custom install directory:

```sh
curl -fsSL https://raw.githubusercontent.com/AgingChan/agentgloss/main/install.sh \
  | sh -s -- --version v1.3.0 --dir "$HOME/bin"
```

```powershell
# Windows custom directory / pinned version
.\install.ps1 -Version v1.3.0 -Dir "$env:USERPROFILE\bin"
```

For unreleased code:

```sh
cargo install --git https://github.com/AgingChan/agentgloss
```

macOS binaries are ad-hoc signed. If Gatekeeper quarantines the downloaded binary, run `xattr -d com.apple.quarantine ~/.local/bin/agloss`. On Windows, both native `agloss.exe` and VS Code Remote - WSL (with the Linux binary) are supported.

> Renaming from mdreview: the config directory is now `~/.config/agentgloss` (`~/Library/Application Support/agentgloss` on macOS); an existing `~/.config/mdreview` is not read. Old `<!-- mdreview:* -->` marker blocks are not recognized; delete the old block, then re-run `agloss install <agent>` to install the new recipes.

## VS Code Extension

`vscode/` contains the VS Code extension published to the Visual Studio Marketplace as [`InnopiaPteLtd.agentgloss`](https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss). It uses the hidden `agloss bridge` and writes the exact same sidecar, so the terminal TUI and VS Code are interchangeable.

- **Agent Gloss: Open Review** — rendered review panel beside the Markdown file (editor title bar icon, Explorer context menu, editor-tab context menu, Command Palette).
- **Agent Gloss: Comment on Selection** / **Suggest Edit for Selection** — line-exact selections from the Markdown source editor.
- **Contents & Comments Sidebars** — three-column layout on wide panels, collapsible and responsive on narrow panels, with active-section tracking and jump-to-source buttons.
- **Zoomable Mermaid v11 Viewer** — click any diagram or its expand button for vector zoom, pan, fit (`0`), `1:1`, and `Esc` close.
- **Security**: requires a trusted workspace, spawns `agloss` without a shell, enforces strict CSP (`connect-src 'none'`), and renders remote images as links. Set `agentgloss.path` (machine scope) when `agloss` is not on `PATH`.

Marketplace publishing uses `.github/workflows/publish-vscode.yml` with Visual Studio Marketplace Trusted Publishing over GitHub OIDC (`vsce publish --oidc`) and no PAT.

## Keys (Terminal TUI)

Vim mode is the default. `F2` switches between Vim and standard input.

| Action | Vim | Standard |
| --- | --- | --- |
| Move | `j`/`k` | Up/Down |
| Half page | `Ctrl-d`/`Ctrl-u` | PgUp/PgDn |
| Top/bottom | `gg`/`G` | Home/End |
| Headings | `]]`/`[[` | `]`/`[` |
| Blocks | `}`/`{` | `Ctrl-Down`/`Ctrl-Up` |
| Select | `v`, `V`, `P` | Shift+arrows, Shift+Home/End, `Ctrl-p` |
| Comment / suggestion | `c` / `s` | `c` / `s` |
| Search | `/`, `n`/`N` | `Ctrl-f`, `n`/`N` |
| Resolve / reopen / edit | `x` / `X` / `e` | `x` / `X` / `e` |
| Reattach stale item | `r` | `r` |
| Delete item | `d` | Delete |
| Save review state | `Ctrl-s` | `Ctrl-s` |
| Sign off | `F10` / `Ctrl+Enter` | `F10` / `Ctrl+Enter` |
| Toggle view | `F3` | `F3` |
| Focus panes | `Tab` | `Tab` |
| Help (scroll with `j`/`k`, PgUp/PgDn) | `?` | `F1` |
| Quit | `q` | `q` |

Mouse: click to place the cursor, drag to select, wheel to scroll, click outline/review items, and use the footer action buttons.

## Media & Terminals

| Terminal | Result |
| --- | --- |
| Kitty, Ghostty | Kitty graphics |
| WezTerm | iTerm2 graphics (Kitty-capable too) |
| Warp | iTerm2 inline images; no Sixel |
| Windows Terminal | Sixel when the terminal build supports it |
| foot, mlterm, xterm | Sixel |
| tmux 3.2a | half-blocks or Kitty placeholders with passthrough; no Sixel |
| Terax 0.9 | half-blocks |
| Alacritty | half-blocks |

Protocol detection is environment-based and can be overridden with `--protocol`. For high-DPI terminal images, set `AGENTGLOSS_CELL_SIZE=WxH` (for example `20x40`) or `AGENTGLOSS_RENDER_SCALE=2`.

## Configuration

Optional config file: `~/.config/agentgloss/config.toml` on Linux, `~/Library/Application Support/agentgloss/config.toml` on macOS, or `%APPDATA%\agentgloss\config.toml` on Windows:

```toml
keys = "vim"            # vim | standard
mouse = true
protocol = "auto"       # auto | kitty | iterm2 | sixel | halfblocks
theme = "auto"          # auto | dark | light
mermaid_engine = "auto" # auto | rust | mmdc | source
cache_dir = "~/.cache/agentgloss"
```

CLI flags override the config file.

## Build, SDLC Harness & Releases

AgentGloss is developed with a Spec-Driven + Test-Driven local SDLC harness (`specs/`, `state/`, `harness/`):

```sh
./init.sh                       # toolchain + state + baseline check
./harness/tdd-check.sh <ID>     # verify spec & test readiness for a task
./harness/gate.sh               # full gate: tasks, specs, fmt, clippy, Rust+VSCode+shell tests
./harness/report.sh             # task and code-health report
./harness/add-task.sh ...       # register a spec-backed task
```

On macOS without a musl cross toolchain, pass `--target aarch64-apple-darwin` (or `x86_64-apple-darwin`) to override the musl default in `.cargo/config.toml`.

Maintainers publish from `main`:

1. Update `CHANGELOG.md`, `Cargo.toml`, and `vscode/package.json` versions, then merge to `main`.
2. Tag a commit that is on `main` — the workflow refuses a tag whose commit is not an ancestor of `main` — then `git tag v<version> && git push origin v<version>`.
3. `.github/workflows/release.yml` builds all 5 platform archives + VSIX, writes `SHA256SUMS`, publishes the GitHub Release, and publishes `agentgloss` to crates.io using `CARGO_REGISTRY_TOKEN`.
4. `.github/workflows/publish-vscode.yml` publishes the extension to Visual Studio Marketplace via GitHub OIDC.

## Known Limitations

- The former name `mdreview` collides with an existing Python/Textual project.
- Media cache is in-memory with a bounded LRU capacity (64 entries); disk caching is deferred.
- `mermaid-rs-renderer` is pre-1.0; use `mmdc` for official fidelity.
- Remote image fetching, comment threads, and full Vim emulation are out of scope; remote URLs render as link-styled text.
- VS Code rendered selections are block/paragraph level; use the source-editor commands for exact lines. Custom sidecar paths are not configurable in the webview.
- `loop.sh`, `plan.sh`, and `qa.sh` require a `claude` CLI on PATH. `init.sh`, `gate.sh`, `tdd-check.sh`, and `report.sh` do not.

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

MIT. See [LICENSE](LICENSE). Product mark, lockups, and palette are documented in [`branding/`](branding/README.md).
