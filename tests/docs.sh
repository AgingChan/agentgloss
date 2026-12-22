#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
readme="$root/README.md"
changelog="$root/CHANGELOG.md"
design="$root/docs/superpowers/specs/2026-11-20-agentgloss-design.md"

grep -Fq 'Formerly mdreview' "$readme"
grep -Fq 'former name `mdreview`' "$readme"
if grep -Fq 'collides with the existing Python `agentgloss`' "$readme"; then
    echo "README still claims the new name collides" >&2
    exit 1
fi
grep -Fq 'delete the old' "$readme"
grep -Fq 'delete the old' "$changelog"
grep -Fq 'Library/Application Support/agentgloss' "$readme"
grep -Fq 'Library/Application Support/agentgloss' "$root/specs/002-core-cli.md"
grep -Fq 'CARGO_REGISTRY_TOKEN' "$readme"
grep -Fq 'not an ancestor of' "$readme"
grep -Fq '128 library tests' "$design"
grep -Fq '192 Rust tests' "$design"
grep -Fq 'AGENTGLOSS_CELL_SIZE' "$readme"
grep -Fq 'agentgloss.path' "$readme"
grep -Fq 'Open Review' "$readme"
test -f "$root/vscode/package.json"
test -f "$root/vscode/README.md"
test -f "$root/branding/agentgloss-icon.svg"
test -f "$root/branding/agentgloss-icon-square.svg"
test -f "$root/branding/agentgloss-logo-light.svg"
test -f "$root/branding/agentgloss-logo-dark.svg"
test -f "$root/vscode/media/icon.png"
grep -Fq 'branding/agentgloss-logo' "$readme"
grep -Fq 'agentgloss.openReview' "$root/specs/011-vscode-extension.md"
grep -Fq 'agloss bridge' "$root/specs/010-vscode-bridge.md"
grep -Fq 'agentgloss.openReview' "$root/specs/011-vscode-extension.md"
if grep -Fq 'working name collides' "$design"; then
    echo "design doc still uses the old working-name wording" >&2
    exit 1
fi
grep -Fq 'former name' "$design"
if grep -Fq 'not published to the Marketplace' "$readme"; then
    echo "README still claims the VS Code extension is unpublished" >&2
    exit 1
fi
for required in \
    "$root/CONTRIBUTING.md" \
    "$root/SECURITY.md" \
    "$root/install.ps1" \
    "$root/.github/ISSUE_TEMPLATE/bug_report.yml" \
    "$root/.github/ISSUE_TEMPLATE/feature_request.yml" \
    "$root/.github/PULL_REQUEST_TEMPLATE.md" \
    "$root/docs/launch/show-hn.md" \
    "$root/docs/launch/reddit.md" \
    "$root/docs/launch/social-and-cn-blog.md"
do
    test -f "$required" || { echo "missing required file: $required" >&2; exit 1; }
done
grep -Fq 'agloss mcp' "$readme"
grep -Fq 'agloss hook' "$readme"
grep -Fq 'agloss diff' "$readme"
grep -Fq 'agloss check' "$readme"
grep -Fq 'agloss summary' "$readme"
grep -Fq 'install.ps1' "$readme"
echo "docs checks passed"
