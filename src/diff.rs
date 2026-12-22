//! Local Git diff code review preparation (zero network, reuses ReviewStore).

use crate::document::Document;
use crate::review::{ReviewStore, StoreLock, sidecar_path};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct DiffOptions {
    pub cwd: PathBuf,
    pub target: Option<String>,
    pub staged: bool,
    pub out: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiffFileSummary {
    pub path: String,
    pub additions: usize,
    pub deletions: usize,
}

#[derive(Debug, Clone)]
pub struct DiffArtifact {
    pub path: PathBuf,
    pub scope: String,
    pub branch: String,
    pub files: Vec<DiffFileSummary>,
    pub has_changes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DiffSection {
    path: String,
    additions: usize,
    deletions: usize,
    body: String,
}

pub fn prepare_diff_review(opts: &DiffOptions) -> anyhow::Result<DiffArtifact> {
    if opts.staged && opts.target.is_some() {
        anyhow::bail!("cannot combine --staged with an explicit diff target");
    }

    let repo_root = git_repo_root(&opts.cwd)?;
    let branch = git_branch(&repo_root);
    let scope = diff_scope(opts);
    let raw_diff = run_git_diff(&repo_root, opts)?;

    let out_path = opts.out.clone().unwrap_or_else(|| {
        repo_root
            .join(".agentgloss")
            .join("diffs")
            .join(format!("{}.md", sanitize_slug(&scope)))
    });

    if raw_diff.trim().is_empty() {
        return Ok(DiffArtifact {
            path: out_path,
            scope,
            branch,
            files: Vec::new(),
            has_changes: false,
        });
    }

    let sections = parse_unified_diff(&raw_diff);
    if sections.is_empty() {
        return Ok(DiffArtifact {
            path: out_path,
            scope,
            branch,
            files: Vec::new(),
            has_changes: false,
        });
    }

    let markdown = render_diff_markdown(&scope, &branch, &sections);
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&out_path, markdown)?;

    let document = Document::load(&out_path)?;
    let sidecar = sidecar_path(&out_path);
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

    let files = sections
        .into_iter()
        .map(|s| DiffFileSummary {
            path: s.path,
            additions: s.additions,
            deletions: s.deletions,
        })
        .collect();

    Ok(DiffArtifact {
        path: out_path,
        scope,
        branch,
        files,
        has_changes: true,
    })
}

fn diff_scope(opts: &DiffOptions) -> String {
    if opts.staged {
        "staged".to_string()
    } else if let Some(target) = &opts.target {
        target.clone()
    } else {
        "working-tree".to_string()
    }
}

fn sanitize_slug(scope: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in scope.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "diff".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

fn git_repo_root(cwd: &Path) -> anyhow::Result<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(cwd)
        .output()
        .map_err(|error| anyhow::anyhow!("failed to run git: {error}"))?;
    if !output.status.success() {
        anyhow::bail!(
            "not inside a git repository: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&output.stdout).trim(),
    ))
}

fn git_branch(repo_root: &Path) -> String {
    Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(repo_root)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "HEAD".to_string())
}

fn run_git_diff(repo_root: &Path, opts: &DiffOptions) -> anyhow::Result<String> {
    if opts.staged {
        return exec_git_diff(
            repo_root,
            &["diff", "--cached", "--no-color", "--unified=3"],
        );
    }
    if let Some(target) = &opts.target {
        return exec_git_diff(repo_root, &["diff", "--no-color", "--unified=3", target]);
    }
    // Working-tree diff against HEAD captures both staged and unstaged changes.
    let head_ok = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(repo_root)
        .output()
        .is_ok_and(|out| out.status.success());
    if head_ok {
        exec_git_diff(repo_root, &["diff", "HEAD", "--no-color", "--unified=3"])
    } else {
        exec_git_diff(repo_root, &["diff", "--no-color", "--unified=3"])
    }
}

