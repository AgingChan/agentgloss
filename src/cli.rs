//! Command-line interface and command dispatch.

use crate::agent;
use crate::bridge::BridgeArgs;
use crate::config::{Config, Keys, Protocol, Theme};
use crate::document::Document;
use crate::hook::HookArgs;
use crate::review::export::{export_exit_code, export_json, export_prompt, status_label};
use crate::review::{ReviewStore, StoreLock, sidecar_path};
use crate::tui::{self, TuiOptions};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const EXIT_OK: i32 = 0;
pub const EXIT_ABORTED: i32 = 1;
pub const EXIT_ERROR: i32 = 2;
pub const EXIT_TIMEOUT: i32 = 3;
pub const EXIT_FEEDBACK: i32 = 10;
pub const EXIT_TUI_APPROVED: i32 = 20;
pub const EXIT_TUI_FEEDBACK: i32 = 21;
pub const EXIT_TUI_ABORTED: i32 = 22;

#[derive(Debug, Parser)]
#[command(
    name = "agloss",
    version,
    about = "Terminal reviewer for long Markdown specs"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Review a Markdown file in the terminal.
    Review(ReviewArgs),
    /// Mark a review as requested and print the handoff commands.
    Request {
        file: PathBuf,
        #[arg(long)]
        sidecar: Option<PathBuf>,
    },
    /// Block until the human signs off, then print the review.
    Wait(WaitArgs),
    /// Print the numbered review or JSON.
    Export(ExportArgs),
    /// Show review status.
    Status(StatusArgs),
    /// Mark review items resolved.
    Resolve {
        file: PathBuf,
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(long)]
        sidecar: Option<PathBuf>,
    },
    /// Install an agent integration recipe, skill, or hook.
    Install(InstallArgs),
    /// Run a local stdio MCP server (JSON-RPC 2.0, zero open ports).
    Mcp,
    /// Run an agent lifecycle hook adapter (e.g. Claude Code ExitPlanMode).
    Hook(HookArgs),
    /// Verify spec files have valid, up-to-date approvals (for CI gating).
    Check(CheckArgs),
    /// Emit a PR-ready Markdown or JSON review signoff summary.
    Summary(SummaryArgs),
    /// Review local Git diffs in the TUI or materialize a reviewable diff Markdown file.
    Diff(DiffArgs),
    /// Internal JSON bridge for editor integrations.
    #[command(hide = true)]
    Bridge(BridgeArgs),
    /// Internal TUI entry point used by the tmux adapter.
    #[command(name = "__tui", hide = true)]
    Tui(ReviewArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ReviewArgs {
    pub file: PathBuf,
    #[arg(long, value_enum)]
    pub keys: Option<Keys>,
    #[arg(long)]
    pub no_mouse: bool,
    #[arg(long, value_enum)]
    pub protocol: Option<Protocol>,
    #[arg(long, value_enum)]
    pub theme: Option<Theme>,
    #[arg(long)]
    pub sidecar: Option<PathBuf>,
    #[arg(long)]
    pub tmux: bool,
    #[arg(long)]
    pub detach: bool,
}

#[derive(Debug, Args)]
pub struct WaitArgs {
    pub file: PathBuf,
    #[arg(long, default_value_t = 1800)]
    pub timeout: u64,
    #[arg(long, default_value_t = 500)]
    pub interval: u64,
    #[arg(long)]
    pub sidecar: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    Prompt,
    Json,
}

#[derive(Debug, Args)]
pub struct ExportArgs {
    pub file: PathBuf,
    #[arg(long, value_enum, default_value_t = ExportFormat::Prompt)]
    pub format: ExportFormat,
    #[arg(long)]
    pub all: bool,
    #[arg(long)]
    pub sidecar: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct StatusArgs {
    pub file: PathBuf,
    #[arg(long)]
    pub json: bool,
    #[arg(long)]
    pub sidecar: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct CheckArgs {
    #[arg(required = true)]
    pub files: Vec<PathBuf>,
    #[arg(long)]
    pub json: bool,
    #[arg(long)]
    pub sidecar: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SummaryFormat {
    Markdown,
    Json,
}

#[derive(Debug, Args)]
pub struct SummaryArgs {
    pub file: PathBuf,
    #[arg(long, value_enum, default_value_t = SummaryFormat::Markdown)]
    pub format: SummaryFormat,
    #[arg(long)]
    pub sidecar: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct DiffArgs {
    /// Optional git diff target or range (e.g. HEAD~1, main...HEAD).
    pub target: Option<String>,
    /// Review staged changes (`git diff --cached`).
    #[arg(long)]
    pub staged: bool,
    /// Write the generated diff Markdown file to a custom path.
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Materialize the diff Markdown and print handoff commands without opening the TUI.
    #[arg(long)]
    pub no_tui: bool,
    #[arg(long, value_enum)]
    pub keys: Option<Keys>,
    #[arg(long)]
    pub no_mouse: bool,
    #[arg(long, value_enum)]
    pub protocol: Option<Protocol>,
    #[arg(long, value_enum)]
    pub theme: Option<Theme>,
    #[arg(long)]
    pub tmux: bool,
    #[arg(long)]
    pub detach: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum InstallAgent {
    Claude,
    Codex,
    Gemini,
    Generic,
    Skill,
}

#[derive(Debug, Args)]
pub struct InstallArgs {
    #[arg(value_enum)]
    pub agent: InstallAgent,
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// For Claude: register the ExitPlanMode PermissionRequest hook in settings.json.
    #[arg(long)]
    pub hook: bool,
    /// With --hook: write to ~/.claude/settings.json instead of <dir>/.claude/settings.json.
    #[arg(long)]
    pub global: bool,
}

pub fn run() -> i32 {
    let cli = Cli::parse();
    match dispatch(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("agloss: {error}");
            EXIT_ERROR
        }
    }
}

fn dispatch(cli: Cli) -> anyhow::Result<i32> {
    match cli.command {
        Command::Review(args) => {
            if args.tmux || args.detach {
                agent::run_tmux(&args)
            } else {
                run_review(&args, false)
            }
        }
        Command::Tui(args) => {
            let code = run_review(&args, true)?;
            let tui_code = match code {
                EXIT_OK => EXIT_TUI_APPROVED,
                EXIT_FEEDBACK => EXIT_TUI_FEEDBACK,
                EXIT_ABORTED => EXIT_TUI_ABORTED,
                other => other,
            };
            persist_tui_result(tui_code);
            Ok(tui_code)
        }
        Command::Request { file, sidecar } => run_request(&file, sidecar.as_ref()),
        Command::Wait(args) => run_wait(&args),
        Command::Export(args) => run_export(&args),
        Command::Status(args) => run_status(&args),
        Command::Resolve { file, ids, sidecar } => run_resolve(&file, &ids, sidecar.as_ref()),
        Command::Install(args) => run_install(&args),
        Command::Mcp => crate::mcp::run(),
        Command::Hook(args) => crate::hook::run(&args),
        Command::Check(args) => run_check(&args),
        Command::Summary(args) => run_summary(&args),
        Command::Diff(args) => run_diff(&args),
        Command::Bridge(args) => Ok(crate::bridge::run(&args)),
    }
}

fn persist_tui_result(code: i32) {
    if let Some(path) = std::env::var_os("AGENTGLOSS_RESULT_FILE") {
        let _ = std::fs::write(path, format!("{code}\n"));
    }
}

fn load_config() -> anyhow::Result<Config> {
    Config::load().map_err(Into::into)
}

fn resolved_sidecar(args: &ReviewArgs) -> PathBuf {
    args.sidecar
        .clone()
        .unwrap_or_else(|| sidecar_path(&args.file))
}

fn run_review(args: &ReviewArgs, internal: bool) -> anyhow::Result<i32> {
    let config = load_config()?;
    let document = Document::load(&args.file)?;
    let sidecar = resolved_sidecar(args);
    let _lock = StoreLock::acquire(&sidecar)?;
    let outcome = ReviewStore::load_or_recover(
        &sidecar,
        &document.path.display().to_string(),
        &document.hash,
    )?;
    if let Some(backup) = &outcome.backup_path {
        eprintln!(
            "agloss: corrupt review state backed up to {}",
            backup.display()
        );
    }
    let mut store = outcome.store;
    let startup_status = outcome.backup_path.as_ref().map(|backup| {
        format!(
            "Recovered corrupt review state; backup: {}",
            backup.display()
        )
    });
    store.start_round_if_changed(&document);
    store.save(&sidecar)?;

    let options = TuiOptions {
        keys: args.keys.unwrap_or(config.keys),
        mouse: !args.no_mouse && config.mouse,
        protocol: args.protocol.unwrap_or(config.protocol),
        theme: args.theme.unwrap_or(config.theme),
        mermaid_engine: config.mermaid_engine,
        cache_dir: config.cache_dir(),
    };

    let exit = tui::run(&document, &mut store, &sidecar, &options, startup_status)?;
    store.save(&sidecar)?;

    match exit {
        tui::TuiExit::Aborted => Ok(EXIT_ABORTED),
        tui::TuiExit::Feedback => {
            if !internal {
                print!("{}", export_prompt(&store, false, args.sidecar.as_deref()));
            }
            Ok(EXIT_FEEDBACK)
        }
        tui::TuiExit::Approved => {
            if !internal {
                print!("{}", export_prompt(&store, false, args.sidecar.as_deref()));
            }
            Ok(EXIT_OK)
        }
    }
}

fn chosen_sidecar(file: &Path, override_path: Option<&PathBuf>) -> PathBuf {
    override_path.cloned().unwrap_or_else(|| sidecar_path(file))
}

fn run_request(file: &PathBuf, sidecar_override: Option<&PathBuf>) -> anyhow::Result<i32> {
    let document = Document::load(file)?;
    let sidecar = chosen_sidecar(file, sidecar_override);
    let _lock = StoreLock::acquire(&sidecar)?;
    let outcome = ReviewStore::load_or_recover(
        &sidecar,
        &document.path.display().to_string(),
        &document.hash,
    )?;
    if let Some(backup) = &outcome.backup_path {
        eprintln!(
            "agloss: corrupt review state backed up to {}",
            backup.display()
        );
    }
    let mut store = outcome.store;
    store.start_round_if_changed(&document);
    store.request();
    store.save(&sidecar)?;
    println!("Review requested for {}", file.display());
    let sidecar_flag = sidecar_override
        .map(|path| format!(" --sidecar {}", agent::display_path(path)))
        .unwrap_or_default();
    let file_display = agent::display_path(file);
    println!("Human: agloss review {file_display}{sidecar_flag}");
    println!(
        "Agent: agloss export {file_display}{sidecar_flag}   (or agloss wait {file_display}{sidecar_flag})"
    );
    Ok(EXIT_OK)
}

fn run_wait(args: &WaitArgs) -> anyhow::Result<i32> {
    let start = Instant::now();
    let timeout = Duration::from_secs(args.timeout);
    let interval = Duration::from_millis(args.interval.max(50));
    let sidecar = chosen_sidecar(&args.file, args.sidecar.as_ref());
    loop {
        let document = Document::load(&args.file)?;
        if sidecar.exists() {
            let store = ReviewStore::load(&sidecar)?;
            if store.last_signoff.is_some() && store.doc_hash == document.hash {
                print!("{}", export_prompt(&store, false, args.sidecar.as_deref()));
                return Ok(if store.is_approved() {
                    EXIT_OK
                } else {
                    EXIT_FEEDBACK
                });
            }
        }
        if args.timeout > 0 && start.elapsed() >= timeout {
            eprintln!("agloss: review wait timed out");
            return Ok(EXIT_TIMEOUT);
        }
        std::thread::sleep(interval);
    }
}

fn run_export(args: &ExportArgs) -> anyhow::Result<i32> {
    let document = Document::load(&args.file)?;
    let sidecar = chosen_sidecar(&args.file, args.sidecar.as_ref());
    if !sidecar.exists() {
        anyhow::bail!("no review state at {}", sidecar.display());
    }
    let _lock = StoreLock::acquire(&sidecar)?;
    let store = ReviewStore::load(&sidecar)?;
    let mut view = store.clone();
    if view.doc_hash != document.hash {
        view.doc_hash = document.hash.clone();
        view.approval = None;
        view.reanchor(&document);
    }
    match args.format {
        ExportFormat::Prompt => print!(
            "{}",
            export_prompt(&view, args.all, args.sidecar.as_deref())
        ),
        ExportFormat::Json => {
            println!(
                "{}",
                serde_json::to_string_pretty(&export_json(&view, args.all))?
            );
        }
    }
    Ok(export_exit_code(&view, args.all))
}

fn run_status(args: &StatusArgs) -> anyhow::Result<i32> {
    let document = Document::load(&args.file)?;
    let sidecar = chosen_sidecar(&args.file, args.sidecar.as_ref());
    let store = if sidecar.exists() {
        ReviewStore::load(&sidecar)?
    } else {
        ReviewStore::new(args.file.display().to_string(), document.hash.clone())
    };
    let doc_changed = store.doc_hash != document.hash;
    let approval_valid = store
        .approval
        .as_ref()
        .is_some_and(|approval| approval.hash == document.hash)
        && !store.has_feedback();
    let status = if store.approval.is_some() && !approval_valid {
        "invalidated"
    } else if doc_changed {
        "changed"
    } else {
        status_label(&store)
    };
    if args.json {
        let value = serde_json::json!({
            "file": store.file,
            "round": store.round,
            "status": status,
            "open": store.open_count(),
            "stale": store.stale_count(),
            "resolved": store.resolved_count(),
            "requested_at": store.requested_at,
            "approval": store.approval,
            "approval_valid": approval_valid,
            "doc_changed": doc_changed,
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
    } else {
        println!(
            "File: {}",
            crate::sanitize::sanitize_terminal_text(&store.file)
        );
        println!("Round: {}", store.round);
        println!("Status: {status}");
        println!(
            "Open: {} | Stale: {} | Resolved: {}",
            store.open_count(),
            store.stale_count(),
            store.resolved_count()
        );
        if doc_changed {
            println!("Document changed since the last review state.");
        }
        if let Some(requested) = &store.requested_at {
            println!(
                "Requested: {}",
                crate::sanitize::sanitize_terminal_text(requested)
            );
        }
        if let Some(approval) = &store.approval {
            println!(
                "Approval: {} at {} ({})",
                crate::sanitize::sanitize_terminal_text(&approval.hash),
                crate::sanitize::sanitize_terminal_text(&approval.at),
                if approval_valid {
                    "valid"
                } else {
                    "invalidated"
                }
            );
        }
    }
    Ok(EXIT_OK)
}

fn run_resolve(
    file: &Path,
    ids: &[String],
    sidecar_override: Option<&PathBuf>,
) -> anyhow::Result<i32> {
    let document = Document::load(file)?;
    let sidecar = chosen_sidecar(file, sidecar_override);
    if !sidecar.exists() {
        anyhow::bail!("no review state at {}", sidecar.display());
    }
    let _lock = StoreLock::acquire(&sidecar)?;
    let mut store = ReviewStore::load(&sidecar)?;
    store.start_round_if_changed(&document);
    for id in ids {
        store.resolve(id)?;
    }
    store.save(&sidecar)?;
    println!("Resolved: {}", ids.join(" "));
    Ok(EXIT_OK)
}

fn run_install(args: &InstallArgs) -> anyhow::Result<i32> {
    if args.hook {
        if args.agent != InstallAgent::Claude {
            anyhow::bail!("--hook is currently supported only for `agloss install claude --hook`");
        }
        let path = agent::install_claude_hook(&args.dir, args.global)?;
        println!("Updated Claude Code hook in {}", path.display());
        return Ok(EXIT_OK);
    }
    if args.global {
        anyhow::bail!("--global can only be used together with --hook");
    }
    let written = agent::install(args.agent, &args.dir)?;
    for path in written {
        println!("Wrote {}", path.display());
    }
    Ok(EXIT_OK)
}

fn inspect_file_status(
    file: &Path,
    sidecar_override: Option<&PathBuf>,
) -> anyhow::Result<(Document, Option<ReviewStore>, &'static str, bool)> {
    let document = Document::load(file)?;
    let sidecar = chosen_sidecar(file, sidecar_override);
    if !sidecar.exists() {
        return Ok((document, None, "missing", false));
    }
    let store = ReviewStore::load(&sidecar)?;
    let doc_changed = store.doc_hash != document.hash;
    let approval_valid = store
        .approval
        .as_ref()
        .is_some_and(|approval| approval.hash == document.hash)
        && !store.has_feedback();
    let status = if store.approval.is_some() && !approval_valid {
        "invalidated"
    } else if doc_changed {
        "changed"
    } else {
        status_label(&store)
    };
    Ok((document, Some(store), status, approval_valid))
}

fn run_check(args: &CheckArgs) -> anyhow::Result<i32> {
    if args.sidecar.is_some() && args.files.len() > 1 {
        anyhow::bail!("--sidecar can only be used when checking a single file");
    }

    let mut all_ok = true;
    let mut rows = Vec::with_capacity(args.files.len());

    for file in &args.files {
        let (document, store, status, approved) = inspect_file_status(file, args.sidecar.as_ref())?;
        if !approved {
            all_ok = false;
        }
        let round = store.as_ref().map_or(0, |s| s.round);
        let open = store.as_ref().map_or(0, ReviewStore::open_count);
        let stale = store.as_ref().map_or(0, ReviewStore::stale_count);
        let resolved = store.as_ref().map_or(0, ReviewStore::resolved_count);
        rows.push(serde_json::json!({
            "file": file.display().to_string(),
            "status": status,
            "approved": approved,
            "round": round,
            "open": open,
            "stale": stale,
            "resolved": resolved,
            "doc_hash": document.hash,
        }));
    }

    if args.json {
        let out = serde_json::json!({
            "ok": all_ok,
            "results": rows,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        for row in &rows {
            let mark = if row["approved"].as_bool().unwrap_or(false) {
                "PASS"
            } else {
                "FAIL"
            };
            println!(
                "[{mark}] {} — status={} round={} open={} stale={}",
                crate::sanitize::sanitize_terminal_text(row["file"].as_str().unwrap_or("")),
                row["status"].as_str().unwrap_or("unknown"),
                row["round"],
                row["open"],
                row["stale"],
            );
        }
    }

    Ok(if all_ok { EXIT_OK } else { EXIT_FEEDBACK })
}

fn run_summary(args: &SummaryArgs) -> anyhow::Result<i32> {
    let (document, store_opt, status, approved) =
        inspect_file_status(&args.file, args.sidecar.as_ref())?;
    let short_hash = &document.hash[..document.hash.len().min(12)];
    let round = store_opt.as_ref().map_or(0, |s| s.round);
    let open = store_opt.as_ref().map_or(0, ReviewStore::open_count);
    let stale = store_opt.as_ref().map_or(0, ReviewStore::stale_count);
    let resolved = store_opt.as_ref().map_or(0, ReviewStore::resolved_count);
    let approved_at = store_opt
        .as_ref()
        .filter(|_| approved)
        .and_then(|s| s.approval.as_ref())
        .map(|a| a.at.clone());

    match args.format {
        SummaryFormat::Json => {
            let value = serde_json::json!({
                "file": args.file.display().to_string(),
                "status": status,
                "approved": approved,
                "round": round,
                "doc_hash": document.hash,
                "short_hash": short_hash,
                "open": open,
                "stale": stale,
                "resolved": resolved,
                "approved_at": approved_at,
            });
            println!("{}", serde_json::to_string_pretty(&value)?);
        }
        SummaryFormat::Markdown => {
            let badge = status.to_ascii_uppercase();
            let file_clean =
                crate::sanitize::sanitize_terminal_text(&args.file.display().to_string())
                    .into_owned();
            let mut out = String::new();
            out.push_str(&format!(
                "### AgentGloss Review Summary — `{file_clean}`\n\n"
            ));
            out.push_str(&format!("- **Status**: **{badge}**\n"));
            out.push_str(&format!("- **Round**: {round}\n"));
            out.push_str(&format!("- **Document Hash**: `{short_hash}`\n"));
            out.push_str(&format!(
                "- **Items**: {open} open · {stale} stale · {resolved} resolved\n"
            ));
            if let Some(at) = &approved_at {
                out.push_str(&format!(
                    "- **Approved At**: {}\n",
                    crate::sanitize::sanitize_terminal_text(at)
                ));
            }
            if let Some(store) = &store_opt {
                let resolved_items: Vec<_> = store
                    .items
                    .iter()
                    .filter(|item| item.status == crate::review::ItemStatus::Resolved)
                    .collect();
                if !resolved_items.is_empty() {
                    out.push_str("\n**Resolved items:**\n");
                    for item in resolved_items {
                        let first_line = item.body.lines().next().unwrap_or("").trim();
                        let clean = crate::sanitize::sanitize_terminal_text(first_line);
                        out.push_str(&format!("- `[{}]` {}\n", item.id, clean));
                    }
                }
            }
            print!("{out}");
        }
    }
    Ok(EXIT_OK)
}

fn run_diff(args: &DiffArgs) -> anyhow::Result<i32> {
    let cwd = std::env::current_dir()?;
    let artifact = crate::diff::prepare_diff_review(&crate::diff::DiffOptions {
        cwd,
        target: args.target.clone(),
        staged: args.staged,
        out: args.out.clone(),
    })?;

    if !artifact.has_changes {
        println!("No diff changes to review for scope '{}'.", artifact.scope);
        return Ok(EXIT_OK);
    }

    if args.no_tui {
        let display = agent::display_path(&artifact.path);
        println!(
            "Prepared diff review ({}, {} file(s)): {}",
            artifact.scope,
            artifact.files.len(),
            artifact.path.display()
        );
        println!("Human: agloss review {display}");
        println!("Agent: agloss export {display}   (or agloss wait {display})");
        return Ok(EXIT_OK);
    }

    let review_args = ReviewArgs {
        file: artifact.path,
        keys: args.keys,
        no_mouse: args.no_mouse,
        protocol: args.protocol,
        theme: args.theme,
        sidecar: None,
        tmux: args.tmux,
        detach: args.detach,
    };
    if review_args.tmux || review_args.detach {
        agent::run_tmux(&review_args)
    } else {
        run_review(&review_args, false)
    }
}
