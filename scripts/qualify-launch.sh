#!/bin/bash
# Checks real launches on this Mac with disposable apps, prints a table and cleans up after itself.
#
#   scripts/qualify-launch.sh --build-only   builds and lists the apps, launches nothing
#   scripts/qualify-launch.sh --launch       runs the checks. Small windows take focus for a while.
#
# It touches only apps it built in its own new folder, under a bundle ID nothing else uses. Broken.app
# cannot start on purpose. If macOS shows a dialog about it, dismiss it.
set -euo pipefail

mode=${1-}
case $mode in
--build-only | --launch) ;;
*) sed -n '2,8s/^# \{0,1\}//p' "$0" >&2; exit 2 ;;
esac
if [ "$mode" = --launch ]; then
    cat <<'EOF'
This launches disposable test apps on this Mac.
- Small windows will take focus several times. Avoid typing until it finishes.
- macOS may show a dialog about Broken.app. Dismiss it within a minute, or that check fails and the
  dialog stays open after the script ends.
- Test apps may stay in the Apple menu under Recent Items. The script cannot remove them there.
Press Control-C to stop. It cleans up either way.

EOF
fi
cd "$(dirname "$0")/.."
unset RUSTUP_TOOLCHAIN
export CARGO_TARGET_DIR=$PWD/target
lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister

# Set only once it is a new folder of our own, because cleanup deletes, kills and unregisters by it.
work=
created=

# Process IDs of programs inside the work folder, and nothing else.
stub_pids() {
    ps -axo pid=,comm= | awk -v work="$work/" '{ pid = $1; sub(/^ *[0-9]+ /, ""); if (index($0, work) == 1) print pid }'
}

cleanup() {
    status=$?
    trap - EXIT
    trap '' INT TERM HUP
    set +e
    if [ -z "$work" ]; then
        [ -z "$created" ] || rmdir -- "$created"
        exit "$status"
    fi
    failed=
    # First, so that it cannot launch anything more.
    runners=$(jobs -p)
    if [ -n "$runners" ]; then
        kill $runners 2>/dev/null
        wait $runners 2>/dev/null
        # A launch macOS had already accepted may still be starting.
        sleep 2
    fi
    for signal in TERM KILL KILL; do
        pids=$(stub_pids)
        [ -n "$pids" ] || break
        kill -$signal $pids 2>/dev/null
        sleep 1
    done
    if pids=$(stub_pids); then
        [ -z "$pids" ] || failed="$failed a test app is still running;"
    else
        failed="$failed processes could not be checked;"
    fi
    while IFS= read -r -d '' app; do
        "$lsregister" -u "$app" >/dev/null 2>&1
    done < <(find "$work" -type d -name '*.app' -prune -print0)
    rm -rf -- "$work" || failed="$failed files remain in the work folder;"
    rm -rf -- "$HOME/Library/Saved Application State/$bundle_id".*savedState || failed="$failed saved window state remains;"
    if dump=$("$lsregister" -dump 2>/dev/null) && [ -n "$dump" ]; then
        case $dump in
        *"$work"* | *"$bundle_id"*) failed="$failed LaunchServices still lists a test app;" ;;
        esac
    else
        failed="$failed LaunchServices could not be checked;"
    fi
    if [ -n "$failed" ]; then
        echo "error: cleanup is incomplete:$failed" >&2
        [ "$status" -ne 0 ] || status=1
    else
        echo "Cleaned up: no test processes, files or registrations left."
    fi
    exit "$status"
}
bundle_id=dev.dwight.launch-test.none
trap cleanup EXIT
trap 'exit 130' INT TERM HUP
# Writing to a runner that has exited must not end the script.
trap '' PIPE

