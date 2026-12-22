#!/usr/bin/env bash
# Pre-implementation TDD & Spec-Driven check for a registered task.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
cd "$PROJECT_ROOT"

if [ $# -lt 1 ]; then
    echo "Usage: $0 <TASK-ID>" >&2
    exit 1
fi

TASK_ID="$1" python3 - <<'PY'
import json, os, sys

task_id = os.environ['TASK_ID']
with open('state/tasks.json') as f:
    data = json.load(f)

tasks = {t['id']: t for t in data.get('tasks', [])}
if task_id not in tasks:
    print(f"ERROR: task '{task_id}' not found in state/tasks.json", file=sys.stderr)
    sys.exit(1)

task = tasks[task_id]
spec_path = task.get('spec', '')
if not spec_path or not os.path.isfile(spec_path):
    print(f"ERROR: spec '{spec_path}' missing for {task_id}", file=sys.stderr)
    sys.exit(1)

with open(spec_path) as f:
    spec_text = f.read()

missing = []
for heading in ('## Requirements', '## Tests'):
    if heading not in spec_text:
        missing.append(heading)

if missing:
    print(f"ERROR: spec '{spec_path}' is missing required sections: {', '.join(missing)}", file=sys.stderr)
    sys.exit(1)

unmet = [dep for dep in task.get('depends_on', []) if tasks.get(dep, {}).get('status') != 'done']
print(f"TDD Spec Check: [{task_id}] {task['title']}")
print(f"  Spec:   {spec_path} (Requirements + Tests present)")
print(f"  Status: {task['status']}")
if unmet:
    print(f"  Unmet dependencies: {', '.join(unmet)}")
print("  Required tests:")
for item in task.get('verification', {}).get('tests', []):
    print(f"    - {item}")
PY
