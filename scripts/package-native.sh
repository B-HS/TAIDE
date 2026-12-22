#!/bin/bash
set -euo pipefail
shopt -s dotglob

REPO_ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
ROOT_MANIFEST_PATH="$REPO_ROOT/Cargo.toml"
NATIVE_APP_DIR="$REPO_ROOT/native/taide-native-app"
NATIVE_MANIFEST_PATH="$NATIVE_APP_DIR/Cargo.toml"
BUNDLE_RESOURCES_DIR="$NATIVE_APP_DIR/resources/bundle"
ICON_FILE_NAME=icon.icns
ICON_PATH="$BUNDLE_RESOURCES_DIR/$ICON_FILE_NAME"
ENTITLEMENTS_PATH="$BUNDLE_RESOURCES_DIR/entitlements.plist"
SPIKE_TARGET_DIR="$REPO_ROOT/experiments/native-shell-spike/target"
BUNDLE_PATH="$SPIKE_TARGET_DIR/native-bundle/TAIDE.app"
CONTENTS_DIR="$BUNDLE_PATH/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"
INFO_PLIST_PATH="$CONTENTS_DIR/Info.plist"
TARGET_DIR_FLAG=--target-dir
RELEASE_DIR_NAME=release
APP_BIN_NAME=taide-native-app
CLI_PACKAGE_NAME=taide-cli
CLI_BIN_NAME=taide-cli
PRODUCT_NAME=TAIDE
BUNDLE_EXECUTABLE_NAME=TAIDE
BUNDLE_IDENTIFIER=net.gumyo.taide
MINIMUM_SYSTEM_VERSION=11.0
BUNDLE_EXECUTABLE_PATH="$MACOS_DIR/$BUNDLE_EXECUTABLE_NAME"
CLI_SIDECAR_PATH="$MACOS_DIR/$CLI_BIN_NAME"
EXPECTED_MACOS_ENTRIES="$BUNDLE_EXECUTABLE_NAME"$'\n'"$CLI_BIN_NAME"
EXECUTABLE_MODE=755
NON_SYSTEM_LINKAGE_PATTERN='/opt/homebrew|/usr/local'
HARDENED_RUNTIME_FLAG_PATTERN='flags=0x[0-9a-f]+\(([^)]*[^)[:alnum:]_])?runtime([^)[:alnum:]_][^)]*)?\)'
JIT_ENTITLEMENT=com.apple.security.cs.allow-jit
SIGNING_IDENTITY="${APPLE_SIGNING_IDENTITY:--}"
HTML_HELPER_FLAG=--html-preview-helper
HTML_HELPER_REQUEST_MAGIC=THP1
HTML_HELPER_REPLY_MAGIC=THT1
HTML_HELPER_LENGTH_BYTES=4
HTML_HELPER_SOURCE=taide-preview://localhost/package-smoke/index.html
HTML_HELPER_DOCUMENT='<p>package smoke</p>'
HTML_HELPER_REPLY_PREFIX='<!doctype html>'
CLI_USAGE_EXIT_CODE=1
CLI_USAGE_MARKER='usage: taide'
BYTE_BITS=8
BYTE_MASK=255

step_exit_code() {
    case "$1" in
        arguments) echo 2 ;;
        preflight) echo 10 ;;
        build-app) echo 11 ;;
        build-cli) echo 12 ;;
        assemble) echo 13 ;;
        sign) echo 14 ;;
        verify-signature) echo 15 ;;
        verify-linkage) echo 16 ;;
        verify-contents) echo 17 ;;
        smoke-run) echo 18 ;;
    esac
}

fail() {
    local step=$1 detail=$2
    echo "package-native: $step failed: $detail" >&2
    exit "$(step_exit_code "$step")"
}

capture() {
    CAPTURED_EXIT_CODE=0
    "$@" >"$CAPTURED_STDOUT" 2>"$CAPTURED_STDERR" || CAPTURED_EXIT_CODE=$?
}

capture_success() {
    local step=$1
    shift
    capture "$@"
    [ "$CAPTURED_EXIT_CODE" -eq 0 ] || fail "$step" "$* exited with code $CAPTURED_EXIT_CODE"$'\n'"$(<"$CAPTURED_STDERR")"
}

