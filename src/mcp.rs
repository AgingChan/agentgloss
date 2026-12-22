//! Local stdio MCP (Model Context Protocol) server over JSON-RPC 2.0.
//!
//! Zero open ports, zero network calls, and zero async runtime: requests arrive
//! as newline-delimited JSON on stdin and responses are written to stdout.

use crate::agent;
use crate::document::Document;
use crate::review::export::{export_json, export_prompt, status_label};
use crate::review::{ReviewStore, StoreLock, sidecar_path};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const DEFAULT_PROTOCOL_VERSION: &str = "2024-11-05";
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &["2024-11-05", "2025-03-26", "2025-06-18"];

pub fn run() -> anyhow::Result<i32> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut writer = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = handle_line(&line) {
            writeln!(writer, "{}", serde_json::to_string(&response)?)?;
            writer.flush()?;
        }
    }
    Ok(0)
}

pub fn handle_line(line: &str) -> Option<Value> {
    let request: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(error) => {
            return Some(json_rpc_error(
                Value::Null,
                -32700,
                format!("Parse error: {error}"),
            ));
        }
    };

    let id = request.get("id").cloned();
    let Some(method) = request.get("method").and_then(Value::as_str) else {
        return id.map(|id| json_rpc_error(id, -32600, "Invalid Request: missing method"));
    };
    let params = request.get("params").cloned().unwrap_or(Value::Null);

    // Notifications (no id) never emit a JSON-RPC response.
    let id = id?;

    match method {
        "initialize" => {
            let requested = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_PROTOCOL_VERSION);
            let negotiated = if SUPPORTED_PROTOCOL_VERSIONS.contains(&requested) {
                requested
            } else {
                DEFAULT_PROTOCOL_VERSION
            };
            Some(json_rpc_result(
                id,
                json!({
                    "protocolVersion": negotiated,
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "agentgloss",
                        "version": env!("CARGO_PKG_VERSION"),
                    }
                }),
            ))
        }
        "ping" => Some(json_rpc_result(id, json!({}))),
        "tools/list" => Some(json_rpc_result(id, json!({ "tools": tool_definitions() }))),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let outcome = call_tool(name, &arguments);
            Some(json_rpc_result(id, outcome))
        }
        _ => Some(json_rpc_error(
            id,
            -32601,
            format!("Method not found: {method}"),
        )),
    }
}

fn json_rpc_result(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

fn json_rpc_error(id: Value, code: i32, message: impl Into<String>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message.into(),
        }
    })
}

fn tool_ok(text: impl Into<String>) -> Value {
    json!({
        "content": [{ "type": "text", "text": text.into() }],
        "isError": false,
    })
}

