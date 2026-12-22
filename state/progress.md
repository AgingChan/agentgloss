# agentgloss Progress

## 2026-11-21 — Session 0: design and scaffold

- Approved the design: Rust/ratatui, standalone TUI + file handshake, tmux adapter, sidecar JSON, multi-round re-anchoring, comments + suggested edits, local images, Mermaid, Vim/standard/mouse input.
- Installed Rust 1.100 via rustup; added rustfmt, clippy, and the `x86_64-unknown-linux-musl` target.
- Created a conda `rustbuild` environment with GCC for host build scripts, because the WSL image had no `cc`.
- Configured `.cargo/config.toml` for static musl + `rust-lld`; added `scripts/env.sh`.
- Added and resolved dependencies: ratatui 0.30, crossterm, pulldown-cmark, edtui (no defaults), ratatui-image 11.1 (no defaults), image, resvg/usvg/tiny-skia, fontdb, mermaid-rs-renderer.
- Created the sotto-style harness: `init.sh`, `harness/PROMPT.md`, `gate.sh`, `loop.sh`, `plan.sh`, `qa.sh`, `report.sh`, `add-task.sh`, task schema, state files.
- Current task: MDREVIEW-1 (harness + skeleton). Next: build the core CLI/document/review modules, then the TUI.

## 2026-11-21 — Session 1: MVP implementation and validation

- Implemented the Rust library and binary: document parser/layout, review anchors and re-anchoring, sidecar store, prompt/JSON export, CLI, agent recipes, tmux adapter, TUI, asynchronous media, and the local harness.
- Added 63 automated tests: 46 library, 8 CLI integration, 9 TUI integration.
- Fixed a real PTY issue: `Picker::from_query_stdio` left a reader thread that stole keyboard input. Replaced it with environment-based graphics protocol detection.
- Validated the TUI in a real tmux pane: document, Mermaid, and image content render; `q` exits; terminal restores; exit code 1 as an aborted review.
- Validated tmux popup/detach command construction with a fake tmux executable.
- Tasks MDREVIEW-1 through MDREVIEW-12 are done. MDREVIEW-13 (final gate, release, docs) is in progress.
- Next: run `./harness/gate.sh`, build the release binary, and run the final QA/report pass.

## 2026-11-21 — Session 2: QA hardening

- Fixed the request-first round lifecycle: `request` now advances a signed-off revision before clearing the signoff, so multi-round reviews increment correctly.
- Reserved the comment gutter in layout width so full-width text is no longer clipped.
- Trimmed trailing newlines from anchors and added draft autosave/resume in the sidecar.
- Fixed stale-item reopen, page motions, malformed install markers, media status clobbering, search highlighting, Enter-to-open, normalized anchor scoring, narrow overlay size, and stale-only export headers.
- Added coverage for two-round flows, Mermaid sequence/class diagrams, failed-render caching, Gemini/generic installs, export goldens, gutters, Enter-to-open, review/footer clicks, 100x30 layout, drafts, and file reload.
- 98 tests pass; fmt and clippy are clean.

## 2026-11-21 — Session 3: final QA majors

- Export is now read-only: it renders a re-anchored view without changing round, approval, or the sidecar.
- Reloading a changed document refreshes the outline and clamps outline/review cursors.
- tmux uses sentinel `__tui` exit codes 20/21/22, so a missing `display-popup` (exit 1) is a clear error instead of a fake abort.
- Oversized media errors now include dimensions; Mermaid `source` mode and failures have distinct badges; fake-`mmdc` coverage was added.
- Decision: stale items block approval; spec 004/design wording updated.
- 101 tests pass; fmt and clippy are clean. Final QA pass is running.

## 2026-11-21 — Session 4: final pre-QA fixes

- Fixed line-selected suggestion originals to use the trimmed anchor quote, preventing false staleness after unrelated edits.
- Fixed the QA harness heredoc so backticks in the prompt are literal, not shell substitutions; validated with a fake `claude` capture.
- Save failures no longer get overwritten by success status messages.
- 102 tests pass; fmt and clippy clean; final QA is running.

## 2026-11-21 — Session 5: final QA fixes and release

