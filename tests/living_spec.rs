use agentgloss::document::Document;
use agentgloss::review::{Anchor, ReviewStore, sidecar_path};
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_agloss")
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .current_dir(dir)
        .env_remove("TMUX")
        .output()
        .expect("run agloss")
}

fn write_file(dir: &Path, name: &str, body: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    path
}

fn approve_file(path: &Path) {
    let doc = Document::load(path).unwrap();
    let sidecar = sidecar_path(path);
    let mut store = ReviewStore::new(path.display().to_string(), doc.hash.clone());
    store.approve();
    store.save(&sidecar).unwrap();
}

#[test]
fn check_passes_only_for_valid_approved_specs() {
    let dir = tempfile::tempdir().unwrap();
    let spec = write_file(dir.path(), "spec.md", "# Spec\n\nInitial version.\n");

    // 1. Missing sidecar -> exit 10
    let out = run(dir.path(), &["check", "spec.md"]);
    assert_eq!(out.status.code(), Some(10), "{out:?}");

    // 2. Requested/pending -> exit 10
    let req = run(dir.path(), &["request", "spec.md"]);
    assert!(req.status.success());
    let out = run(dir.path(), &["check", "spec.md"]);
    assert_eq!(out.status.code(), Some(10));

    // 3. Feedback -> exit 10
    let doc = Document::load(&spec).unwrap();
    let start = doc.source.find("Initial version.").unwrap();
    let anchor = Anchor::from_range(&doc, start..start + "Initial version.".len()).unwrap();
    let sidecar = sidecar_path(&spec);
    let mut store = ReviewStore::load(&sidecar).unwrap();
    let id = store.add_comment(anchor, "Clarify constraints.");
    store.signoff_feedback();
    store.save(&sidecar).unwrap();

    let out = run(dir.path(), &["check", "spec.md", "--json"]);
    assert_eq!(out.status.code(), Some(10));
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["ok"], false);
    assert_eq!(val["results"][0]["status"], "feedback");
    assert_eq!(val["results"][0]["open"], 1);

    // 4. Resolve & approve -> exit 0
    store.resolve(&id).unwrap();
    store.approve();
    store.save(&sidecar).unwrap();

    let out = run(dir.path(), &["check", "spec.md", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["ok"], true);
    assert_eq!(val["results"][0]["approved"], true);
    assert_eq!(val["results"][0]["status"], "approved");

    // 5. Edit document after approval -> invalidated, exit 10
    std::fs::write(&spec, "# Spec\n\nModified after approval.\n").unwrap();
    let out = run(dir.path(), &["check", "spec.md", "--json"]);
    assert_eq!(out.status.code(), Some(10));
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["ok"], false);
    assert_eq!(val["results"][0]["status"], "invalidated");
}

#[test]
fn check_supports_multiple_files_and_rejects_multi_file_sidecar() {
    let dir = tempfile::tempdir().unwrap();
    let a = write_file(dir.path(), "a.md", "# A\n\nBody A.\n");
    let b = write_file(dir.path(), "b.md", "# B\n\nBody B.\n");
    approve_file(&a);
    approve_file(&b);

    let ok = run(dir.path(), &["check", "a.md", "b.md", "--json"]);
    assert_eq!(ok.status.code(), Some(0), "{ok:?}");
    let val: Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(val["ok"], true);
    assert_eq!(val["results"].as_array().unwrap().len(), 2);

    // Modify b.md -> overall check fails with exit 10
    std::fs::write(&b, "# B\n\nBody B changed.\n").unwrap();
    let fail = run(dir.path(), &["check", "a.md", "b.md", "--json"]);
    assert_eq!(fail.status.code(), Some(10));
    let val: Value = serde_json::from_slice(&fail.stdout).unwrap();
    assert_eq!(val["ok"], false);
    assert_eq!(val["results"][0]["approved"], true);
    assert_eq!(val["results"][1]["approved"], false);

    // --sidecar with multiple files -> exit 2
    let bad = run(
        dir.path(),
        &["check", "a.md", "b.md", "--sidecar", "custom.json"],
    );
    assert_eq!(bad.status.code(), Some(2));
}

#[test]
fn check_returns_exit_2_on_corrupt_sidecar_or_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let missing = run(dir.path(), &["check", "missing.md"]);
    assert_eq!(missing.status.code(), Some(2));

    let spec = write_file(dir.path(), "broken.md", "# Broken\n\nHello.\n");
    std::fs::write(sidecar_path(&spec), "{not valid json").unwrap();
    let corrupt = run(dir.path(), &["check", "broken.md"]);
    assert_eq!(corrupt.status.code(), Some(2));
}

#[test]
fn summary_outputs_pr_ready_markdown_and_json() {
    let dir = tempfile::tempdir().unwrap();
    let spec = write_file(dir.path(), "rfc.md", "# RFC\n\nUse static musl builds.\n");
    let doc = Document::load(&spec).unwrap();
    let start = doc.source.find("Use static musl builds.").unwrap();
    let anchor = Anchor::from_range(&doc, start..start + "Use static musl builds.".len()).unwrap();
    let sidecar = sidecar_path(&spec);
    let mut store = ReviewStore::new(spec.display().to_string(), doc.hash.clone());
    let id = store.add_comment(anchor, "Also add ARM64.");
    store.resolve(&id).unwrap();
    store.approve();
    store.save(&sidecar).unwrap();

    let md = run(dir.path(), &["summary", "rfc.md"]);
    assert!(md.status.success(), "{md:?}");
    let text = String::from_utf8_lossy(&md.stdout);
    assert!(text.contains("APPROVED"), "{text}");
    assert!(text.contains(&doc.hash[..12]), "{text}");
    assert!(text.contains("Also add ARM64."), "{text}");

    let json_out = run(dir.path(), &["summary", "rfc.md", "--format", "json"]);
    assert!(json_out.status.success());
    let val: Value = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(val["status"], "approved");
    assert_eq!(val["approved"], true);
    assert_eq!(val["resolved"], 1);
    assert_eq!(val["short_hash"], &doc.hash[..12]);
}