fn tool_err(message: impl Into<String>) -> Value {
    json!({
        "content": [{ "type": "text", "text": message.into() }],
        "isError": true,
    })
}

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "request_review",
            "description": "Mark a Markdown spec or plan file as ready for human review in AgentGloss and return handoff instructions.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file": { "type": "string", "description": "Path to the Markdown document to review." },
                    "sidecar": { "type": "string", "description": "Optional custom sidecar JSON path." }
                },
                "required": ["file"]
            }
        },
        {
            "name": "get_review_status",
            "description": "Inspect the current review round, approval validity, document hash status, and open/stale/resolved item counts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file": { "type": "string", "description": "Path to the Markdown document." },
                    "sidecar": { "type": "string", "description": "Optional custom sidecar JSON path." }
                },
                "required": ["file"]
            }
        },
        {
            "name": "export_review",
            "description": "Export anchored human review comments and suggested edits as a numbered prompt or structured JSON.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file": { "type": "string", "description": "Path to the Markdown document." },
                    "format": { "type": "string", "enum": ["prompt", "json"], "description": "Output format (default: prompt)." },
                    "include_resolved": { "type": "boolean", "description": "Include archived resolved items (default: false)." },
                    "sidecar": { "type": "string", "description": "Optional custom sidecar JSON path." }
                },
                "required": ["file"]
            }
        },
        {
            "name": "resolve_items",
            "description": "Mark addressed review items (e.g. c1, c2) as resolved after updating the document.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file": { "type": "string", "description": "Path to the Markdown document." },
                    "ids": {
                        "type": "array",
                        "items": { "type": "string" },
                        "minItems": 1,
                        "description": "Review item IDs to mark resolved."
                    },
                    "sidecar": { "type": "string", "description": "Optional custom sidecar JSON path." }
                },
                "required": ["file", "ids"]
            }
        },
        {
            "name": "wait_for_signoff",
            "description": "Block until the human signs off on the review in the terminal TUI or VS Code extension, then return the resulting prompt.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file": { "type": "string", "description": "Path to the Markdown document." },
                    "timeout_secs": { "type": "integer", "minimum": 0, "description": "Maximum seconds to wait (default: 1800, 0 = no timeout)." },
                    "interval_ms": { "type": "integer", "minimum": 50, "description": "Polling interval in milliseconds (default: 500)." },
                    "sidecar": { "type": "string", "description": "Optional custom sidecar JSON path." }
                },
                "required": ["file"]
            }
        },
        {
            "name": "prepare_diff_review",
            "description": "Generate a reviewable Markdown diff artifact from local git changes and mark it requested for human code review.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "cwd": { "type": "string", "description": "Repository directory (default: current directory)." },
                    "target": { "type": "string", "description": "Optional git diff target/range (e.g. HEAD~1, main...HEAD)." },
                    "staged": { "type": "boolean", "description": "Diff only staged changes (default: false)." },
                    "out": { "type": "string", "description": "Optional output Markdown path." }
                }
            }
        }
    ])
}

fn call_tool(name: &str, args: &Value) -> Value {
    let result = match name {
        "request_review" => tool_request_review(args),
        "get_review_status" => tool_get_review_status(args),
        "export_review" => tool_export_review(args),
        "resolve_items" => tool_resolve_items(args),
        "wait_for_signoff" => tool_wait_for_signoff(args),
        "prepare_diff_review" => tool_prepare_diff_review(args),
        _ => Err(anyhow::anyhow!("unknown tool: {name}")),
    };
    match result {
        Ok(text) => tool_ok(text),
        Err(error) => tool_err(format!("{error}")),
    }
}

fn tool_prepare_diff_review(args: &Value) -> anyhow::Result<String> {
    let cwd = args
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let target = args
        .get("target")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(String::from);
    let staged = args.get("staged").and_then(Value::as_bool).unwrap_or(false);
    let out = args
        .get("out")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);

    let artifact = crate::diff::prepare_diff_review(&crate::diff::DiffOptions {
        cwd,
        target,
        staged,
        out,
    })?;
    let payload = json!({
        "has_changes": artifact.has_changes,
        "file": artifact.path.display().to_string(),
        "scope": artifact.scope,
        "branch": artifact.branch,
        "files": artifact.files,
        "human_command": format!("agloss review {}", agent::display_path(&artifact.path)),
    });
    Ok(serde_json::to_string_pretty(&payload)?)
}

fn required_file(args: &Value) -> anyhow::Result<PathBuf> {
    let file = args
        .get("file")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| anyhow::anyhow!("missing required argument: file"))?;
    Ok(PathBuf::from(file))
}

fn optional_sidecar(args: &Value) -> Option<PathBuf> {
    args.get("sidecar")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
}

fn resolved_sidecar(file: &Path, override_path: Option<&PathBuf>) -> PathBuf {
    override_path.cloned().unwrap_or_else(|| sidecar_path(file))
}

fn tool_request_review(args: &Value) -> anyhow::Result<String> {
    let file = required_file(args)?;
    let sidecar_override = optional_sidecar(args);
    let document = Document::load(&file)?;
    let sidecar = resolved_sidecar(&file, sidecar_override.as_ref());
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

    let sidecar_flag = sidecar_override
        .as_ref()
        .map(|p| format!(" --sidecar {}", agent::display_path(p)))
        .unwrap_or_default();
    let file_display = agent::display_path(&file);
    let payload = json!({
        "file": file.display().to_string(),
        "sidecar": sidecar.display().to_string(),
        "round": store.round,
        "status": status_label(&store),
        "open": store.open_count(),
        "stale": store.stale_count(),
        "human_command": format!("agloss review {file_display}{sidecar_flag}"),
        "vscode_hint": "Open the file in VS Code and run 'Agent Gloss: Open Review'."
    });
    Ok(serde_json::to_string_pretty(&payload)?)
}