- QA found one task-level failure: remote image URLs were not rendered as link-styled text. They now render as links, schedule no media worker, and keep the full image source range for comments.
- Mermaid `source` engine mode now shows source directly without spawning a failing render worker or a "diagram unavailable" badge.
- Approved exports with `--all` now print the approval line and a `Resolved items (archived):` section, with no action instructions or resolve commands.
- Agent install repairs partial marker blocks, errors on malformed/end-before-start markers, and refuses to overwrite unreadable or non-UTF-8 files.
- Added anchor-matrix tests (inserted/deleted text, heading moves, Unicode normalization, Jaccard fallback), parser edge tests (empty, CRLF, no trailing newline, tasks, rules, footnotes, nested lists), export edge tests (blank quote lines, fenced bodies, ordering, empty/stale-only), media tests (WebP, pixel limits, file cap, explicit protocol, Auto `mmdc` fallback), an approved tmux popup test, and media-row/no-label checks.
- Added TIOCGWINSZ font-size derivation with sane fallback; this closes the image scaling risk without an input-stealing stdio query.
- Added media hardening: oversized files are detected from metadata before the UI-thread hash read, raster decoding uses width/height/allocation limits, and worker panics become cached errors instead of endless pending keys.
- TUI polish: mouse clicks move focus to the clicked pane, Esc closes a narrow panel before clearing selection, and `]]`/`[[` no longer skip the first heading when the cursor starts before it.
- 131 tests pass (84 library, 15 CLI, 31 TUI, 1 performance); fmt and clippy are clean.
- Fixed MODAL-1: mouse input is ignored while an editor, confirmation, help, or search overlay is open, so footer/document clicks cannot replace or discard an editor draft.
- Addressed QA majors: `qa.sh` now validates the model invocation before atomically persisting the report; `__tui` writes its sentinel to `MDREVIEW_RESULT_FILE` so tmux handoff no longer depends solely on popup status propagation; terminal/event-loop failures autosave and exit aborted (1); MDREVIEW-13 is marked done after the release gate.
- Addressed the second QA pass majors: portable `F10`/`Ctrl+S` save and signoff bindings (verified in a real PTY), custom-sidecar `--sidecar` in exported resolve commands, and preservation of content before an orphan END marker.
- Final QA pass (21:57) returned **4 PASS, 9 PARTIAL, 0 FAIL, no critical or major findings**. The remaining PARTIALs are documented minor test-matrix and polish items, not feature blockers.
- Release evidence: gate PASS with 0 errors/0 warnings, 100% task progress, 131 tests in debug and release profiles, static-pie binary, real PTY save/signoff and tmux popup probes.

## 2026-11-22 — Session 6: shell environment fix

- Fixed `scripts/env.sh` leaking `set -euo pipefail` into the caller's interactive shell. Terax's prompt hook reads `$TERAX_BLOCKS` without a default, so `nounset` made every prompt print `TERAX_BLOCKS: parameter not set`.
- The script now validates conda and the `rustbuild` environment explicitly, returns on error, and leaves the caller's shell options unchanged.
- Verified in zsh: sourcing leaves the shell without `nounset`, `TERAX_BLOCKS=unset` is harmless, and `cargo`/`rustc` resolve correctly. Build and full gate still pass (131 tests).

## 2026-11-28 — Session 7: QA cleanup, editor bridge, and VS Code extension

- Established the macOS arm64 baseline: Rust 1.100, host target `aarch64-apple-darwin`, 153 tests green. Local commands use `--target`; `scripts/env.sh` remains Linux/conda-only.
- Added the hidden editor bridge (`bridge state` / `bridge apply`) with a versioned JSON contract: lock-free pure state reads, per-operation mutations with `expect_hash`, line-range selections, reconciliation, item CRUD, and shared signoff policy. 11 bridge integration tests.
- Added the VS Code extension under `vscode/`: rendered Markdown + bundled Mermaid v11 webview, block/paragraph selection for comments/suggestions, inline threads, stale reattach, signoff, bridge state sync, source-editor exact-selection commands, trust/CSP protections, and a 1 MB VSIX. 17 Vitest/jsdom tests.
- Completed the P1 cleanup: resolve validates the document; version probing avoids backing up unsupported sidecars; empty table cells carry ranges; multi-paragraph lists/footnotes, list spacing, nesting indentation, and hanging wraps; control-character sanitization; media gutter offset; stale draft discard; standard `[`/`]` headings; scrollable help; reload resets; duplicate/orphan agent markers; SIGHUP/SIGTERM and panic-hook terminal restore.
- Completed the P3 cleanup: removed `image_src`; deduped helpers; unified timestamps; moved media hashing to workers; cache keys include cell pixel size; generation counters discard stale results; Auto `mmdc` fallback covers render/raster/encode; empty-document message reachable; mouse cleanup on init failure.
- Added extension wiring: Cargo/package exclusions, gitignore entries, a Node CI job with VSIX artifact, and updated package/docs/workflow checks.
- Final counts: 128 library + 16 CLI + 35 TUI + 11 bridge + 1 performance = 191 Rust tests, plus 17 extension tests (208 total). fmt and clippy are clean.
- Verified the PTY close path: a `script` PTY ran the TUI, SIGHUP produced exit 1, and the sidecar was saved. Verified the extension activates in an isolated VS Code 1.145 profile with no extension-host errors.
- Remaining manual check before a release: drive the webview in a real VS Code window and exercise the rendered selection → signoff flow (including Mermaid fidelity).

