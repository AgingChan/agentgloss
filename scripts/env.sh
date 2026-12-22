#!/usr/bin/env bash
# agentgloss build environment. Source this file; do not execute it.
# - Uses conda `rustbuild` when installed (legacy machine without system GCC)
# - Otherwise falls back cleanly to standard system `cc`/`gcc` and rustup/cargo
#
# This file deliberately does not set `set -euo pipefail`: it is sourced into
# interactive shells, and leaving `nounset` enabled breaks prompt hooks such as
# Terax's `[[ -n "$TERAX_BLOCKS" ]]`.

if [ -r "$HOME/anaconda3/etc/profile.d/conda.sh" ]; then
    # shellcheck source=/dev/null
    . "$HOME/anaconda3/etc/profile.d/conda.sh"
    if conda activate rustbuild >/dev/null 2>&1; then
        export CC="${CC:-x86_64-conda-linux-gnu-cc}"
        export CXX="${CXX:-x86_64-conda-linux-gnu-c++}"
        export LD="${LD:-x86_64-conda-linux-gnu-ld}"
        export AR="${AR:-x86_64-conda-linux-gnu-ar}"
        export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER:-x86_64-conda-linux-gnu-cc}"
    fi
fi

for candidate in "$HOME/.cargo/bin" "/opt/cargo/bin"; do
    if [ -d "$candidate" ]; then
        case ":$PATH:" in
            *":$candidate:"*) ;;
            *) export PATH="$candidate:$PATH" ;;
        esac
    fi
done

if ! command -v cargo >/dev/null 2>&1; then
    echo "ERROR: cargo not found on PATH; install Rust via rustup." >&2
    return 1 2>/dev/null || exit 1
fi
