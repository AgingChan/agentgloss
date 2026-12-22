# 013 — Core Polish and Cross-Platform Distribution

## Purpose

Remove adoption blockers for open-source users across platforms and languages:
reliable CJK block re-anchoring, bounded media memory usage, native Windows and
Linux ARM64 / macOS x86_64 release builds, PowerShell installation, and clearer
VS Code missing-binary recovery.

## Requirements

### 1. CJK-aware block re-anchoring (`src/review/mod.rs`)
- `token_set(text)` preserves ASCII/Latin alphanumeric word tokenization
  (lowercased) AND emits character bigrams for contiguous CJK/Kana/Hangul runs
  (plus single-char fallback for 1-character CJK runs).
- Existing English/Latin Jaccard behavior and thresholds (`>= 0.5`) remain
  unchanged so all existing anchor tests continue to pass verbatim.
- Editing 1–2 characters in a Chinese/Japanese/Korean paragraph under the same
  heading path must still re-anchor via the `"block"` fallback instead of
  becoming stale.

### 2. Bounded LRU media encoding cache (`src/media.rs`)
- `MediaManager` bounds its in-memory encoded protocol cache (`protocols`) to a
  configurable maximum capacity (default `64` entries).
- Calling `get(&key)` (or `get_mut` / touch) updates recency so hot visible
  media stays cached; inserting a new encoded entry when at capacity evicts the
  least-recently-used entry.
- `clear_encodings()` continues to bump `generation` and clear `protocols`,
  `errors`, `pending`, and LRU order.
- A constructor helper or test hook (`with_cache_capacity(capacity)`) allows
  deterministic unit testing of eviction order.

### 3. Cross-platform Rust build & release matrix
- `Cargo.toml` places `signal-hook` under `[target.'cfg(unix)'.dependencies]` so
  non-Unix targets (Windows MSVC) compile without Unix-only signal crates.
- `.github/workflows/ci.yml` includes a `windows` check/test job on
  `windows-latest` (`cargo test --all-features --target x86_64-pc-windows-msvc`).
- `.github/workflows/release.yml` builds and packages:
  - `x86_64-unknown-linux-musl` (`.tar.gz`)
  - `aarch64-unknown-linux-musl` (`.tar.gz`, cross-built or arm64 runner)
  - `aarch64-apple-darwin` (`.tar.gz`)
  - `x86_64-apple-darwin` (`.tar.gz`)
  - `x86_64-pc-windows-msvc` (`.zip` containing `agloss.exe`, `LICENSE`, `README.md`)
- `SHA256SUMS` covers all `.tar.gz`, `.zip`, and `.vsix` release assets.

### 4. Installers and VS Code missing-binary UX
- `install.sh` supports `Linux-x86_64`, `Linux-arm64`/`aarch64`, `Darwin-arm64`,
  and `Darwin-x86_64`.
- `install.ps1` downloads `agentgloss-x86_64-pc-windows-msvc.zip` from GitHub
  Releases, verifies its SHA-256 against `SHA256SUMS`, extracts `agloss.exe` and
  an `agentgloss.exe` copy into `$env:LOCALAPPDATA\agentgloss\bin` (or `-Dir`),
  and prints/optionally guides adding it to user `PATH`.
- VS Code extension (`vscode/src/reviewPanel.ts` / `vscode/src/bridge.ts`):
  - When the binary is missing (`code === "not_found"`), display an actionable
    VS Code warning notification with buttons to open Settings (`agentgloss.path`)
    or open the install documentation URL.
  - Keep non-shell `spawn` security guarantees unchanged.

### 5. Documentation consistency
- Remove outdated contradictions in `README.md` and `vscode/README.md` claiming
  the extension is unpublished or that native Windows is unsupported once the
  Windows release target and `install.ps1` are in place.

## Acceptance

- All existing 192 Rust + 35 VS Code tests pass without regression.
- New CJK re-anchor tests and LRU eviction tests pass.
- `tests/install.sh`, `tests/docs.sh`, `tests/workflows.sh`, and `tests/package.sh`
  pass.
- `vscode` TypeScript check, Vitest suite, and `npm run package` pass.

## Tests

- Unit tests in `src/review/mod.rs`: CJK minor edit re-anchors via `"block"`,
  CJK major rewrite goes stale, mixed English+CJK tokenization works.
- Unit tests in `src/media.rs`: LRU cache evicts least-recently-used key when
  exceeding capacity and retains touched keys.
- Shell tests in `tests/install.sh` and `tests/workflows.sh` verifying multi-arch
  and Windows release matrix entries + `install.ps1` presence.
- Vitest test in `vscode/test/bridge.test.ts` verifying `not_found` error code
  and platform-appropriate message.
