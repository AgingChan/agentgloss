# X / Twitter Thread & 中文社区发布稿

---

## X / Twitter Thread (English)

**Tweet 1 (Hook):**
AI coding agents made writing code cheap. The real bottleneck in 2026 is **review fatigue** — skimming 200-line plans in terminal scrollback and hitting LGTM.

So I open-sourced **AgentGloss (`agloss`)**: a local-first, zero-port Rust TUI + VS Code review surface for agent plans, specs, and Git diffs.

🧵 Here's how it works & why I built it differently:

**Tweet 2 (Zero-friction integration):**
No manual copy-paste:
- `agloss install claude --hook` intercepts Claude Code's `ExitPlanMode` automatically
- `agloss mcp` exposes a zero-port stdio MCP server for Claude Code, Codex, Cursor, OpenCode & Gemini CLI
- `agloss diff` turns your local Git diff into a reviewable, multi-round spec

**Tweet 3 (Dual surface + Mermaid):**
Terminal or VS Code — pick whichever you're in. Both share the exact same `<file>.review.json` sidecar with atomic writes and file locking.

- Terminal: Vim/mouse TUI, inline Kitty/iTerm2/Sixel graphics, pure-Rust Mermaid rendering
- VS Code: Contents/Comments sidebars + full-screen zoomable Mermaid v11 viewer

**Tweet 4 (Multi-round re-anchoring & Living Specs):**
When the agent revises the plan or code, your unresolved comments don't vanish:
1. Exact quote + 32-char context scoring
2. Whitespace-normalized match
3. Heading-scoped Jaccard (with CJK bigrams!)

Approvals are bound to the file's SHA-256 hash — so `agloss check` even works as a Living Spec CI gate.

**Tweet 5 (CTA):**
100% MIT open source. Single static binary for Linux, macOS, and Windows. Zero network calls, zero open ports, 257 automated tests.

GitHub: https://github.com/AgingChan/agentgloss
VS Code: https://marketplace.visualstudio.com/items?itemName=InnopiaPteLtd.agentgloss

Stars, issues, and brutally honest feedback welcome!

---

## 中文技术社区长文大纲（V2EX / 掘金 / 公众号 / 即刻）

### 标题备选
1. 《写给 AI 编程时代的「评审疲劳」：我用 Rust + VS Code 开源了一个零联网的 Plan / Spec / Diff 审阅工具 AgentGloss》
2. 《拒绝盲批 AI 计划：开源一个单二进制、支持 Claude Code Hook 和 stdio MCP 的本地审阅器》

### 正文结构

1. **痛点切入：2026 年的编程瓶颈不在写代码，而在「审方案」**
   - Claude Code / Codex / Cursor 的 Plan Mode 越来越长，在终端里滚屏看 200 行 Markdown 计划，人很容易进入 *cognitive surrender*（懒得细看，直接回复「可以」），等改完 20 个文件才发现架构前提错了。
   - 现有浏览器方案（如 Plannotator、crit.md）很好用，但会起本地 HTTP 端口、依赖浏览器跳出，在企业内网或终端重度场景下有安全边界和使用割裂感。

2. **AgentGloss 的核心架构取舍（展示个人工程品味）**
   - **单核 Rust + 双端互通**：解析、行号 Source Map、多轮重定位、文件锁全部收口在 Rust 单二进制；终端 TUI 和 VS Code 扩展通过无状态短进程 JSON Bridge 共享同一份 `*.review.json`。
   - **零联网、零开放端口、零 Tokio 异步运行时**：`agloss mcp` 纯 stdio JSON-RPC 2.0，`agloss hook claude-plan` 直接挂进 Claude Code `ExitPlanMode`，安全审计极简。
   - **真正可用的多轮 Re-anchor（含中文支持）**：三级重定位（精确上下文匹配 → 空白归一化 → 同标题路径下的拉丁词 + CJK Bigram Jaccard），批注不会因为 Agent 改写文档而静默消失；审批绑定 SHA-256 哈希，文档一改自动失效。
   - **从 Plan 到代码 Diff 到 CI 门禁闭环**：`agloss review` 审规格、`agloss diff` 审本地代码改动、`agloss check` 把 Spec 签核挂进 CI、`agloss summary` 一键生成 PR 审签卡片。

3. **30 秒上手体验**
   - `curl` / PowerShell `irm` / `cargo install agentgloss`
   - `agloss install claude --hook` + `claude mcp add agentgloss -- agloss mcp`
   - VS Code 搜索 **Agent Gloss**（`InnopiaPteLtd.agentgloss`）

4. **开源与 Spec-Driven + TDD 工程实践**
   - 仓库内置完整的本地 SDLC Harness（`specs/` 规格先行 + `state/tasks.json` 任务追踪 + `./harness/gate.sh` 257 个自动化测试门禁），欢迎对 Rust TUI、MCP、Spec-Driven Development 感兴趣的朋友交流或提 PR。