fn exec_git_diff(repo_root: &Path, args: &[&str]) -> anyhow::Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .map_err(|error| anyhow::anyhow!("failed to run git diff: {error}"))?;
    if !output.status.success() {
        anyhow::bail!(
            "git diff failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn parse_unified_diff(raw: &str) -> Vec<DiffSection> {
    let mut sections = Vec::new();
    let mut current_lines: Vec<&str> = Vec::new();

    for line in raw.lines() {
        if line.starts_with("diff --git ") && !current_lines.is_empty() {
            sections.push(build_section(&current_lines));
            current_lines.clear();
        }
        current_lines.push(line);
    }
    if !current_lines.is_empty() {
        sections.push(build_section(&current_lines));
    }
    sections
}

fn build_section(lines: &[&str]) -> DiffSection {
    let mut path = extract_git_header_path(lines.first().copied().unwrap_or_default());
    let mut additions = 0usize;
    let mut deletions = 0usize;
    let mut in_hunk = false;

    for &line in lines {
        if let Some(rest) = line.strip_prefix("+++ b/") {
            path = rest.to_string();
            continue;
        }
        if line.starts_with("@@ ") {
            in_hunk = true;
            continue;
        }
        if in_hunk {
            if line.starts_with('+') && !line.starts_with("+++ ") {
                additions += 1;
            } else if line.starts_with('-') && !line.starts_with("--- ") {
                deletions += 1;
            }
        }
    }

    DiffSection {
        path,
        additions,
        deletions,
        body: lines.join("\n"),
    }
}

fn extract_git_header_path(header: &str) -> String {
    if let Some(rest) = header.strip_prefix("diff --git ")
        && let Some((_, b_side)) = rest.rsplit_once(" b/")
    {
        return b_side.to_string();
    }
    "unknown".to_string()
}

fn fence_for(body: &str) -> String {
    let mut max_run = 2usize;
    let mut run = 0usize;
    for ch in body.chars() {
        if ch == '`' {
            run += 1;
            max_run = max_run.max(run);
        } else {
            run = 0;
        }
    }
    "`".repeat(max_run + 1)
}

fn render_diff_markdown(scope: &str, branch: &str, sections: &[DiffSection]) -> String {
    let total_add: usize = sections.iter().map(|s| s.additions).sum();
    let total_del: usize = sections.iter().map(|s| s.deletions).sum();

    let mut out = String::new();
    out.push_str(&format!("# Code Review: {scope}\n\n"));
    out.push_str(&format!("- Branch: `{branch}`\n"));
    out.push_str(&format!("- Scope: `{scope}`\n"));
    out.push_str(&format!(
        "- Files changed: {} (+{total_add} / -{total_del})\n\n",
        sections.len()
    ));

    out.push_str("| File | Additions | Deletions |\n");
    out.push_str("| --- | ---: | ---: |\n");
    for section in sections {
        out.push_str(&format!(
            "| `{}` | +{} | -{} |\n",
            section.path, section.additions, section.deletions
        ));
    }
    out.push('\n');

    for section in sections {
        out.push_str(&format!("## {}\n\n", section.path));
        let fence = fence_for(&section.body);
        out.push_str(&format!("{fence}diff\n"));
        out.push_str(&section.body);
        if !section.body.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("{fence}\n\n"));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multi_file_unified_diff_and_counts_changes() {
        let raw = "\
diff --git a/src/a.rs b/src/a.rs
index 111..222 100644
--- a/src/a.rs
+++ b/src/a.rs
@@ -1,2 +1,3 @@
 fn a() {}
-let x = 1;
+let x = 2;
+let y = 3;
diff --git a/README.md b/README.md
index 333..444 100644
--- a/README.md
+++ b/README.md
@@ -1 +1 @@
-old
+new
";
        let sections = parse_unified_diff(raw);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].path, "src/a.rs");
        assert_eq!((sections[0].additions, sections[0].deletions), (2, 1));
        assert_eq!(sections[1].path, "README.md");
        assert_eq!((sections[1].additions, sections[1].deletions), (1, 1));
    }

    #[test]
    fn fence_expands_past_embedded_triple_backticks() {
        assert_eq!(fence_for("plain diff"), "```");
        assert_eq!(fence_for("+```rust\n+fn main() {}\n+```"), "````");
    }

    #[test]
    fn slug_sanitizes_git_ranges() {
        assert_eq!(sanitize_slug("working-tree"), "working-tree");
        assert_eq!(sanitize_slug("HEAD~1"), "HEAD-1");
        assert_eq!(sanitize_slug("origin/main...HEAD"), "origin-main-HEAD");
    }
}