## 2026-11-28 — Session 8: v0.2.0 release and editor entry points

- Released v0.2.0: merge/tag on `main`, release workflow success, GitHub assets (`agentgloss-0.2.0.vsix`, both tarballs, `SHA256SUMS`), and crates.io publication.
- Added the VS Code **Open Review** editor-title button (preview icon), the Explorer file context menu entry, and the editor-tab context menu entry. The command now accepts Explorer URIs as well as the active editor.
- Added `test/manifest.test.ts`; extension tests are now 19 (210 automated tests total). `npm run check`, `npm test`, and VSIX packaging pass.
- The entry points ship as v0.2.1; the real-window webview selection → signoff check remains manual.

## 2026-11-28 — Session 9: v0.2.1 release

- Merged and tagged v0.2.1 (`cd866dc`); release workflow run 46051858621 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46051858621.
- GitHub release assets verified: `agentgloss-0.2.1.vsix`, both platform tarballs, and `SHA256SUMS`: https://github.com/AgingChan/agentgloss/releases/tag/v0.2.1.
- The crates.io publish job succeeded for 0.2.1. The VSIX manifest contains version 0.2.1, the `$(open-preview)` icon, and the `editor/title`, `explorer/context`, `editor/title/context`, and `editor/context` menus.
- Remaining manual check: drive the webview in a real VS Code window and exercise the rendered selection → signoff flow (including Mermaid fidelity).

## 2026-11-28 — Session 10: brand mark and extension icon

- Created the AgentGloss mark (a folded page whose corner becomes a speech-bubble tail, with an amber gloss line), light/dark wordmark lockups, and a palette/brand guide under `branding/`.
- Added the 128 px extension icon and 16 px light/dark editor-title annotation icons; replaced the Markdown preview codicon. The manifest test now verifies the icon paths and menu contributions.
- Ships as v0.3.0.

## 2026-11-28 — Session 11: v0.3.0 brand release

- Merged and tagged v0.3.0 (`1aa489a`); release workflow run 46091008117 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46091008117.
- GitHub release assets verified: `agentgloss-0.3.0.vsix`, both platform tarballs, and `SHA256SUMS`: https://github.com/AgingChan/agentgloss/releases/tag/v0.3.0.
- crates.io publish succeeded for 0.3.0. The VSIX manifest carries version 0.3.0, `media/icon.png`, the dark gallery banner, and the branded light/dark editor-title icons.
- The README logo now resolves from `branding/` on `main`; branding assets remain excluded from the crate package.

## 2026-11-28 — Session 12: publisher ID change

- Changed the VS Code publisher ID from `agingchan` to `InnopiaPteLtd`; the extension ID is now `InnopiaPteLtd.agentgloss`.
- Added a manifest assertion and refreshed the extension/spec/changelog docs. Ships as v1.0.0, the first stable release.

## 2026-11-28 — Session 13: v1.0.0 stable release

- Merged and tagged v1.0.0 (`1840c5b`); release workflow run 46092260108 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46092260108.
- GitHub release assets verified: `agentgloss-1.0.0.vsix`, both platform tarballs, and `SHA256SUMS`: https://github.com/AgingChan/agentgloss/releases/tag/v1.0.0.
- Downloaded the published VSIX and verified its identity: `Id="agentgloss" Version="1.0.0" Publisher="InnopiaPteLtd"`.
- crates.io publish succeeded for 1.0.0. The VS Code extension ID is now `InnopiaPteLtd.agentgloss`; the old `agingchan.agentgloss` install is a separate, deprecated identity.

## 2026-11-28 — Session 14: Marketplace trusted publishing