# The real path, because processes and LaunchServices report that.
created=$(mktemp -d "${TMPDIR:-/tmp}/dwight-launch.XXXXXX") || exit 1
[ -n "$created" ] && [ -d "$created" ] || exit 1
real=$(cd -P -- "$created" && pwd -P) || exit 1
case $real in
*/dwight-launch.??????) work=$real ;;
*) echo "error: unexpected work folder" >&2; exit 1 ;;
esac
roots=$work/roots
bundle_id=dev.dwight.launch-test.${work##*.}
log=$work/log
mkdir "$roots"
touch "$work/.metadata_never_index" "$roots/.dwight-launch-test" "$log"

clang -fobjc-arc -Wall -Werror -framework Cocoa -o "$work/stub" scripts/launch-stub.m
cargo build -q --locked -p dwight-os --example list-apps --example launch-app

# app <path> <ID suffix> [seconds to wait before starting]
app() {
    contents=$work/$1/Contents
    mkdir -p "$contents/MacOS"
    cp "$work/stub" "$contents/MacOS/stub"
    # LSUIElement keeps the apps out of the Dock and its recent apps.
    cat >"$contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>$bundle_id.$2</string>
<key>CFBundleName</key><string>$(basename "$1" .app)</string>
<key>CFBundleExecutable</key><string>stub</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
<key>DwightStubDelay</key><integer>${3-0}</integer>
<key>DwightStubLog</key><string>$log</string>
</dict></plist>
EOF
    codesign --force --sign - "$work/$1" 2>/dev/null
}

app "roots/Applications/Demo Editor.app" editor
app "roots/Home/Applications/Demo Editor.app" editor 3
app roots/Applications/Replaced.app replaced
app replacement/Replaced.app replaced
app roots/Applications/Broken.app broken
# Executable, so it passes Dwight's check, but not a program.
printf 'not a program' >"$roots/Applications/Broken.app/Contents/MacOS/stub"

export DWIGHT_APP_ROOTS=$roots
cargo run -q --locked -p dwight-os --example list-apps | tee "$work/list"
id_of() { awk -F '  ' -v name="$1" -v place="$2" '$3 == name && $4 == place { print $1 }' "$work/list"; }
shared=$(id_of "Demo Editor" /Applications)
home=$(id_of "Demo Editor" "~/Applications")
replaced=$(id_of Replaced /Applications)
broken=$(id_of Broken /Applications)
[ -n "$shared" ] && [ -n "$home" ] && [ -n "$replaced" ] && [ -n "$broken" ] || {
    echo "error: a test app was not listed" >&2
    exit 1
}
if [ "$mode" = --build-only ]; then
    echo "Nothing was launched."
    exit 0
fi

# launch <name> <ID> [command to run between listing and launching]
launch() {
    out=$work/$1.out
    mkfifo "$work/$1.in"
    target/debug/examples/launch-app "$2" <"$work/$1.in" >"$out" 2>&1 &
    runner=$!
    exec 3>"$work/$1.in"
    for _ in $(seq 100); do
        grep -q '^press Enter' "$out" && break
        sleep 0.1
    done
    # Without the prompt, closing the input cancels it and the check fails.
    if grep -q '^press Enter' "$out"; then
        [ -z "${3-}" ] || "$3"
        # It may have exited meanwhile, which also fails the check.
        echo >&3 || true
    fi
    exec 3>&-
    wait "$runner" || true
    # The app logs shortly after macOS reports it.
    sleep 1
    sed "s/^/  [$1] /" "$out"
}
events() { awk -F '\t' -v event="$1" -v app="$roots/$2" '$1 == event && $3 == app' "$log" | wc -l | tr -d ' '; }
says() { grep -q "^$2" "$work/$1.out"; }
swap() {
    rm -rf "$roots/Applications/Replaced.app"
    mv "$work/replacement/Replaced.app" "$roots/Applications/Replaced.app"
}

results=$work/results
check() {
    name=$1
    shift
    verdict=FAIL
    # Logs can arrive late on a busy Mac.
    for _ in $(seq 10); do
        if "$@"; then verdict=pass; break; fi
        sleep 0.5
    done
    printf '%-4s  %s\n' "$verdict" "$name" >>"$results"
}
first="Applications/Demo Editor.app"
second="Home/Applications/Demo Editor.app"
counts() { [ "$(events launched "$first"), $(events launched "$second")" = "$1" ]; }

launch second "$home"
second_only() { says second "completion: Opened" && counts "0, 1"; }
early() {
    ms=$(sed -n 's/^submission: ok after \([0-9]*\) ms$/\1/p' "$work/second.out")
    [ -n "$ms" ] && [ "$ms" -lt 2000 ]
}
check "submission returns before a slow app has started" early
check "the second copy opens and the first does not (0, 1)" second_only

launch first "$shared"
first_too() { says first "completion: Opened" && counts "1, 1"; }
check "the first copy opens while the second is running (1, 1)" first_too

active_before=$(events active "$second")
launch again "$home"
came_forward() { says again "completion: Opened" && counts "1, 1" && [ "$(events active "$second")" -gt "$active_before" ]; }
check "a running copy becomes active without a second launch" came_forward

launch replaced "$replaced" swap
refused() { says replaced "check: Stale" && [ "$(events launched Applications/Replaced.app)" = 0 ]; }
check "an app replaced after selection is refused as stale" refused

echo "  If macOS shows a dialog about Broken.app, dismiss it."
launch broken "$broken"
fails_late() {
    { says broken "completion: Failed" || says broken "submission: Refused"; } &&
        says broken "check: ok" && [ "$(events launched Applications/Broken.app)" = 0 ]
}
check "a bundle that cannot start reports a failure" fails_late

unchanged() { says second "version: unchanged" && says first "version: unchanged" && says again "version: unchanged"; }
check "launching leaves InstallVersion unchanged" unchanged

echo
echo "macOS $(sw_vers -productVersion), $(uname -m)"
cat "$results"
! grep -q '^FAIL' "$results"
