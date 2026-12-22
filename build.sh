#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

# SHA-256 values from the GitHub release asset metadata.
appimagetool_version=1.9.1
runtime_version=20251108
output=toggle-ts-x86_64.AppImage
source_appdir=toggle-ts.AppDir

bash -n "$source_appdir/AppRun"
tests/apprun_test.sh
mkdir -p dist
work=$(mktemp -d "$PWD/dist/.build.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

fetch() {
    local url=$1 file=$2 sha256=$3
    curl --fail --silent --show-error --location --retry 3 \
        --proto '=https' --proto-redir '=https' --output "$file" "$url"
    printf '%s  %s\n' "$sha256" "$file" | sha256sum --check
}

appdir="$work/$source_appdir"
mkdir -p "$appdir/usr/bin"
if ! pkg-config --exists gtk4 'libadwaita-1 >= 1.4'; then
    echo 'Install pkg-config, libgtk-4-dev and libadwaita-1-dev (>= 1.4).' >&2
    exit 1
fi
cargo build --locked --release --target-dir "$PWD/target"
install -m 755 target/release/toggle-ts "$appdir/usr/bin/toggle-ts"

fetch "https://github.com/AppImage/appimagetool/releases/download/$appimagetool_version/appimagetool-x86_64.AppImage" \
    "$work/appimagetool.AppImage" ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
fetch "https://github.com/AppImage/type2-runtime/releases/download/$runtime_version/runtime-x86_64" \
    "$work/runtime-x86_64" 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

install -m 755 "$source_appdir/AppRun" "$appdir/AppRun"
install -m 644 "$source_appdir/local.toggle_ts.ToggleTs.desktop" "$source_appdir/toggle-ts.svg" "$appdir/"

chmod +x "$work/appimagetool.AppImage"
ARCH=x86_64 "$work/appimagetool.AppImage" --runtime-file "$work/runtime-x86_64" \
    "$appdir" "$work/$output"
mv -f -- "$work/$output" "dist/$output"
install -m 644 toggle-ts-admin.conf dist/toggle-ts-admin.conf
install -m 644 tailscaled.service dist/tailscaled.service
printf 'Built dist/%s, dist/toggle-ts-admin.conf and dist/tailscaled.service\n' "$output"