parse_target_dir() {
    if [ $# -eq 0 ]; then
        TARGET_DIR=$SPIKE_TARGET_DIR
        return
    fi
    if [ $# -ne 2 ] || [ "$1" != "$TARGET_DIR_FLAG" ] || [[ "$2" != /* ]]; then
        fail arguments "usage: bash scripts/package-native.sh [$TARGET_DIR_FLAG <absolute cargo target dir>]"
    fi
    TARGET_DIR=$2
}

read_bundle_version() {
    awk -F'"' '/^\[/ { is_package = /^\[package\]/ } is_package && /^version[ \t]*=/ { print $2; exit }' "$NATIVE_MANIFEST_PATH"
}

cargo_build() {
    local step=$1 manifest_path=$2 exit_code=0
    shift 2
    local command=(cargo build --release --manifest-path "$manifest_path" "$@" --locked --offline --target-dir "$TARGET_DIR")
    "${command[@]}" || exit_code=$?
    [ "$exit_code" -eq 0 ] || fail "$step" "${command[*]} exited with code $exit_code"
}

create_info_plist() {
    local version=$1
    cat <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>English</string>
    <key>CFBundleDisplayName</key>
    <string>$PRODUCT_NAME</string>
    <key>CFBundleExecutable</key>
    <string>$BUNDLE_EXECUTABLE_NAME</string>
    <key>CFBundleIconFile</key>
    <string>$ICON_FILE_NAME</string>
    <key>CFBundleIdentifier</key>
    <string>$BUNDLE_IDENTIFIER</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>$PRODUCT_NAME</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>CSResourcesFileMapped</key>
    <true/>
    <key>LSMinimumSystemVersion</key>
    <string>$MINIMUM_SYSTEM_VERSION</string>
    <key>LSRequiresCarbon</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST
}

assemble_bundle() {
    local release_dir=$1 version=$2
    rm -rf "$BUNDLE_PATH" &&
        mkdir -p "$MACOS_DIR" "$RESOURCES_DIR" &&
        cp "$release_dir/$APP_BIN_NAME" "$BUNDLE_EXECUTABLE_PATH" &&
        cp "$release_dir/$CLI_BIN_NAME" "$CLI_SIDECAR_PATH" &&
        chmod "$EXECUTABLE_MODE" "$BUNDLE_EXECUTABLE_PATH" "$CLI_SIDECAR_PATH" &&
        cp "$ICON_PATH" "$RESOURCES_DIR/$ICON_FILE_NAME" &&
        create_info_plist "$version" >"$INFO_PLIST_PATH"
}

write_uint32_le() {
    local value=$1 index
    for ((index = 0; index < HTML_HELPER_LENGTH_BYTES; index++)); do
        printf "\\x$(printf '%02x' $(((value >> (index * BYTE_BITS)) & BYTE_MASK)))"
    done
}

create_helper_request() {
    printf '%s' "$HTML_HELPER_REQUEST_MAGIC"
    write_uint32_le "${#HTML_HELPER_SOURCE}"
    write_uint32_le "${#HTML_HELPER_DOCUMENT}"
    printf '%s' "$HTML_HELPER_SOURCE" "$HTML_HELPER_DOCUMENT"
}

create_expected_reply_start() {
    local reply_bytes=$1
    printf '%s' "$HTML_HELPER_REPLY_MAGIC"
    write_uint32_le $((reply_bytes - ${#HTML_HELPER_REPLY_MAGIC} - HTML_HELPER_LENGTH_BYTES))
    printf '%s' "$HTML_HELPER_REPLY_PREFIX"
}

is_helper_reply_valid() {
    local reply_path=$1 expected_path="$WORK_DIR/expected-reply-start"
    create_expected_reply_start "$(wc -c <"$reply_path")" >"$expected_path"
    head -c "$(wc -c <"$expected_path" | tr -d ' ')" "$reply_path" | cmp -s - "$expected_path"
}

parse_target_dir "$@"
[ "$(uname -s)" = Darwin ] || fail preflight "macOS is required, found $(uname -s)"
VERSION=$(read_bundle_version 2>&1) || fail preflight "$VERSION"
[ -n "$VERSION" ] || fail preflight "no [package] version in $NATIVE_MANIFEST_PATH"
WORK_DIR=$(mktemp -d) || fail preflight "no temporary directory"
trap 'rm -rf "$WORK_DIR"' EXIT
CAPTURED_STDOUT="$WORK_DIR/stdout"
CAPTURED_STDERR="$WORK_DIR/stderr"
cd "$REPO_ROOT"

cargo_build build-app "$NATIVE_MANIFEST_PATH" --bin "$APP_BIN_NAME"
cargo_build build-cli "$ROOT_MANIFEST_PATH" -p "$CLI_PACKAGE_NAME"

capture assemble_bundle "$TARGET_DIR/$RELEASE_DIR_NAME" "$VERSION"
[ "$CAPTURED_EXIT_CODE" -eq 0 ] || fail assemble "$(<"$CAPTURED_STDERR")"
capture_success assemble plutil -lint "$INFO_PLIST_PATH"

capture_success sign codesign --force --sign "$SIGNING_IDENTITY" --options runtime "$CLI_SIDECAR_PATH"
capture_success sign codesign --force --sign "$SIGNING_IDENTITY" --options runtime --entitlements "$ENTITLEMENTS_PATH" "$BUNDLE_PATH"

capture_success verify-signature codesign --verify --deep --strict --verbose=2 "$BUNDLE_PATH"
for signed in "$BUNDLE_PATH" "$CLI_SIDECAR_PATH"; do
    capture_success verify-signature codesign --display --verbose=2 "$signed"
    details=$(<"$CAPTURED_STDERR")
    [[ "$details" =~ $HARDENED_RUNTIME_FLAG_PATTERN ]] || fail verify-signature "$signed is not signed with the hardened runtime"$'\n'"$details"
done
capture_success verify-signature codesign --display --entitlements - --xml "$BUNDLE_PATH"
[[ "$(<"$CAPTURED_STDOUT")" == *"$JIT_ENTITLEMENT"* ]] || fail verify-signature "$BUNDLE_PATH lacks $JIT_ENTITLEMENT"

linked_outside_system=
for executable in "$MACOS_DIR"/*; do
    [ -x "$executable" ] || continue
    capture_success verify-linkage otool -L "$executable"
    [[ "$(<"$CAPTURED_STDOUT")" =~ $NON_SYSTEM_LINKAGE_PATTERN ]] || continue
    linked_outside_system="${linked_outside_system:+$linked_outside_system, }$executable"
done
[ -z "$linked_outside_system" ] || fail verify-linkage "non-system dylib linkage in $linked_outside_system"

macos_entries=$(LC_ALL=C ls -A "$MACOS_DIR")
if [ "$macos_entries" != "$EXPECTED_MACOS_ENTRIES" ]; then
    fail verify-contents "Contents/MacOS holds ${macos_entries//$'\n'/, }, expected ${EXPECTED_MACOS_ENTRIES//$'\n'/, }"
fi
[ -e "$RESOURCES_DIR/$ICON_FILE_NAME" ] || fail verify-contents "Contents/Resources lacks $ICON_FILE_NAME"

create_helper_request >"$WORK_DIR/helper-request"
capture "$BUNDLE_EXECUTABLE_PATH" "$HTML_HELPER_FLAG" <"$WORK_DIR/helper-request"
if [ "$CAPTURED_EXIT_CODE" -ne 0 ] || ! is_helper_reply_valid "$CAPTURED_STDOUT"; then
    fail smoke-run "$BUNDLE_EXECUTABLE_NAME $HTML_HELPER_FLAG exited with code $CAPTURED_EXIT_CODE"$'\n'"$(<"$CAPTURED_STDERR")"
fi
capture "$CLI_SIDECAR_PATH" </dev/null
if [ "$CAPTURED_EXIT_CODE" -ne "$CLI_USAGE_EXIT_CODE" ] || [[ "$(<"$CAPTURED_STDERR")" != *"$CLI_USAGE_MARKER"* ]]; then
    fail smoke-run "$CLI_BIN_NAME without arguments exited with code $CAPTURED_EXIT_CODE"$'\n'"$(<"$CAPTURED_STDERR")"
fi

echo "package-native: $BUNDLE_PATH (version $VERSION, signed with $SIGNING_IDENTITY, verified)"