- Added `.github/workflows/publish-vscode.yml`: tag/manual publishing with GitHub OIDC (`permissions.id-token: write`) and `vsce publish --oidc --skip-duplicate --no-dependencies`, with no PAT.
- Upgraded `@vscode/vsce` to 4.1.1 for OIDC support and documented the Marketplace policy fields (publisher `InnopiaPteLtd`, repository `AgingChan/agentgloss`, workflow `publish-vscode.yml`).
- The v1.0.0 tag predates the workflow; the first Marketplace publish should be a manual dispatch from `main` after the policy is active.

## 2026-11-28 — Session 15: Marketplace icon fix

- Marketplace 1.0.0 is live, so the icon update needs a patch release.
- Replaced the Quick Look/sips icon with a full-bleed square SVG rendered by resvg directly at 128 × 128. All four corners are opaque ink, and the mark keeps its intended margins.
- Added `examples/render_brand_icon.rs` as the reproducible renderer; it fails if any corner is padded or transparent.
- The extension manifest test now pins the icon to a 128 × 128 PNG; branding docs and both changelogs are updated. Root docs checks cover the new square source.
- Ships as v1.0.1; the Marketplace listing and GitHub release are refreshed from the same tagged source.

## 2026-11-28 — Session 16: v1.0.1 release

- Merged and tagged v1.0.1 (`a042b8a`); release workflow run 46100967777 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46100967777.
- Marketplace trusted-publishing workflow run 46100967688 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46100967688.
- GitHub release assets verified: `agentgloss-1.0.1.vsix`, both platform tarballs, and `SHA256SUMS`: https://github.com/AgingChan/agentgloss/releases/tag/v1.0.1.
- Downloaded the published VSIX and verified `Id="agentgloss" Version="1.0.1" Publisher="InnopiaPteLtd"`. Its 128 × 128 icon hash matches the local full-bleed asset and the Marketplace-served icon exactly.
- Marketplace now lists `InnopiaPteLtd.agentgloss` 1.0.1: https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss.
- crates.io reports 1.0.1 as the newest version; the installer downloaded and ran `agentgloss 1.0.1` on macOS arm64.

## 2026-11-28 — Session 17: Agent Gloss display name

- Renamed the VS Code extension display name from "agentgloss Review" to "Agent Gloss".
- Aligned the command palette category and settings section with the new name; command IDs and the extension ID (`InnopiaPteLtd.agentgloss`) are unchanged.
- The manifest test now asserts the display name, category, and settings title. Ships as v1.0.2.

## 2026-11-28 — Session 18: v1.0.2 release

- Merged and tagged v1.0.2 (`98b02a9`); release workflow run 46110034797 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46110034797.
- Marketplace trusted-publishing workflow run 46110034736 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46110034736.
- GitHub release assets verified: `agentgloss-1.0.2.vsix`, both platform tarballs, and `SHA256SUMS`: https://github.com/AgingChan/agentgloss/releases/tag/v1.0.2.
- The published VSIX reports `Id="agentgloss" Version="1.0.2" Publisher="InnopiaPteLtd"` and `DisplayName=Agent Gloss`; its icon hash still matches the Marketplace-served 128 × 128 PNG.
- Marketplace now lists the extension as **Agent Gloss** 1.0.2: https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss.
- crates.io reports 1.0.2; the installer downloaded and ran `agentgloss 1.0.2` on macOS arm64.

## 2026-11-28 — Session 19: agloss CLI command

- Added `agloss` as the primary CLI binary; `agentgloss` remains installed as a compatibility alias and still runs the same code.
- Updated agent recipes, handoff hints, export resolve commands, tmux titles, and error prefixes to use `agloss`. Config paths, sidecars, marker comments, and the crate/package name are unchanged.
- The installer now installs `agloss` and creates an `agentgloss` alias; it also handles older archives that contain only `agentgloss`.
- The release tarball packages `agloss`; `cargo install` builds both names. The VS Code `agentgloss.path` setting defaults to `agloss` while keeping its key.
- Added a CLI alias regression test (192 Rust tests + 19 extension tests = 211 total).
- Documented Windows as VS Code Remote - WSL (x86_64) with the Linux binary; native Windows executables remain out of scope. Ships as v1.0.3.

## 2026-11-28 — Session 20: v1.0.3 release

