# 015 — Living Spec CI Gate and Local Git Diff Code Review

## Purpose

Extend AgentGloss from single-shot plan review into two high-leverage workflows
that reuse the exact same sidecar, re-anchoring, TUI, and VS Code architecture:
1. **Living Spec CI Gate & PR Summary (`agloss check`, `agloss summary`)**: turn
   hash-bound approval into an enforceable CI check and PR-ready signoff report.
2. **Local Git Diff Code Review (`agloss diff`)**: let developers review
   agent-authored code changes with line-level comments and suggested edits in
   the same zero-network TUI / VS Code flow, returning numbered code-review
   prompts to the coding agent.

## Requirements

### 1. Living Spec CI Gate (`agloss check`)
- Command:
  ```text
  agloss check <FILES...> [--sidecar <PATH>] [--json]
  ```
  (`--sidecar` is only valid when checking a single file; rejected with exit 2
  when multiple files are passed.)
- For each file:
  - Load document and compute current SHA-256 hash.
  - Check sidecar presence and strict schema load (corrupt/unsupported → exit 2).
  - A file passes if and only if:
    - sidecar exists,
    - `store.is_approved()` is true against the current on-disk document hash
      (`approval.hash == document.hash`), and
    - `open == 0 && stale == 0`.
- Exit codes:
  - `0`: every checked file is approved for its current content hash.
  - `10`: one or more files are missing a sidecar, pending, have open/stale
    feedback, or have an invalidated approval due to edits since signoff.
  - `2`: I/O, missing document, invalid arguments, or corrupt/unsupported
    sidecar error.
- Output:
  - Human-readable one-line-per-file verdict + overall summary (default).
  - Structured JSON array + `ok: bool` when `--json` is passed.

### 2. PR Signoff Summary (`agloss summary`)
- Command:
  ```text
  agloss summary <FILE> [--sidecar <PATH>] [--format markdown|json]
  ```
- Renders a concise PR-ready Markdown block containing:
  - File path, review status badge text (`APPROVED` / `FEEDBACK` / `INVALIDATED`
    / `PENDING`), round number, short document hash (first 12 hex chars),
    approval timestamp (if valid), and open/stale/resolved counts.
  - Collapsible or bulleted summary of resolved items when present.
- Sanitizes terminal/markdown control characters cleanly.

### 3. Local Git Diff Code Review (`agloss diff`)
- Command:
  ```text
  agloss diff [TARGET] [--staged] [--out <PATH>] [--no-tui] [--tmux] [--detach]
              [--keys ...] [--no-mouse] [--protocol ...] [--theme ...]
  ```
- Runs local `git` (`git rev-parse --show-toplevel`, `git diff`) with zero
  network access.
  - Default (no target, no `--staged`): unstaged + staged working-tree changes
    against `HEAD` (falls back to `git diff` when repo has no commits yet).
  - `--staged`: staged changes (`git diff --cached`).
  - `[TARGET]`: arbitrary git diff spec (e.g. `main...HEAD`, `HEAD~1`,
    `<commit>`).
  - Returns exit `0` with a clear message when there are no diff changes.
- Generates a deterministic Markdown review file (default
  `<repo>/.agentgloss/diffs/<scope-slug>.md`, or `--out <PATH>`) containing:
  - `# Code Review: <scope>` heading with branch, base/target, and timestamp.
  - Summary table of changed files with additions/deletions counts.
  - For each changed file: `## <file-path>` section followed by a fenced
    ````diff` code block containing the unified diff hunks.
- Calls `store.start_round_if_changed(&document)` and `store.request()` so
  re-running `agloss diff` after the coding agent applies fixes automatically
  re-anchors unresolved code-review comments onto the updated diff!
- If `--no-tui` is passed, prints the generated diff file path and handoff
  commands (usable in VS Code, CI, or headless agents) and exits `0`.
- Otherwise launches the standard TUI (or `--tmux` / `--detach` adapter) on the
  generated Markdown file, exiting with standard review exit codes (`0`/`10`/`1`).
- Also exposed as an MCP tool `prepare_diff_review` in `agloss mcp`:
  `{ cwd?: string, target?: string, staged?: boolean, out?: string }`.

## Acceptance

- `agloss check` accurately passes approved specs, fails (`10`) modified or
  unapproved specs, handles multiple files, and outputs valid `--json`.
- `agloss summary` renders valid Markdown and JSON for pending, feedback,
  approved, and invalidated specs.
- `agloss diff` generates structured Markdown from a real temporary git repo
  (unstaged, `--staged`, commit range, empty diff), supports multi-round
  re-anchoring when code changes, and works via `agloss mcp`'s
  `prepare_diff_review` tool.

## Tests

- Integration test suite `tests/living_spec.rs` covering `check` (single/multi,
  approved/invalidated/missing/open/stale/corrupt/json) and `summary`.
- Integration test suite `tests/diff.rs` creating a real temporary git repository,
  testing unstaged, staged, commit-range, empty diff, multi-round comment
  re-anchoring after code edits, and MCP `prepare_diff_review`.
- Unit tests for diff parsing and Markdown generation in `src/diff.rs`.
