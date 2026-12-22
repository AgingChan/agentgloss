# 014 — Zero-Friction Agent Integration (MCP Server, Plan-Mode Hooks, Agent Skills)

## Purpose

Eliminate manual prompt-copying and fragile recipe compliance when working with
coding agents. Provide:
1. A local, zero-port stdio MCP server (`agloss mcp`) usable by any MCP-capable
   coding agent (Claude Code, Codex, Cursor, OpenCode, Windsurf, Gemini CLI,
   Antigravity).
2. Native Plan-Mode hook adapters (`agloss hook claude-plan`) so Claude Code's
   `ExitPlanMode` automatically opens AgentGloss and receives structured
   allow/deny feedback.
3. First-class `agloss install` support for Claude hooks (`--hook`, `--global`)
   and the cross-agent `SKILL.md` Agent Skills layout.

## Requirements

### 1. Local stdio MCP server (`agloss mcp`)
- Command: `agloss mcp`
- Transport: JSON-RPC 2.0 over stdin/stdout (newline-delimited JSON objects,
  matching standard MCP stdio transport). Diagnostics go exclusively to stderr.
- Zero network calls, zero listening TCP/HTTP ports, zero async runtime.
- Supported JSON-RPC methods:
  - `initialize` → returns negotiated `protocolVersion` (echoes client version
    if supported, else `"2024-11-05"`), `capabilities: { tools: {} }`, and
    `serverInfo: { name: "agentgloss", version: env!("CARGO_PKG_VERSION") }`.
  - `notifications/initialized` → accepted silently with no response.
  - `ping` → returns `{}`.
  - `tools/list` → returns schema definitions for all AgentGloss tools.
  - `tools/call` → dispatches to the named tool and returns standard MCP
    `{ content: [{ type: "text", text: ... }], isError?: bool }`.
  - Unknown methods → JSON-RPC `-32601` Method not found.
  - Malformed JSON → JSON-RPC `-32700` Parse error.
- Exposed MCP tools:
  - `request_review`: `{ file: string, sidecar?: string }` — marks a review
    requested and returns handoff instructions + current status JSON.
  - `get_review_status`: `{ file: string, sidecar?: string }` — returns review
    round, status, counts (`open`, `stale`, `resolved`), `doc_changed`,
    `approval_valid`, `requested_at`, `approval`.
  - `export_review`: `{ file: string, format?: "prompt" | "json", include_resolved?: boolean, sidecar?: string }` — returns the exported numbered prompt or JSON.
  - `resolve_items`: `{ file: string, ids: string[], sidecar?: string }` — reconciles and marks items resolved.
  - `wait_for_signoff`: `{ file: string, timeout_secs?: number, interval_ms?: number, sidecar?: string }` — polls until signoff and returns the prompt/status.

### 2. Plan-Mode hook adapter (`agloss hook claude-plan`)
- Command:
  ```text
  agloss hook claude-plan [--surface auto|tmux|vscode|wait] [--plans-dir <DIR>] [--timeout <SECS>] [--interval <MS>]
  ```
- Input on stdin: Claude Code `PermissionRequest` JSON payload containing:
  - `session_id` (optional, defaults to `"default"`)
  - `cwd` (optional, defaults to current directory)
  - `tool_name` (expected `"ExitPlanMode"`, but accepts any payload carrying a
    plan)
  - `tool_input`: object containing `plan` (markdown string) and/or
    `plan_file_path` / `planPath` (path to existing plan file).
- Plan materialization:
  - If an existing readable plan file path is supplied in `tool_input`, use it.
  - Otherwise write `tool_input.plan` to `<plans-dir>/<sanitized-session-id>.md`
    (default `<cwd>/.agentgloss/plans/<sanitized-session-id>.md`), creating
    parent directories as needed. Using a deterministic per-session path ensures
    multi-round revisions preserve sidecar comments and trigger re-anchoring!
  - If neither a readable file nor non-empty `plan` text is present, exit 0 with
    no decision output (safe pass-through to native UI).
- Review execution:
  - Acquire sidecar lock briefly to reconcile (`start_round_if_changed`) and
    call `store.request()`, then release lock.
  - Surface selection:
    - `auto`: if `$TMUX` is set, use `tmux`; else `wait`.
    - `tmux`: run blocking `tmux display-popup` via existing tmux adapter.
    - `vscode`: best-effort spawn `code <plan-file>` (ignoring spawn error with
      stderr hint) then wait for signoff via `wait` polling.
    - `wait`: print the exact `agloss review <path>` command to stderr and wait
      for signoff via `wait` polling.
- Output on stdout (Claude Code `PermissionRequest` schema):
  - When approved (`is_approved()`):
    ```json
    {"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}
    ```
  - When signed off with open/stale feedback:
    ```json
    {"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"<numbered review prompt>"}}}
    ```
  - When aborted by user or timed out: print nothing to stdout and exit `0` so
    Claude Code safely falls back to its native prompt (never auto-approves on
    abort or timeout).

### 3. Upgraded `agloss install`
- `agloss install claude --hook [--global] [--dir <DIR>]`:
  - Idempotently merges a `PermissionRequest` matcher `"ExitPlanMode"` hook
    running `agloss hook claude-plan` (with `timeout: 345600`) into
    `<dir>/.claude/settings.json` (or `$HOME/.claude/settings.json` when
    `--global` is set).
  - Preserves all unrelated keys and other hooks in `settings.json`; re-running
    does not duplicate the AgentGloss hook entry.
- `agloss install skill [--dir <DIR>]`:
  - Writes a standard Agent Skill file at
    `<dir>/.agents/skills/agentgloss-review/SKILL.md` with YAML frontmatter
    (`name`, `description`) and instructions covering both CLI and MCP flows.
  - Idempotent on repeated runs.

## Acceptance

- `agloss mcp` passes end-to-end JSON-RPC stdio tests covering `initialize`,
  `tools/list`, `request_review`, `get_review_status`, `export_review`,
  `resolve_items`, `wait_for_signoff`, invalid JSON, and unknown tools/methods.
- `agloss hook claude-plan` passes end-to-end tests covering plan
  materialization, multi-round re-anchoring across repeated hook calls for the
  same `session_id`, allow JSON on approval, deny JSON with prompt on feedback,
  and safe silent fallback on timeout/empty payload.
- `agloss install claude --hook` and `agloss install skill` pass idempotency and
  non-destructive JSON merge tests.

## Tests

- Integration test suite `tests/mcp.rs` exercising `agloss mcp` subprocess over
  piped stdin/stdout.
- Integration test suite `tests/hook.rs` exercising `agloss hook claude-plan`
  with simulated approval, feedback, multi-round revision, timeout, and
  `install claude --hook` / `install skill`.
- Unit tests in `src/mcp.rs`, `src/hook.rs`, and `src/agent.rs`.
