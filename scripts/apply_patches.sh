#!/usr/bin/env bash
# Applies local patches to crates in target/patch/ so [patch.crates-io] in
# Cargo.toml can reference them. Run once before `cargo build`.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"

apply() {
    local crate="$1" version="$2"
    local patch="$REPO_ROOT/patches/${crate}.patch"
    local dst="$REPO_ROOT/target/patch/${crate}-${version}"

    if [ ! -f "$patch" ]; then
        echo "No patch file for $crate, skipping."
        return
    fi

    local src
    src=$(find ~/.cargo/registry/src -name "${crate}-${version}" -type d 2>/dev/null | head -1)
    if [ -z "$src" ]; then
        echo "ERROR: ${crate}-${version} not in cargo registry. Run 'cargo fetch' first." >&2
        exit 1
    fi

    echo "Patching ${crate}-${version}..."
    mkdir -p "$dst"
    cp -r "$src"/. "$dst"
    chmod -R u+w "$dst"
    patch -p1 -d "$dst" < "$patch"
    echo "Done → $dst"
}

apply winit 0.30.13
