use agentgloss::document::Document;
use agentgloss::review::{Anchor, ReviewStore, sidecar_path};
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::Duration;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_agloss")
}

fn run_hook(dir: &Path, args: &[&str], payload: &str) -> Output {
    let mut child = Command::new(bin())
        .args(["hook", "claude-plan"])
        .args(args)
        .current_dir(dir)
        .env_remove("TMUX")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn agloss hook");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    child.wait_with_output().expect("hook output")
}

#[test]
fn claude_plan_hook_materializes_plan_and_allows_on_approval() {
    let dir = tempfile::tempdir().unwrap();
    let plan_path = dir.path().join(".agentgloss/plans/sess-approve.md");
    let sidecar = sidecar_path(&plan_path);

    let payload = json!({
        "session_id": "sess-approve",
        "cwd": dir.path().display().to_string(),
        "tool_name": "ExitPlanMode",
        "tool_input": {
            "plan": "# Plan\n\nStep 1: add unit tests.\n"
        }
    })
    .to_string();

    let sidecar_clone = sidecar.clone();
    let plan_clone = plan_path.clone();
    let handle = std::thread::spawn(move || {
        for _ in 0..80 {
            if sidecar_clone.exists() && plan_clone.exists() {
                std::thread::sleep(Duration::from_millis(60));
                if let Ok(mut store) = ReviewStore::load(&sidecar_clone) {
                    store.approve();
                    store.save(&sidecar_clone).unwrap();
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        panic!("plan/sidecar never appeared");
    });

    let output = run_hook(
        dir.path(),
        &["--surface", "wait", "--timeout", "5", "--interval", "50"],
        &payload,
    );
    handle.join().unwrap();

    assert!(
        output.status.success(),
        "hook failed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout).expect("valid JSON decision");
    assert_eq!(
        value["hookSpecificOutput"]["hookEventName"],
        "PermissionRequest"
    );
    assert_eq!(value["hookSpecificOutput"]["decision"]["behavior"], "allow");
}

#[test]
fn claude_plan_hook_denies_with_feedback_and_reanchors_round_two() {
    let dir = tempfile::tempdir().unwrap();
    let plan_path = dir.path().join(".agentgloss/plans/sess-multi.md");
    let sidecar = sidecar_path(&plan_path);

    let round1_payload = json!({
        "session_id": "sess-multi",
        "cwd": dir.path().display().to_string(),
        "tool_name": "ExitPlanMode",
        "tool_input": {
            "plan": "# Migration Plan\n\nKeep the existing schema unchanged.\n\nAdd rollback script.\n"
        }
    })
    .to_string();

    let sidecar_clone = sidecar.clone();
    let plan_clone = plan_path.clone();
    let handle = std::thread::spawn(move || {
        for _ in 0..80 {
            if sidecar_clone.exists() && plan_clone.exists() {
                std::thread::sleep(Duration::from_millis(60));
                if let Ok(document) = Document::load(&plan_clone)
                    && let Ok(mut store) = ReviewStore::load(&sidecar_clone)
                {
                    let start = document.source.find("Add rollback script.").unwrap();
                    let anchor =
                        Anchor::from_range(&document, start..start + "Add rollback script.".len())
                            .unwrap();
                    store.add_comment(anchor, "Specify dry-run flag for rollback.");
                    store.signoff_feedback();
                    store.save(&sidecar_clone).unwrap();
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        panic!("plan/sidecar never appeared");
    });

    let out1 = run_hook(
        dir.path(),
        &["--surface", "wait", "--timeout", "5", "--interval", "50"],
        &round1_payload,
    );
    handle.join().unwrap();

    assert!(out1.status.success());
    let decision1: Value = serde_json::from_slice(&out1.stdout).unwrap();
    assert_eq!(
        decision1["hookSpecificOutput"]["decision"]["behavior"],
        "deny"
    );
    let message = decision1["hookSpecificOutput"]["decision"]["message"]
        .as_str()
        .unwrap();
    assert!(message.contains("Specify dry-run flag for rollback."));
    assert!(message.contains("[c1]"));

    // Round 2: same session_id with revised plan moves the commented line down;
    // the unresolved comment should re-anchor and advance to round 2.
    let round2_payload = json!({
        "session_id": "sess-multi",
        "cwd": dir.path().display().to_string(),
        "tool_name": "ExitPlanMode",
        "tool_input": {
            "plan": "# Migration Plan\n\nOverview note added.\n\nKeep the existing schema unchanged.\n\nAdd rollback script.\n"
        }
    })
    .to_string();

    let sidecar_clone2 = sidecar.clone();
    let handle2 = std::thread::spawn(move || {
        for _ in 0..80 {
            if let Ok(store) = ReviewStore::load(&sidecar_clone2)
                && store.round == 2
                && store.last_signoff.is_none()
            {
                let mut updated = store;
                assert_eq!(
                    updated.open_count(),
                    1,
                    "unresolved comment must carry forward"
                );
                updated.resolve("c1").unwrap();
                updated.approve();
                updated.save(&sidecar_clone2).unwrap();
                return;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        panic!("round 2 never started");
    });

    let out2 = run_hook(
        dir.path(),
        &["--surface", "wait", "--timeout", "5", "--interval", "50"],
        &round2_payload,
    );
    handle2.join().unwrap();
    assert!(out2.status.success());
    let decision2: Value = serde_json::from_slice(&out2.stdout).unwrap();
    assert_eq!(
        decision2["hookSpecificOutput"]["decision"]["behavior"],
        "allow"
    );
}

#[test]
fn claude_plan_hook_times_out_safely_and_passes_through_empty_payload() {
    let dir = tempfile::tempdir().unwrap();
    let payload = json!({
        "session_id": "sess-timeout",
        "cwd": dir.path().display().to_string(),
        "tool_name": "ExitPlanMode",
        "tool_input": { "plan": "# Plan\n\nWaiting...\n" }
    })
    .to_string();
    let out = run_hook(
        dir.path(),
        &["--surface", "wait", "--timeout", "1", "--interval", "50"],
        &payload,
    );
    assert!(out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).trim().is_empty(),
        "timeout must not auto-approve"
    );

    let empty = run_hook(dir.path(), &["--surface", "wait"], r#"{"tool_input":{}}"#);
    assert!(empty.status.success());
    assert!(String::from_utf8_lossy(&empty.stdout).trim().is_empty());
}

#[test]
fn install_claude_hook_is_idempotent_and_preserves_existing_settings() {
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join(".claude");
    std::fs::create_dir_all(&claude_dir).unwrap();
    let settings_path = claude_dir.join("settings.json");
    std::fs::write(
        &settings_path,
        serde_json::to_string_pretty(&json!({
            "permissions": { "allow": ["Read"] },
            "hooks": {
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [{ "type": "command", "command": "echo hi" }] }
                ]
            }
        }))
        .unwrap(),
    )
    .unwrap();

    for _ in 0..2 {
        let out = Command::new(bin())
            .args([
                "install",
                "claude",
                "--hook",
                "--dir",
                &dir.path().display().to_string(),
            ])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }

    let parsed: Value =
        serde_json::from_str(&std::fs::read_to_string(&settings_path).unwrap()).unwrap();
    assert_eq!(parsed["permissions"]["allow"][0], "Read");
    assert_eq!(parsed["hooks"]["PreToolUse"].as_array().unwrap().len(), 1);
    let perm_hooks = parsed["hooks"]["PermissionRequest"].as_array().unwrap();
    assert_eq!(perm_hooks.len(), 1, "must not duplicate hook entry");
    assert_eq!(perm_hooks[0]["matcher"], "ExitPlanMode");
    assert!(
        perm_hooks[0]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .contains("agloss hook claude-plan")
    );
}

#[test]
fn install_skill_writes_standard_agent_skill() {
    let dir = tempfile::tempdir().unwrap();
    for _ in 0..2 {
        let out = Command::new(bin())
            .args([
                "install",
                "skill",
                "--dir",
                &dir.path().display().to_string(),
            ])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    let skill_path = dir.path().join(".agents/skills/agentgloss-review/SKILL.md");
    assert!(skill_path.exists());
    let text = std::fs::read_to_string(&skill_path).unwrap();
    assert!(text.starts_with("---\n"));
    assert!(text.contains("name: agentgloss-review"));
    assert!(text.contains("description:"));
    assert!(text.contains("agloss mcp"));
    assert!(text.contains("agloss review"));
}
