use agentgloss::document::Document;
use agentgloss::review::{Anchor, ReviewStore, sidecar_path};
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_agloss")
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn init_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-b", "main"]);
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn greet() -> &'static str {\n    \"hello\"\n}\n",
    )
    .unwrap();
    std::fs::write(dir.path().join("README.md"), "# Demo\n\nInitial readme.\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-m", "Initial commit"]);
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .current_dir(dir)
        .env_remove("TMUX")
        .output()
        .expect("run agloss")
}

#[test]
fn diff_no_tui_generates_structured_markdown_for_working_tree_and_staged() {
    let dir = init_repo();

    // Stage a README edit, leave a src/lib.rs edit unstaged.
    std::fs::write(
        dir.path().join("README.md"),
        "# Demo\n\nUpdated staged readme.\n",
    )
    .unwrap();
    git(dir.path(), &["add", "README.md"]);

    std::fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn greet() -> &'static str {\n    \"hello world\"\n}\n",
    )
    .unwrap();

    // --staged should include README.md only
    let staged = run(dir.path(), &["diff", "--staged", "--no-tui"]);
    assert!(staged.status.success(), "{staged:?}");
    let staged_md = dir.path().join(".agentgloss/diffs/staged.md");
    assert!(staged_md.exists(), "expected staged.md");
    let staged_text = std::fs::read_to_string(&staged_md).unwrap();
    assert!(staged_text.contains("## README.md"), "{staged_text}");
    assert!(!staged_text.contains("## src/lib.rs"), "{staged_text}");
    assert!(staged_text.contains("```diff"), "{staged_text}");
    assert!(staged_text.contains("+Updated staged readme."));

    // Default working tree should include both files
    let wt = run(dir.path(), &["diff", "--no-tui"]);
    assert!(wt.status.success(), "{wt:?}");
    let wt_md = dir.path().join(".agentgloss/diffs/working-tree.md");
    assert!(wt_md.exists());
    assert!(sidecar_path(&wt_md).exists());
    let wt_text = std::fs::read_to_string(&wt_md).unwrap();
    assert!(wt_text.contains("## README.md"), "{wt_text}");
    assert!(wt_text.contains("## src/lib.rs"), "{wt_text}");
    assert!(wt_text.contains("+\"hello world\"") || wt_text.contains("+    \"hello world\""));
}

#[test]
fn diff_supports_commit_range_and_empty_diff() {
    let dir = init_repo();

    // Empty diff exits 0 cleanly without error
    let empty = run(dir.path(), &["diff", "--no-tui"]);
    assert!(empty.status.success(), "{empty:?}");
    let msg = String::from_utf8_lossy(&empty.stdout);
    assert!(msg.to_lowercase().contains("no diff") || msg.to_lowercase().contains("no changes"));

    // Create a second commit and diff against HEAD~1
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn greet() -> &'static str {\n    \"hi\"\n}\n\npub fn bye() -> &'static str {\n    \"bye\"\n}\n",
    )
    .unwrap();
    git(dir.path(), &["add", "src/lib.rs"]);
    git(dir.path(), &["commit", "-m", "Add bye"]);

    let range = run(dir.path(), &["diff", "HEAD~1", "--no-tui"]);
    assert!(range.status.success(), "{range:?}");
    let out_str = String::from_utf8_lossy(&range.stdout);
    assert!(
        out_str.replace('\\', "/").contains(".agentgloss/diffs/"),
        "{out_str}"
    );
    let generated = dir.path().join(".agentgloss/diffs/HEAD-1.md");
    assert!(generated.exists(), "expected {generated:?}");
    let content = std::fs::read_to_string(&generated).unwrap();
    assert!(content.contains("pub fn bye()"));
}

#[test]
fn diff_multi_round_reanchors_code_review_comments_after_fix() {
    let dir = init_repo();
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn greet() -> &'static str {\n    \"hello\"\n}\n\npub fn compute(x: i32) -> i32 {\n    x * 2\n}\n",
    )
    .unwrap();

    let out_file = dir.path().join("code-review.md");
    let r1 = run(
        dir.path(),
        &["diff", "--no-tui", "--out", &out_file.display().to_string()],
    );
    assert!(r1.status.success(), "{r1:?}");

    // Seed a comment on the added compute line and sign off feedback
    let doc = Document::load(&out_file).unwrap();
    let needle = "+pub fn compute(x: i32) -> i32 {";
    let start = doc.source.find(needle).expect("diff line");
    let anchor = Anchor::from_range(&doc, start..start + needle.len()).unwrap();
    let sidecar = sidecar_path(&out_file);
    let mut store = ReviewStore::load(&sidecar).unwrap();
    store.add_comment(anchor, "Guard against integer overflow.");
    store.signoff_feedback();
    store.save(&sidecar).unwrap();

    // Agent adds a helper above `compute` and regenerates the diff
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn greet() -> &'static str {\n    \"hello\"\n}\n\npub fn helper() -> i32 { 1 }\n\npub fn compute(x: i32) -> i32 {\n    x * 2\n}\n",
    )
    .unwrap();
    let r2 = run(
        dir.path(),
        &["diff", "--no-tui", "--out", &out_file.display().to_string()],
    );
    assert!(r2.status.success(), "{r2:?}");

    let store2 = ReviewStore::load(&sidecar).unwrap();
    assert_eq!(store2.round, 2);
    assert_eq!(store2.open_count(), 1);
    assert_eq!(store2.stale_count(), 0);
    assert_eq!(
        store2.items[0].anchor.heading_path,
        vec!["Code Review: working-tree", "src/lib.rs"]
    );
}

#[test]
fn mcp_prepare_diff_review_tool_generates_diff_markdown() {
    let dir = init_repo();
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn greet() -> &'static str {\n    \"mcp diff\"\n}\n",
    )
    .unwrap();

    let mut child = Command::new(bin())
        .arg("mcp")
        .current_dir(dir.path())
        .env_remove("TMUX")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn agloss mcp");

    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "prepare_diff_review",
            "arguments": {
                "cwd": dir.path().display().to_string()
            }
        }
    })
    .to_string();
    {
        let mut stdin = child.stdin.take().unwrap();
        writeln!(stdin, "{req}").unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let resp: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(resp["result"]["isError"], json!(false));
    let payload: Value =
        serde_json::from_str(resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(payload["has_changes"], json!(true));
    assert_eq!(payload["files"][0]["path"], "src/lib.rs");
    assert!(Path::new(payload["file"].as_str().unwrap()).exists());
}
