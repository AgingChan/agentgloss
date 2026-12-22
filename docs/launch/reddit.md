# Reddit Launch Drafts

---

## 1. r/ClaudeCode

**Title:** I built a zero-port Rust TUI + VS Code reviewer that hooks into Claude Code's ExitPlanMode (plus stdio MCP & Git diff review)

**Body:**

If you use Plan Mode heavily, you've probably felt the friction: Claude prints a huge plan in the terminal, and either you rubber-stamp it or manually type out "in section 3, second bullet, change X to Y".

I built **AgentGloss (`agloss`)** — an MIT-licensed single Rust binary + VS Code extension that lets you attach line/paragraph comments and suggested edits to plans, specs, and local Git diffs, then sends a numbered review straight back to Claude.

**What makes it different from browser-based tools:**
- **Zero open ports / zero network**: no local HTTP server, no Node runtime, no external link sharing.
- **Claude Code `ExitPlanMode` hook**: run `agloss install claude --hook` and when Claude finishes a plan, AgentGloss intercepts it (opens a tmux popup or waits for VS Code), keeps comments anchored across revisions for the same session, and returns a clean `allow` or `deny` with your numbered feedback.
- **Native stdio MCP**: `claude mcp add --scope user agentgloss -- agloss mcp` exposes `request_review`, `get_review_status`, `export_review`, `resolve_items`, `wait_for_signoff`, and `prepare_diff_review`.
- **Same review in Terminal or VS Code**: both share `<file>.review.json`. View rendered Markdown + inline Mermaid diagrams in Ghostty/Kitty/WezTerm/Warp or in the VS Code panel with Contents/Comments sidebars and a zoomable Mermaid viewer.
- **Also reviews code diffs**: `agloss diff` / `agloss diff --staged` lets you annotate code changes before committing and feed comments back to Claude.

Repo: https://github.com/AgingChan/agentgloss
VS Code Marketplace: https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss

Happy to hear what workflows or agent integrations you'd want next!

---

## 2. r/rust

**Title:** AgentGloss: A static-musl Ratatui TUI (no async runtime!) + stateless VS Code bridge for reviewing AI agent specs and Git diffs

**Body:**

Sharing a Rust project I've been building and polishing to v1.3+ readiness: **AgentGloss (`agloss`)** — a terminal Markdown & Git diff reviewer built with Rust 2024, `ratatui 0.30`, `crossterm`, `pulldown-cmark`, `edtui`, `ratatui-image`, `mermaid-rs-renderer`, and `resvg`.

A few Rust architecture choices I enjoyed making:
- **Zero Tokio / zero async runtime**: polled crossterm loop + `std::thread` + `std::sync::mpsc` media workers with generation tokens and a bounded 64-entry LRU encoding cache.
- **Custom source-mapped Markdown layout**: flat `Block` model preserving exact byte/line ranges, CJK-aligned tables, grapheme wrapping, and media rectangles.
- **3-tier comment re-anchoring**: exact match scored by 32-char prefix/suffix context -> whitespace-normalized -> heading-scoped Jaccard similarity (with CJK bigrams).
- **Stateless JSON bridge (`agloss bridge`) + stdio MCP server (`agloss mcp`)**: both reuse the exact Rust core (`Document`, `ReviewStore`, `fs2` locking, atomic `sync_all + rename`) without running a daemon or opening any TCP port.
- **257 automated tests** (221 Rust + 36 VS Code Vitest) enforced by a local Spec-Driven + TDD gate.

Repo: https://github.com/AgingChan/agentgloss — `cargo install agentgloss` or prebuilt binaries for Linux (x86_64/arm64 musl), macOS, and Windows. Would love code/architecture critique!

---

## 3. r/LocalLLaMA

**Title:** Air-gapped, zero-network plan & diff reviewer for local coding agents (stdio MCP + TUI + VS Code)

**Body:**

For anyone running local models with OpenCode, Aider, Codex, or Claude-compatible harnesses in offline/privacy-sensitive setups: I open-sourced **AgentGloss (`agloss`)** — a 100% offline, zero-port review tool (terminal TUI + VS Code extension) for Markdown specs, agent plans, and local Git diffs.

- No telemetry, no remote image fetching, no local HTTP ports, no cloud share links.
- Connects via standard stdio MCP (`agloss mcp`) or an Agent Skill (`agloss install skill`).
- Tracks unresolved comments across multiple agent revision rounds with hash-bound approvals (`agloss check` even works as a CI gate).

Repo: https://github.com/AgingChan/agentgloss
