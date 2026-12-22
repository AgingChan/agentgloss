//! Agent hook adapters (e.g. Claude Code ExitPlanMode PermissionRequest hook).

use crate::agent;
use crate::cli::{EXIT_ABORTED, EXIT_OK, ReviewArgs};
use crate::document::Document;
use crate::review::export::export_prompt;
use crate::review::{ReviewStore, StoreLock, sidecar_path};
use clap::{Args, Subcommand, ValueEnum};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

#[derive(Debug, Args)]
pub struct HookArgs {
    #[command(subcommand)]
    pub command: HookCommand,
}

#[derive(Debug, Subcommand)]
pub enum HookCommand {
    /// Intercept Claude Code's ExitPlanMode PermissionRequest hook.
    ClaudePlan(ClaudePlanHookArgs),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum HookSurface {
    Auto,
    Tmux,
    Vscode,
    Wait,
}

#[derive(Debug, Args)]
pub struct ClaudePlanHookArgs {
    /// Review surface to launch when a plan arrives.
    #[arg(long, value_enum, default_value_t = HookSurface::Auto)]
    pub surface: HookSurface,
    /// Directory where session plan Markdown files are materialized.
    #[arg(long)]
    pub plans_dir: Option<PathBuf>,
    /// Maximum seconds to wait for signoff in wait/vscode surfaces (0 = no timeout).
    #[arg(long, default_value_t = 1800)]
    pub timeout: u64,
    /// Polling interval in milliseconds for wait/vscode surfaces.
    #[arg(long, default_value_t = 200)]
    pub interval: u64,
}

#[derive(Debug, Default, Deserialize)]
struct ClaudePlanPayload {
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    plan_file_path: Option<String>,
    #[serde(default)]
    tool_input: Option<Value>,
}

pub fn run(args: &HookArgs) -> anyhow::Result<i32> {
    match &args.command {
        HookCommand::ClaudePlan(plan_args) => run_claude_plan(plan_args),
    }
}

fn run_claude_plan(args: &ClaudePlanHookArgs) -> anyhow::Result<i32> {
    let mut raw = String::new();
    std::io::stdin().read_to_string(&mut raw)?;
    if raw.trim().is_empty() {
        return Ok(EXIT_OK);
    }

    let payload: ClaudePlanPayload = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("agloss hook: ignoring invalid JSON payload: {error}");
            return Ok(EXIT_OK);
        }
    };

    let Some(plan_path) = materialize_plan(&payload, args.plans_dir.as_deref())? else {
        return Ok(EXIT_OK);
    };

    let sidecar = sidecar_path(&plan_path);
    {
        let document = Document::load(&plan_path)?;
        let _lock = StoreLock::acquire(&sidecar)?;
        let outcome = ReviewStore::load_or_recover(
            &sidecar,
            &document.path.display().to_string(),
            &document.hash,
        )?;
        let mut store = outcome.store;
        store.start_round_if_changed(&document);
        store.request();
        store.save(&sidecar)?;
    }

    let surface = resolve_surface(args.surface);
    let outcome = match surface {
        HookSurface::Tmux => run_tmux_surface(&plan_path, &sidecar)?,
        HookSurface::Vscode => {
            try_open_in_vscode(&plan_path);
            wait_for_hook_signoff(&plan_path, &sidecar, args.timeout, args.interval)?
        }
        HookSurface::Wait | HookSurface::Auto => {
            eprintln!(
                "agloss hook: waiting for plan review — run `agloss review {}` or open it in VS Code.",
                agent::display_path(&plan_path)
            );
            wait_for_hook_signoff(&plan_path, &sidecar, args.timeout, args.interval)?
        }
    };

    if let Some(decision) = outcome {
        println!("{}", serde_json::to_string(&decision)?);
    }
    Ok(EXIT_OK)
}

fn resolve_surface(choice: HookSurface) -> HookSurface {
    match choice {
        HookSurface::Auto => {
            if std::env::var_os("TMUX").is_some() {
                HookSurface::Tmux
            } else {
                HookSurface::Wait
            }
        }
        other => other,
    }
}