- Merged and tagged v1.0.3 (`a621847`); release workflow run 46114223685 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46114223685.
- Marketplace trusted-publishing workflow run 46114223682 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46114223682.
- GitHub release assets verified: `agentgloss-1.0.3.vsix`, both platform tarballs, and `SHA256SUMS`: https://github.com/AgingChan/agentgloss/releases/tag/v1.0.3. The macOS tarball contains `agloss`; the installer creates the `agentgloss` alias and both report `agloss 1.0.3`.
- Published VSIX: `Id="agentgloss" Version="1.0.3" Publisher="InnopiaPteLtd"`, `DisplayName=Agent Gloss`, default `agentgloss.path=agloss`.
- Marketplace lists Agent Gloss 1.0.3; crates.io reports 1.0.3.
- Windows is documented as VS Code Remote - WSL with the Linux x86_64 binary. Native Windows executables and extension hosts remain unsupported.

## 2026-11-29 — Session 21: review sidebars

- Added a three-column review layout: a table-of-contents sidebar on the left and a comments/suggestions sidebar on the right.
- The contents sidebar is built from the rendered headings, highlights the section in view while scrolling, and jumps/flashes on selection.
- The review sidebar lists visible items with kind, status, and line range. Selecting an item scrolls to its inline card; the source button reveals the anchored line in the Markdown editor through the new `revealLine` message.
- Sidebars toggle from the summary bar, persist per panel in webview state, and stack above/below the document below 1181 px, where they start collapsed.
- Added outline and review-item unit tests (10 new; 29 extension tests total), bumped the extension to 1.1.0, and updated README, CHANGELOG, spec 011, and the root status counts.

## 2026-11-29 — Session 22: Mermaid diagram viewer

- Added a full-screen Mermaid viewer opened by clicking a rendered diagram or its hover expand button.
- Supports fit (never past 1:1), 1:1, toolbar/wheel/keyboard zoom, pointer-drag panning, Esc/backdrop close, background scroll lock, focus trapping/restoration, and closes on re-render or theme change.
- The viewer clones the rendered SVG so labels stay crisp at any zoom and keep the active theme.
- Added zoom math unit tests (6 new; 35 extension tests total), bumped the extension to 1.2.0, and updated README, CHANGELOG, spec 011, and the root status counts.

## 2026-11-29 — Session 23: v1.2.0 release

- Merged and tagged v1.2.0 (`b5c81ca`); release workflow run 46270632240 succeeded: https://github.com/AgingChan/agentgloss/actions/runs/46270632240.
- Marketplace trusted-publishing workflow run 46270632219 succeeded and published `InnopiaPteLtd.agentgloss` v1.2.0: https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss. The 1.2.0 VSIX endpoint returns HTTP 200; the public version list may lag while the Marketplace index propagates.
- GitHub release assets verified: `agentgloss-1.2.0.vsix`, both platform tarballs, and `SHA256SUMS`: https://github.com/AgingChan/agentgloss/releases/tag/v1.2.0. The macOS tarball checksum passes and reports `agloss 1.2.0`.
- crates.io published `agentgloss` 1.2.0 at 2026-11-29T14:09:42Z.
- The CLI, bridge, and sidecar schema are unchanged from v1.0.3; v1.2.0 delivers the VS Code contents/comments sidebars and the zoomable Mermaid viewer.

## 2026-12-22 — Session 24: SDLC harness v2 & roadmap specs (MDREVIEW-14)

- Authored specs `012` through `016` covering SDLC harness v2, core polish & cross-platform distribution, MCP/hooks/skills, Living Spec CI gate & Git diff review, and open-source launch kit.
- Registered tasks `MDREVIEW-14` through `MDREVIEW-18` in `state/tasks.json`.
- Made `scripts/env.sh` portable across standard Linux/macOS toolchains (retaining conda `rustbuild` compatibility).
- Upgraded `harness/gate.sh` to enforce task DAG/spec traceability, shell syntax, Rust+TS placeholders, Rust fmt/clippy/tests, all contract shell suites, and VS Code TypeScript/Vitest checks.
- Added `harness/tdd-check.sh` and `tests/harness.sh`; full SDLC gate passes.

## 2026-12-22 — Session 25: Core polish & cross-platform distribution (MDREVIEW-15)

- Upgraded `token_set` in `src/review/mod.rs` with CJK/Kana/Hangul bigrams alongside Latin word tokens; added 3 CJK/mixed re-anchor tests.
- Added bounded LRU cache eviction (capacity 64, configurable via `with_cache_capacity`) to `MediaManager` in `src/media.rs`; added eviction unit test.
- Gated `signal-hook` under `[target.'cfg(unix)'.dependencies]` in `Cargo.toml` for Windows MSVC portability.
- Expanded `.github/workflows/ci.yml` (Windows test job + `tests/harness.sh`) and `.github/workflows/release.yml` (5 targets: Linux x86_64/arm64, macOS arm64/x86_64, Windows x86_64 `.zip`).
- Updated `install.sh` for multi-arch Unix and added `install.ps1` with SHA-256 verification.
- Added platform-aware `missingBinaryHelp` and actionable Open Settings / Install Guide notifications in the VS Code extension; cleaned outdated README limitations.
- Full SDLC gate passes (196 Rust + 36 VS Code tests).

