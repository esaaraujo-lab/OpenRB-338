#!/usr/bin/env sh
# The QC gates (memory/qc.md): the standard set, in order, stopping at the first red.
# Usage: scripts/qc.sh [--ui]   (--ui adds the native orb-ui suite; needs the alsa recipe)
# Writes docs/status.json for the dashboard and prints one line per gate.
set -e
cd "$(dirname "$0")/.."

ems() { printf '{"gate":"%s","ok":%s,"at":"%s"}' "$1" "$2" "$(date -u +%FT%TZ)"; }
OUT="["
N=0

gate() {
    name=$1; shift
    printf 'gate %-12s ' "$name"
    if "$@" >/tmp/qc_$name.log 2>&1; then
        printf 'ok\n'
        o=true
    else
        printf 'RED (tail: /tmp/qc_%s.log)\n' "$name"
        tail -5 "/tmp/qc_$name.log"
        o=false
    fi
    [ "$N" -gt 0 ] && OUT="$OUT,"
    OUT="$OUT$(ems "$name" "$o")"
    N=$((N + 1))
    [ "$o" = true ] || exit 1
}

# the standard set; each gate's full output stays in /tmp/qc_<gate>.log
gate fmt cargo fmt --all --check
gate clippy_wasm cargo clippy --target wasm32-unknown-unknown -p orb-web --all-targets -- -D warnings
gate engine cargo test -p orb-engine

if [ "${1:-}" = "--ui" ]; then
    gate ui cargo test -p orb-ui
fi

OUT="$OUT]"
printf '%s\n' "$OUT" > docs/status.json
printf 'wrote docs/status.json (%d gates)\n' "$N"
