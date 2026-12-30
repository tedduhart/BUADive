#!/bin/sh
# Build BUA Dive.app, the zip used by the updater and a disk image.
# EDITION=personal builds Ted's Voice Control instead: Spanish, light window, no self-update.
# SIGN_IDENTITY="Developer ID Application: …" signs for distribution. NOTARY_PROFILE names a
# `notarytool store-credentials` profile. Without them the app is signed for this Mac only.
set -eu
cd "$(dirname "$0")/.."
[ "$(uname -m)" = arm64 ] || { echo "Build on an Apple Silicon Mac" >&2; exit 1; }

if [ "${EDITION:-}" = personal ]; then
    name="Ted's Voice Control" id=com.tedduhart.voicecontrol file=Teds-Voice-Control logo=assets/personal/logo.png features="--features personal"
    microphone="Escucha tus órdenes. Tu voz se procesa en esta Mac."
else
    name="BUA Dive" id=com.buadive.app file=BUA-Dive-macOS-arm64 logo=assets/logo.png features=
    microphone="BUA Dive listens for your spoken commands. Speech is transcribed on this Mac."
fi
# shellcheck disable=SC2086 # empty or two words
cargo build --locked --release -p buadive-app --bin buadive $features
release="${CARGO_TARGET_DIR:-target}/release"
version=$("$release/buadive" --version | cut -d' ' -f2)
stage="$release/macos"
app="$stage/$name.app"
rm -rf "$stage"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$stage/icon.iconset"
cp "$release/buadive" "$app/Contents/MacOS/buadive"

for size in 16 32 128 256 512; do
    sips -z $size $size "$logo" --out "$stage/icon.iconset/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) "$logo" --out "$stage/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$stage/icon.iconset" -o "$app/Contents/Resources/buadive.icns"

sed -e "s/@VERSION@/$version/g" -e "s/@NAME@/$name/g" -e "s/@ID@/$id/g" -e "s/@MICROPHONE@/$microphone/g" scripts/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

# The hardened runtime is required for notarization. The entitlements allow the microphone and
# the voice libraries, which are downloaded after installation.
if [ -n "${SIGN_IDENTITY:-}" ]; then
    codesign --force --timestamp --options runtime --entitlements scripts/entitlements.plist --sign "$SIGN_IDENTITY" "$app"
else
    codesign --force --sign - "$app"
    # macOS ties permissions to the signature, and an ad-hoc one changes with every build.
    cat >&2 <<EOF
warning: SIGN_IDENTITY is not set, so this build is signed ad-hoc.
  macOS may ignore permissions given to an earlier build, even while they look enabled.
  If screenshots fail after installing, quit $name, run this and allow access again:
    tccutil reset ScreenCapture $id
  Set SIGN_IDENTITY to a fixed certificate to keep permissions between builds.
EOF
fi
codesign --verify --strict "$app"

zip="$release/$file.zip"
dmg="$release/$file.dmg"
rm -f "$zip" "$dmg"
if [ -n "${NOTARY_PROFILE:-}" ]; then
    ditto -c -k --keepParent "$app" "$stage/notarize.zip"
    xcrun notarytool submit "$stage/notarize.zip" --keychain-profile "$NOTARY_PROFILE" --wait
    xcrun stapler staple "$app"
fi
ditto -c -k --keepParent "$app" "$zip"
mkdir "$stage/dmg"
ditto "$app" "$stage/dmg/$name.app"
ln -s /Applications "$stage/dmg/Applications"
hdiutil create -quiet -volname "$name" -srcfolder "$stage/dmg" -format UDZO "$dmg"
shasum -a 256 "$zip" "$dmg"