fn tool_get_review_status(args: &Value) -> anyhow::Result<String> {
    let file = required_file(args)?;
    let sidecar_override = optional_sidecar(args);
    let document = Document::load(&file)?;
    let sidecar = resolved_sidecar(&file, sidecar_override.as_ref());
    let store = if sidecar.exists() {
        ReviewStore::load(&sidecar)?
    } else {
        ReviewStore::new(file.display().to_string(), document.hash.clone())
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
    let payload = json!({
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
    Ok(serde_json::to_string_pretty(&payload)?)
}

fn tool_export_review(args: &Value) -> anyhow::Result<String> {
    let file = required_file(args)?;
    let sidecar_override = optional_sidecar(args);
    let format = args
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or("prompt");
    let include_resolved = args
        .get("include_resolved")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let document = Document::load(&file)?;
    let sidecar = resolved_sidecar(&file, sidecar_override.as_ref());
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

    match format {
        "prompt" => Ok(export_prompt(
            &view,
            include_resolved,
            sidecar_override.as_deref(),
        )),
        "json" => Ok(serde_json::to_string_pretty(&export_json(
            &view,
            include_resolved,
        ))?),
        other => anyhow::bail!("unsupported export format: {other} (expected 'prompt' or 'json')"),
    }
}

fn tool_resolve_items(args: &Value) -> anyhow::Result<String> {
    let file = required_file(args)?;
    let sidecar_override = optional_sidecar(args);
    let ids: Vec<String> = args
        .get("ids")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow::anyhow!("missing required argument: ids"))?
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    if ids.is_empty() {
        anyhow::bail!("ids must contain at least one item ID");
    }

    let document = Document::load(&file)?;
    let sidecar = resolved_sidecar(&file, sidecar_override.as_ref());
    if !sidecar.exists() {
        anyhow::bail!("no review state at {}", sidecar.display());
    }
    let _lock = StoreLock::acquire(&sidecar)?;
    let mut store = ReviewStore::load(&sidecar)?;
    store.start_round_if_changed(&document);
    for id in &ids {
        store.resolve(id)?;
    }
    store.save(&sidecar)?;
    Ok(format!("Resolved: {}", ids.join(" ")))
}

fn tool_wait_for_signoff(args: &Value) -> anyhow::Result<String> {
    let file = required_file(args)?;
    let sidecar_override = optional_sidecar(args);
    let timeout_secs = args
        .get("timeout_secs")
        .and_then(Value::as_u64)
        .unwrap_or(1800);
    let interval_ms = args
        .get("interval_ms")
        .and_then(Value::as_u64)
        .unwrap_or(500)
        .max(50);

    let start = Instant::now();
    let timeout = Duration::from_secs(timeout_secs);
    let interval = Duration::from_millis(interval_ms);
    let sidecar = resolved_sidecar(&file, sidecar_override.as_ref());

    loop {
        let document = Document::load(&file)?;
        if sidecar.exists() {
            let store = ReviewStore::load(&sidecar)?;
            if store.last_signoff.is_some() && store.doc_hash == document.hash {
                return Ok(export_prompt(&store, false, sidecar_override.as_deref()));
            }
        }
        if timeout_secs > 0 && start.elapsed() >= timeout {
            anyhow::bail!("review wait timed out after {timeout_secs}s");
        }
        std::thread::sleep(interval);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_negotiates_supported_protocol_version() {
        let req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2025-03-26" }
        })
        .to_string();
        let resp = handle_line(&req).unwrap();
        assert_eq!(resp["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(resp["result"]["serverInfo"]["name"], "agentgloss");
    }

    #[test]
    fn notifications_return_no_response() {
        let notif = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string();
        assert!(handle_line(&notif).is_none());
    }

    #[test]
    fn parse_error_returns_32700() {
        let resp = handle_line("{invalid").unwrap();
        assert_eq!(resp["error"]["code"], -32700);
    }
}
