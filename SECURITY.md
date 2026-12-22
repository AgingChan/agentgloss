# Security Policy

## Security Model

AgentGloss is designed for air-gapped, privacy-sensitive, and enterprise
engineering environments:

- **Zero network access**: The `agloss` binary makes no outbound network calls,
  collects no telemetry, and never fetches remote images (remote URLs render as
  link-styled text).
- **Zero listening ports**: Both `agloss mcp` (stdio JSON-RPC 2.0) and
  `agloss bridge` (short-lived child process) communicate strictly over
  stdin/stdout — there is no localhost HTTP server to expose on shared machines
  or devcontainers.
- **No shell interpolation**: The VS Code extension requires a trusted workspace
  and spawns `agloss` directly with `child_process.spawn` (`shell: false`).
- **Webview & terminal hardening**:
  - The VS Code webview enforces a strict Content-Security-Policy
    (`default-src 'none'; connect-src 'none'; script-src 'nonce-...'`), restricts
    local images to the document directory and workspace roots, and runs Mermaid
    in strict security mode.
  - Exported prompts and terminal views sanitize control characters to mitigate
    ANSI/OSC terminal escape injection.
- **Supply-chain verification**: Release archives (`*.tar.gz`, `*.zip`,
  `*.vsix`) are published with `SHA256SUMS` verified by `install.sh` and
  `install.ps1`. VS Code Marketplace releases use GitHub OIDC Trusted Publishing
  with no long-lived PAT.

## Reporting a Vulnerability

If you discover a security vulnerability (for example, path traversal, command
injection, CSP bypass, or sidecar tampering), please **do not open a public
issue**.

Instead, report it privately via GitHub Security Advisories:
- https://github.com/AgingChan/agentgloss/security/advisories/new

Please include a minimal reproduction, affected version (`agloss --version`),
and operating system. We aim to acknowledge reports within 72 hours and ship a
coordinated fix promptly.
