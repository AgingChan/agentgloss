# Show HN Draft — AgentGloss

## Title Options

1. `Show HN: AgentGloss – Local-first, zero-port TUI and VS Code reviewer for AI agent plans, specs, and diffs`
2. `Show HN: AgentGloss – Review Claude Code / Codex plans and diffs in your terminal or VS Code with zero HTTP ports`

## Body

Hi HN,

I built **AgentGloss (`agloss`)**, an open-source Rust tool (plus matching VS Code extension) for reviewing long Markdown specs, coding-agent implementation plans, and local Git diffs — without spinning up a local HTTP server or leaving your terminal/editor.

Repo: https://github.com/AgingChan/agentgloss
VS Code Marketplace: https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss

### Why I built it

When coding agents (Claude Code, Codex CLI, Gemini CLI, OpenCode, Cursor) write a 200-line plan or spec in terminal scrollback, it's way too easy to skim and hit approve ("cognitive surrender"). Existing review tools mostly start a local web server and jump out to a browser, which felt heavy — and in locked-down devcontainers or corporate environments, opening localhost ports or relying on npm/share links is often a non-starter.

I wanted something with a different set of engineering trade-offs:

1. **Zero network, zero open ports, zero async runtime.** It's a single static Rust binary (`x86_64`/`aarch64` musl, macOS, Windows). `agloss mcp` speaks JSON-RPC 2.0 over stdio; the VS Code extension talks to `agloss bridge` as a short-lived child process; `agloss hook claude-plan` hooks directly into Claude Code's `ExitPlanMode` `PermissionRequest` event.
2. **TUI + VS Code sharing one sidecar.** Every comment and suggested edit lives in `<file>.review.json` with atomic `sync_all + rename` writes and `fs2` locking. You can annotate in a tmux popup, reopen the same file in VS Code with a zoomable Mermaid v11 viewer, and hand numbered feedback straight back to the agent.
3. **Multi-round re-anchoring across agent rewrites.** When an agent revises a plan or diff, unresolved comments survive across rounds via a 3-tier re-anchoring pipeline: exact quote (scored by 32-char prefix/suffix context and distance) -> whitespace-normalized -> heading-scoped Jaccard similarity (with CJK bigram support). Unfindable comments become `stale` instead of silently disappearing, and approvals are cryptographically bound to the document's SHA-256 hash.
4. **Plans, diffs, and Living Spec CI gates in one model.** `agloss diff` turns working-tree/staged/branch Git diffs into reviewable Markdown with multi-round comment re-anchoring; `agloss check` lets CI verify that spec files were actually approved for their current content hash.

### Technical bits I had fun with

- Hand-rolled Markdown-to-`VisualLine` layout with byte/line source maps (`pulldown-cmark` + `ratatui`), rather than an experimental wrapper crate.
- In-process Mermaid rendering (`mermaid-rs-renderer` + `usvg`/`resvg`) on worker threads with a bounded LRU cache and generation counters so resize never blocks input, plus `mmdc` fallback.
- Environment-based terminal graphics protocol detection (Kitty/Ghostty, iTerm2/WezTerm/Warp, Sixel, half-blocks) after PTY tests showed stdio capability probes stealing keyboard input.
- Built end-to-end with a Spec-Driven + TDD local SDLC harness (`specs/`, `harness/gate.sh`, 257 automated Rust + Vitest tests).

I'd love feedback from folks using Claude Code / Codex / Cursor in spec-driven or terminal-heavy workflows — especially on what friction still gets in the way of actually reading agent plans!
