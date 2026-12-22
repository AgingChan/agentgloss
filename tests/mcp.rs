use agentgloss::document::Document;
use agentgloss::review::{Anchor, ReviewStore, sidecar_path};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_agloss")
}

fn write_spec(dir: &Path) -> std::path::PathBuf {
    let path = dir.join("spec.md");
    std::fs::write(
        &path,
        "# Architecture\n\nLocal-first review engine.\n\nSecond paragraph.\n",
    )
    .unwrap();
    path
}

fn run_mcp_session(dir: &Path, requests: &[&str]) -> Vec<Value> {
    let mut child = Command::new(bin())
        .arg("mcp")
        .current_dir(dir)
        .env_remove("TMUX")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn agloss mcp");

    {
        let mut stdin = child.stdin.take().expect("stdin");
        for line in requests {
            writeln!(stdin, "{line}").unwrap();
        }
    }

    let output = child.wait_with_output().expect("mcp output");
    assert!(
        output.status.success(),
        "mcp exited {:?}: stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            serde_json::from_str::<Value>(line)
                .unwrap_or_else(|err| panic!("invalid JSON line '{line}': {err}"))
        })
        .collect()
}

#[test]
fn mcp_initialize_ping_and_tools_list() {
    let dir = tempfile::tempdir().unwrap();
    let reqs = [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "test-client", "version": "1.0" }
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "ping"
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/list"
        })
        .to_string(),
    ];
    let refs: Vec<&str> = reqs.iter().map(String::as_str).collect();
    let responses = run_mcp_session(dir.path(), &refs);
    assert_eq!(
        responses.len(),
        3,
        "notifications must not produce responses"
    );

    assert_eq!(responses[0]["id"], 1);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(responses[0]["result"]["serverInfo"]["name"], "agentgloss");

    assert_eq!(responses[1]["id"], 2);
    assert_eq!(responses[1]["result"], json!({}));

    assert_eq!(responses[2]["id"], 3);
    let tools = responses[2]["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for required in [
        "request_review",
        "get_review_status",
        "export_review",
        "resolve_items",
        "wait_for_signoff",
    ] {
        assert!(
            names.contains(&required),
            "missing tool {required} in {names:?}"
        );
    }
}

#[test]
fn mcp_full_review_lifecycle() {
    let dir = tempfile::tempdir().unwrap();
    let spec = write_spec(dir.path());
    let file_str = spec.display().to_string();

    // 1. Request review and check status
    let reqs = [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": "request_review",
                "arguments": { "file": file_str }
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "get_review_status",
                "arguments": { "file": file_str }
            }
        })
        .to_string(),
    ];
    let refs: Vec<&str> = reqs.iter().map(String::as_str).collect();
    let responses = run_mcp_session(dir.path(), &refs);
    assert_eq!(responses[0]["result"]["isError"], json!(false));
    assert!(sidecar_path(&spec).exists());

    let status_text = responses[1]["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    let status: Value = serde_json::from_str(status_text).unwrap();
    assert_eq!(status["round"], 1);
    assert_eq!(status["status"], "pending");
    assert_eq!(status["open"], 0);

    // 2. Seed a human comment
    let document = Document::load(&spec).unwrap();
    let start = document.source.find("Local-first review engine.").unwrap();
    let anchor =
        Anchor::from_range(&document, start..start + "Local-first review engine.".len()).unwrap();
    let sidecar = sidecar_path(&spec);
    let mut store = ReviewStore::load(&sidecar).unwrap();
    let id = store.add_comment(anchor, "Mention zero open ports too.");
    store.signoff_feedback();
    store.save(&sidecar).unwrap();

    // 3. Export prompt, export json, resolve, re-check status
    let reqs2 = [
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "export_review",
                "arguments": { "file": file_str, "format": "prompt" }
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "export_review",
                "arguments": { "file": file_str, "format": "json" }
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "resolve_items",
                "arguments": { "file": file_str, "ids": [id] }
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "get_review_status",
                "arguments": { "file": file_str }
            }
        })
        .to_string(),
    ];
    let refs2: Vec<&str> = reqs2.iter().map(String::as_str).collect();
    let responses2 = run_mcp_session(dir.path(), &refs2);

    let prompt = responses2[0]["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(prompt.contains("Mention zero open ports too."));
    assert!(prompt.contains("[c1]"));

    let exported_json: Value = serde_json::from_str(
        responses2[1]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(exported_json["open"], 1);
    assert_eq!(exported_json["items"][0]["id"], "c1");

    assert_eq!(responses2[2]["result"]["isError"], json!(false));

    let after_status: Value = serde_json::from_str(
        responses2[3]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(after_status["open"], 0);
    assert_eq!(after_status["resolved"], 1);
}

#[test]
fn mcp_wait_for_signoff_returns_approval() {
    let dir = tempfile::tempdir().unwrap();
    let spec = write_spec(dir.path());
    let sidecar = sidecar_path(&spec);
    let document = Document::load(&spec).unwrap();
    let mut store = ReviewStore::new(spec.display().to_string(), document.hash.clone());
    store.request();
    store.save(&sidecar).unwrap();

    let mut child = Command::new(bin())
        .arg("mcp")
        .current_dir(dir.path())
        .env_remove("TMUX")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mcp");

    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);

    let req = json!({
        "jsonrpc": "2.0",
        "id": 9,
        "method": "tools/call",
        "params": {
            "name": "wait_for_signoff",
            "arguments": {
                "file": spec.display().to_string(),
                "timeout_secs": 5,
                "interval_ms": 50
            }
        }
    });
    writeln!(stdin, "{req}").unwrap();
    stdin.flush().unwrap();

    let sidecar_clone = sidecar.clone();
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        let mut s = ReviewStore::load(&sidecar_clone).unwrap();
        s.approve();
        s.save(&sidecar_clone).unwrap();
    });

    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    drop(stdin);
    handle.join().unwrap();
    let _ = child.wait();

    let resp: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(resp["id"], 9);
    assert_eq!(resp["result"]["isError"], json!(false));
    let text = resp["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("approved"),
        "unexpected wait response: {text}"
    );
}

#[test]
fn mcp_handles_parse_errors_and_unknown_methods() {
    let dir = tempfile::tempdir().unwrap();
    let unknown_method = json!({
        "jsonrpc": "2.0",
        "id": 10,
        "method": "does/not/exist"
    })
    .to_string();
    let unknown_tool = json!({
        "jsonrpc": "2.0",
        "id": 11,
        "method": "tools/call",
        "params": { "name": "nonexistent_tool", "arguments": {} }
    })
    .to_string();
    let responses = run_mcp_session(dir.path(), &["{not-json", &unknown_method, &unknown_tool]);
    assert_eq!(responses.len(), 3);
    assert_eq!(responses[0]["error"]["code"], -32700);
    assert_eq!(responses[1]["error"]["code"], -32601);
    assert_eq!(responses[2]["result"]["isError"], json!(true));
}
