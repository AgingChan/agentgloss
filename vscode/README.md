<p align="center">
  <img src="media/icon.png" width="96" height="96" alt="AgentGloss icon">
</p>

# Agent Gloss for VS Code

Review long Markdown specs, AI agent plans, and local Git diff artifacts inside
VS Code with the exact same `*.review.json` sidecar as the AgentGloss terminal
reviewer (`agloss`).

- **Zero network, zero open ports**: runs locally via the stateless `agloss bridge`
  CLI over stdin/stdout with strict webview CSP (`connect-src 'none'`).
- **Crisp Mermaid v11 diagrams** with a full-screen zoom & pan viewer.
- **Contents & Comments sidebars** for fast navigation across long specs.
- **Seamless agent loop**: works alongside `agloss mcp`, `agloss hook claude-plan`,
  `agloss diff`, `agloss check`, and `agloss review`.

## Requirements

- VS Code 1.90 or newer.
- The `agloss` CLI binary (macOS, Linux, or Windows):
  - **macOS / Linux**: `curl -fsSL https://raw.githubusercontent.com/AgingChan/agentgloss/main/install.sh | sh`
  - **Windows (PowerShell)**: `irm https://raw.githubusercontent.com/AgingChan/agentgloss/main/install.ps1 | iex`
  - **Cargo**: `cargo install agentgloss`
- A trusted workspace.

## Setup

Put `agloss` on `PATH`, or set the machine-scoped `agentgloss.path` setting:

```json
{
  "agentgloss.path": "/Users/you/.local/bin/agloss"
}
```

If `agloss` is not found, the extension shows an actionable prompt with direct
**Open Settings** and **Install Guide** buttons. It never runs in an untrusted
workspace and always spawns the binary directly without a shell.

## Use

1. Open any Markdown spec, agent plan, or generated diff review (`agloss diff --no-tui`).
2. Run **Agent Gloss: Open Review** from the editor title bar icon, Command Palette,
   Explorer file context menu, or editor-tab context menu.
3. Select rendered text or a block to add a comment or suggested edit.
4. Use the inline cards or Comments sidebar to edit, resolve, reopen, delete, or
   reattach stale items.
5. Click **Sign off** — with open/stale items the review is sent as feedback;
   otherwise the current document hash is approved.
6. Your coding agent collects the structured review via `agloss mcp`,
   `agloss hook claude-plan`, `agloss export`, or `agloss wait`.

The webview reads the on-disk document. If the editor has unsaved changes, a
banner prompts you to save before mutating the review.

### Contents and comments sidebars

On wide panels the review uses three columns. **Contents** on the left lists
every heading, highlights the active section while scrolling, and jumps on
click. **Comments** on the right lists every open, stale, and resolved item with
its status and line range; clicking an item scrolls to its inline card, and the
source button reveals the anchored line in the Markdown editor. Both sidebars
toggle from the summary bar and stack cleanly on narrow panels.

### Full-screen Mermaid viewer

Click any rendered Mermaid diagram (or its hover expand button) to open the
full-screen vector viewer. Zoom with toolbar buttons, mouse wheel/trackpad, or
`+`/`-`; press `0` to fit; drag to pan; click **1:1** for actual size; press
`Esc` or click the backdrop to close.

### Exact line selections

Rendered selections snap to annotated blocks/paragraphs. For line-exact
selections (including inside tables and code fences), select text in the normal
Markdown editor and run **Agent Gloss: Comment on Selection** or **Agent Gloss:
Suggest Edit for Selection** from the context menu.

## Interoperability & Security

- **TUI and VS Code are interchangeable**: both read and write `<file>.review.json`,
  and the webview refreshes automatically when another front end updates it.
- While a terminal `agloss review` session holds the sidecar lock, the webview
  stays readable and displays a clear lock notice.
- Local images load only from the document directory or open workspace folders;
  remote images render as links.
- Mermaid runs in strict security mode; invalid diagrams fall back to source.

## Development

```sh
npm ci
npm run check     # TypeScript
npm test          # Vitest + jsdom
npm run build     # esbuild bundles
npm run package   # VSIX in this directory
```

Install from the [Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss)
or locally via `code --install-extension agentgloss-<version>.vsix --force`.

## Marketplace Publishing

`.github/workflows/publish-vscode.yml` publishes on `v*` tags via Visual Studio
Marketplace Trusted Publishing over GitHub OIDC (`vsce publish --oidc`), with no
PAT.

## Known Limitations

- Rendered selections snap to annotated blocks/paragraphs; line-exact selection
  inside fences or tables uses the Markdown source-editor context menu commands.
- Custom `--sidecar` paths are not configurable in the webview UI yet.
