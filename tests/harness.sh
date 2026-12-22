#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$root"

# 1. Portable env.sh check
bash -c '. ./scripts/env.sh && command -v cargo >/dev/null'

# 2. Shell syntax across all harness and test scripts
bash -n init.sh scripts/env.sh harness/*.sh
sh -n install.sh tests/*.sh

# 3. tdd-check passes on a valid spec-backed task and fails on an unknown task
bash harness/tdd-check.sh MDREVIEW-14 >/dev/null
if bash harness/tdd-check.sh NONEXISTENT-999 >/dev/null 2>&1; then
    echo "expected tdd-check to fail for unknown task" >&2
    exit 1
fi

# 4. Every task in state/tasks.json points to an existing spec
python3 - <<'PY'
import json, os, sys
with open('state/tasks.json') as f:
    tasks = json.load(f).get('tasks', [])
for t in tasks:
    if not os.path.isfile(t['spec']):
        print(f"missing spec: {t['id']} -> {t['spec']}", file=sys.stderr)
        sys.exit(1)
PY

echo "harness tests passed"