## 2026-12-22 — Session 26: Stdio MCP server, Plan-Mode hook & Agent Skills (MDREVIEW-16)

- Implemented zero-port stdio MCP JSON-RPC 2.0 server (`agloss mcp` in `src/mcp.rs`) exposing `request_review`, `get_review_status`, `export_review`, `resolve_items`, and `wait_for_signoff`.
- Implemented Claude Code `ExitPlanMode` `PermissionRequest` hook adapter (`agloss hook claude-plan` in `src/hook.rs`) supporting deterministic per-session plan materialization (preserving multi-round re-anchoring), `auto|tmux|vscode|wait` surfaces, standard allow/deny JSON envelopes, and safe non-approving fallback on abort/timeout.
- Extended `agloss install` with `claude --hook [--global]` (idempotent non-destructive `settings.json` merge) and `skill` (`.agents/skills/agentgloss-review/SKILL.md`).
- Added `tests/mcp.rs` (4 integration tests) and `tests/hook.rs` (5 integration tests) plus unit tests; 210 Rust + 36 VS Code tests pass with `clippy -D warnings`.

## 2026-12-22 — Session 27: Living Spec CI gate & local Git diff code review (MDREVIEW-17)

- Implemented `agloss check <files...> [--json] [--sidecar]` in `src/cli.rs` for hash-bound CI approval gating (exit 0 all approved, 10 pending/feedback/invalidated, 2 error/corrupt).
- Implemented `agloss summary <file> [--format markdown|json]` for PR-ready review signoff cards.
- Implemented `agloss diff [target] [--staged] [--out] [--no-tui]` (`src/diff.rs`) to render local Git diffs (working tree, staged, or commit ranges) into structured Markdown with dynamic backtick fences, summary stats, and full multi-round `ReviewStore` re-anchoring across code revisions.
- Added `prepare_diff_review` tool to `agloss mcp` (`src/mcp.rs`).
- Added `tests/living_spec.rs` (4 integration tests), `tests/diff.rs` (4 integration tests), and unit tests in `src/diff.rs`; full SDLC gate passes (221 Rust + 36 VS Code tests).

## 2026-12-22 — Session 28: Open-source branding, community health & launch kit (MDREVIEW-18)

- Rewrote `README.md` and `vscode/README.md` with badges, Mermaid architecture diagram, 30-second quickstart (Hook/MCP/Diff/VS Code), and comparison matrix.
- Added `CONTRIBUTING.md`, `SECURITY.md`, `.github/ISSUE_TEMPLATE/{bug_report,feature_request}.yml`, and `.github/PULL_REQUEST_TEMPLATE.md`.
- Added launch drafts in `docs/launch/{show-hn,reddit,social-and-cn-blog}.md`.
- Expanded `tests/docs.sh` and `tests/workflows.sh` to enforce community files, YAML template syntax, and README completeness; refreshed `CHANGELOG.md` and `state/acceptance.md`.

## 2026-12-22 — Session 29: v1.3.0 release

- Merged `feat/oss-roadmap` into `main` (`df881c4`), fixed a Windows path-separator assertion in `tests/diff.rs` (`b9be1e5`), and verified `ci.yml` green across Linux (`test`), Windows MSVC (`windows`), and VS Code (`vscode`) (run `51139199012`).
- Updated GitHub repository description, Marketplace homepage, and 12 discoverability topics.
- Tagged and pushed `v1.3.0` (`b9be1e5`):
  - `release.yml` run `51139818334` succeeded across all 10 jobs (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-pc-windows-msvc`, `vscode`, `release`, `publish-crates`).
  - `publish-vscode.yml` published `InnopiaPteLtd.agentgloss` `1.3.0` to Visual Studio Marketplace via GitHub OIDC.
  - GitHub Release: https://github.com/AgingChan/agentgloss/releases/tag/v1.3.0 with all 5 platform archives, `agentgloss-1.3.0.vsix`, and `SHA256SUMS`.
  - crates.io published `agentgloss` `1.3.0`.
