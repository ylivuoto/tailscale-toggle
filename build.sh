#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

# SHA-256 values from pkgs.tailscale.com and the GitHub release asset metadata.
tailscale_version=1.106.4
appimagetool_version=1.9.1
runtime_version=20251108
tailscale_name="tailscale_${tailscale_version}_amd64"
output=toggle-ts-x86_64.AppImage
source_appdir=toggle-ts.AppDir

bash -n "$source_appdir/AppRun"
bash -n "$source_appdir/usr/bin/toggle-ts-admin"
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

fetch "https://pkgs.tailscale.com/stable/$tailscale_name.tgz" \
    "$work/tailscale.tgz" b2ed0c7b6109669d690ceef57e9112a0fc24f45c5cafacdc2ae999a91d1050f1
fetch "https://github.com/AppImage/appimagetool/releases/download/$appimagetool_version/appimagetool-x86_64.AppImage" \
    "$work/appimagetool.AppImage" ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
fetch "https://github.com/AppImage/type2-runtime/releases/download/$runtime_version/runtime-x86_64" \
    "$work/runtime-x86_64" 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

install -m 755 "$source_appdir/AppRun" "$appdir/AppRun"
install -m 755 "$source_appdir/usr/bin/toggle-ts-admin" "$appdir/usr/bin/toggle-ts-admin"
install -m 644 "$source_appdir/local.toggle_ts.ToggleTs.desktop" "$source_appdir/toggle-ts.svg" "$appdir/"
tar -xzf "$work/tailscale.tgz" -C "$work" \
    "$tailscale_name/tailscale" "$tailscale_name/tailscaled"
install -m 755 "$work/$tailscale_name/tailscale" "$work/$tailscale_name/tailscaled" "$appdir/usr/bin/"

chmod +x "$work/appimagetool.AppImage"
ARCH=x86_64 "$work/appimagetool.AppImage" --runtime-file "$work/runtime-x86_64" \
    "$appdir" "$work/$output"
mv -f -- "$work/$output" "dist/$output"
install -m 644 toggle-ts-admin.conf dist/toggle-ts-admin.conf
printf 'Built dist/%s and dist/toggle-ts-admin.conf\n' "$output"
