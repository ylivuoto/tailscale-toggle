#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

tmp=$(mktemp -d)
trap 'chmod -R u+w "$tmp" 2>/dev/null || true; rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/home" "$tmp/data"
cat > "$tmp/bin/tailscale" <<'EOF'
#!/bin/sh
printf '%s\n' "$*"
EOF
cat > "$tmp/bin/tailscaled" <<'EOF'
#!/bin/sh
exit 0
EOF
chmod 500 "$tmp/bin/tailscale" "$tmp/bin/tailscaled"
chmod 500 "$tmp/bin"

output=$(
    HOME="$tmp/home" \
    XDG_DATA_HOME="$tmp/data" \
    TOGGLE_TS_TAILSCALE_BIN_DIR="$tmp/bin" \
    toggle-ts.AppDir/AppRun --tailscale status
)
expected="--socket=$tmp/data/ts-vpn/tailscaled.sock status"
if [ "$output" != "$expected" ]; then
    printf 'Unexpected tailscale command:\n%s\n' "$output" >&2
    exit 1
fi

if TOGGLE_TS_TAILSCALE_BIN_DIR="$tmp/missing" \
    toggle-ts.AppDir/AppRun --tailscale status > /dev/null 2>&1; then
    echo 'Missing external Tailscale directory was accepted.' >&2
    exit 1
fi