fn sanitize_session_id(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "default".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

fn extract_existing_plan_path(payload: &ClaudePlanPayload) -> Option<PathBuf> {
    let candidates = [
        payload.plan_file_path.as_deref(),
        payload
            .tool_input
            .as_ref()
            .and_then(|v| v.get("plan_file_path"))
            .and_then(Value::as_str),
        payload
            .tool_input
            .as_ref()
            .and_then(|v| v.get("planPath"))
            .and_then(Value::as_str),
    ];
    for path_str in candidates.into_iter().flatten() {
        let candidate = PathBuf::from(path_str);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn extract_plan_text(payload: &ClaudePlanPayload) -> Option<String> {
    payload
        .tool_input
        .as_ref()
        .and_then(|v| v.get("plan"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(String::from)
}

fn materialize_plan(
    payload: &ClaudePlanPayload,
    plans_dir_override: Option<&Path>,
) -> anyhow::Result<Option<PathBuf>> {
    if let Some(existing) = extract_existing_plan_path(payload) {
        return Ok(Some(existing));
    }
    let Some(plan_text) = extract_plan_text(payload) else {
        return Ok(None);
    };

    let base_dir = if let Some(dir) = plans_dir_override {
        dir.to_path_buf()
    } else {
        let root = payload
            .cwd
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        root.join(".agentgloss").join("plans")
    };

    std::fs::create_dir_all(&base_dir)?;
    let session = sanitize_session_id(payload.session_id.as_deref().unwrap_or("default"));
    let plan_path = base_dir.join(format!("{session}.md"));
    std::fs::write(&plan_path, plan_text)?;
    Ok(Some(plan_path))
}

fn try_open_in_vscode(plan_path: &Path) {
    if let Err(error) = Command::new("code").arg(plan_path).status() {
        eprintln!(
            "agloss hook: could not launch VS Code ({error}); open {} manually or run `agloss review {}`",
            plan_path.display(),
            agent::display_path(plan_path)
        );
    }
}

fn run_tmux_surface(plan_path: &Path, sidecar: &Path) -> anyhow::Result<Option<Value>> {
    let review_args = ReviewArgs {
        file: plan_path.to_path_buf(),
        keys: None,
        no_mouse: false,
        protocol: None,
        theme: None,
        sidecar: None,
        tmux: true,
        detach: false,
    };
    let exit_code = agent::run_tmux_silent(&review_args)?;
    if exit_code == EXIT_ABORTED {
        return Ok(None);
    }
    decision_from_sidecar(plan_path, sidecar)
}

fn wait_for_hook_signoff(
    plan_path: &Path,
    sidecar: &Path,
    timeout_secs: u64,
    interval_ms: u64,
) -> anyhow::Result<Option<Value>> {
    let start = Instant::now();
    let timeout = Duration::from_secs(timeout_secs);
    let interval = Duration::from_millis(interval_ms.max(50));

    loop {
        let document = Document::load(plan_path)?;
        if sidecar.exists() {
            let store = ReviewStore::load(sidecar)?;
            if store.last_signoff.is_some() && store.doc_hash == document.hash {
                return decision_from_store(&store);
            }
        }
        if timeout_secs > 0 && start.elapsed() >= timeout {
            eprintln!("agloss hook: review timed out; falling back to native prompt");
            return Ok(None);
        }
        std::thread::sleep(interval);
    }
}

fn decision_from_sidecar(plan_path: &Path, sidecar: &Path) -> anyhow::Result<Option<Value>> {
    let document = Document::load(plan_path)?;
    if !sidecar.exists() {
        return Ok(None);
    }
    let mut store = ReviewStore::load(sidecar)?;
    store.start_round_if_changed(&document);
    if store.last_signoff.is_none() {
        return Ok(None);
    }
    decision_from_store(&store)
}

fn decision_from_store(store: &ReviewStore) -> anyhow::Result<Option<Value>> {
    if store.is_approved() {
        Ok(Some(permission_allow()))
    } else if store.has_feedback() {
        let prompt = export_prompt(store, false, None);
        Ok(Some(permission_deny(&prompt)))
    } else {
        Ok(None)
    }
}

pub fn permission_allow() -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PermissionRequest",
            "decision": {
                "behavior": "allow"
            }
        }
    })
}

pub fn permission_deny(message: &str) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PermissionRequest",
            "decision": {
                "behavior": "deny",
                "message": message
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_session_ids_safely() {
        assert_eq!(sanitize_session_id("abc_123-xyz"), "abc_123-xyz");
        assert_eq!(sanitize_session_id("../evil/path"), "evil-path");
        assert_eq!(sanitize_session_id("///"), "default");
    }

    #[test]
    fn permission_envelopes_match_claude_code_schema() {
        let allow = permission_allow();
        assert_eq!(
            allow["hookSpecificOutput"]["hookEventName"],
            "PermissionRequest"
        );
        assert_eq!(allow["hookSpecificOutput"]["decision"]["behavior"], "allow");

        let deny = permission_deny("Fix item c1");
        assert_eq!(deny["hookSpecificOutput"]["decision"]["behavior"], "deny");
        assert_eq!(
            deny["hookSpecificOutput"]["decision"]["message"],
            "Fix item c1"
        );
    }
}
