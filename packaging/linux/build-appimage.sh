#!/usr/bin/env bash
# Packages dist/OrbitCalc-x86_64.AppImage from BINARY, or builds the release
# binary first. Usage: build-appimage.sh [BINARY]
# Needs curl, libxkbcommon-x11-0 and, without BINARY, cargo. Pass the binary from
# CI for a release: one built on a newer system needs that newer glibc.
set -euo pipefail

TOOL_VERSION=1.9.1
TOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
RUNTIME_VERSION=20251108
RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

here=$(cd "$(dirname "$0")" && pwd)
binary=${1:+$(readlink -f "$1")}
cd "$here/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fetch() { # URL SHA256 DESTINATION
    curl -fsSL --retry 3 -o "$3" "$1"
    echo "$2  $3" | sha256sum -c -
}
releases=https://github.com/AppImage
fetch "$releases/appimagetool/releases/download/$TOOL_VERSION/appimagetool-x86_64.AppImage" \
    "$TOOL_SHA256" "$work/appimagetool"
fetch "$releases/type2-runtime/releases/download/$RUNTIME_VERSION/runtime-x86_64" \
    "$RUNTIME_SHA256" "$work/runtime"
chmod +x "$work/appimagetool"

if [ -z "$binary" ]; then
    cargo build --release --locked
    binary=target/release/orbitcalc
fi

app=$work/OrbitCalc.AppDir
install -Dm755 "$binary" "$app/usr/bin/orbitcalc"
install -Dm644 LICENSE "$app/usr/share/licenses/orbitcalc/LICENSE"
install -Dm644 NOTICE "$app/usr/share/licenses/orbitcalc/NOTICE"
install -Dm644 THIRD_PARTY_LICENSES.txt "$app/usr/share/licenses/orbitcalc/THIRD_PARTY_LICENSES.txt"
install -Dm644 packaging/third_party/APPIMAGE-RUNTIME.txt \
    "$app/usr/share/licenses/appimage-runtime/NOTICE"
install -Dm644 "$here/orbitcalc.desktop" "$app/usr/share/applications/orbitcalc.desktop"
install -Dm644 "$here/orbitcalc.svg" "$app/usr/share/icons/hicolor/scalable/apps/orbitcalc.svg"
cp "$here/orbitcalc.desktop" "$here/orbitcalc.svg" "$app/"
ln -s orbitcalc.svg "$app/.DirIcon"

# Loaded at run time on X11; bundled only as a fallback for systems without it.
for lib in libxkbcommon.so.0 libxkbcommon-x11.so.0; do
    install -Dm644 "/usr/lib/x86_64-linux-gnu/$lib" "$app/usr/lib/$lib"
done
# Their notices go with them.
for package in libxkbcommon0 libxkbcommon-x11-0; do
    install -Dm644 "/usr/share/doc/$package/copyright" "$app/usr/share/licenses/$package/copyright"
done
cat > "$app/AppRun" <<'RUN'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
# Prefer the system copy: an older one cannot read newer locale files.
if ! PATH="$PATH:/sbin:/usr/sbin" ldconfig -p 2>/dev/null | grep -q 'libxkbcommon-x11\.so\.0'; then
    export LD_LIBRARY_PATH="$here/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
exec "$here/usr/bin/orbitcalc" "$@"
RUN
chmod +x "$app/AppRun"

mkdir -p dist
# Extract-and-run works where FUSE is unavailable, as in CI containers.
ARCH=x86_64 "$work/appimagetool" --appimage-extract-and-run \
    --no-appstream --runtime-file "$work/runtime" "$app" dist/OrbitCalc-x86_64.AppImage
