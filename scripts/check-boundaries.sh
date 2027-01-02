#!/bin/sh
# Fails when a crate depends, directly or not, on something its layer must not use, or when a release
# build would contain test fakes.
# The layers are described in docs/architecture.md#cargo-workspace.
set -eu

cd "$(dirname "$0")/.."
WORKSPACE_ROOT=$(pwd -P)
export WORKSPACE_ROOT

# Every member, feature and target, so a dependency this machine would not build still counts.
tree() {
    cargo tree --locked --workspace --all-features --target all \
        --edges "$1" --color never --prefix depth --format ' {p}'
}
# A crate's own dev-dependencies count against it, but those of a member it depends on do not.
linked=$(tree normal,build)
all=$(tree normal,build,dev)
failed=0

# forbid <crate> <group>...: groups are defined in group_of below.
forbid() {
    crate=$1
    shift
    printf '%s\n' "$linked" "--- all" "$all" | awk -v crate="$crate" -v groups="$*" '
        function group_of(package, name) {
            name = package
            sub(/ .*/, "", name)
            # Some Rune crates have other names, so match its repository too. Forks and local
            # checkouts are caught by name.
            if (name ~ /^rune(-|$)/) return "rune"
            if (tolower(package) ~ /\([^\/ ][^ ]*[\/@.]github\.com[:\/]anomalyco\/rune(\.git)?\/?[?#)]/) return "rune"
            if (name == "dwight-os") return "dwight-os"
            if (index(package, "(" ENVIRON["WORKSPACE_ROOT"] "/plugins/")) return "plugins"
            return ""
        }
        BEGIN {
            count = split(groups, list, " ")
            for (i = 1; i <= count; i++) forbidden[list[i]] = 1
            graph = "linked"
        }
        /^--- all$/ { graph = "all" }
        # Lines look like "2 name v1.0.0 (source)". Cargo marks a repeated package with (*) and
        # omits its dependencies, which were listed the first time.
        /^[0-9]+ / {
            depth = $1 + 0
            package = $0
            sub(/^[0-9]+ /, "", package)
            sub(/ \(\*\)$/, "", package)
            path[depth] = package
            if (depth == 0) {
                member[package] = 1
                if (index(package, crate " ") == 1) start = package
            } else {
                parent = path[depth - 1]
                children[graph, parent, ++child_count[graph, parent]] = package
            }
        }
        END {
            if (start == "") {
                print "error: " crate " is not in the workspace, so its boundary was not checked"
                exit 1
            }
            queue[1] = start
            route[start] = crate
            for (head = tail = 1; head <= tail; head++) {
                package = queue[head]
                from = (package in member && package != start) ? "linked" : "all"
                for (i = 1; i <= child_count[from, package]; i++) {
                    child = children[from, package, i]
                    if (child in route) continue
                    name = child
                    sub(/ .*/, "", name)
                    route[child] = route[package] " -> " name
                    if (group_of(child) in forbidden) {
                        print "error: " crate " must not depend on " child
                        print "  through " route[child]
                        status = 1
                    } else {
                        queue[++tail] = child
                    }
                }
            }
            exit status
        }' >&2 || failed=1
}

forbid dwight-core rune dwight-os plugins
forbid dwight-sdk rune dwight-os plugins
forbid dwight-app-launcher rune dwight-os plugins

# Without dev-dependencies and optional features, this is how every crate resolves in a release build,
# including features that one crate turns on for another.
released=$(cargo tree --locked --workspace --target all --edges normal,build --color never \
    --prefix none --format '{f}|{p}')
if ! printf '%s\n' "$released" | grep -q '|dwight-sdk '; then
    echo "error: dwight-sdk is missing, so its features were not checked" >&2
    failed=1
elif printf '%s\n' "$released" | grep -Eq '^([^|]*,)?testing(,[^|]*)?\|dwight-sdk '; then
    echo "error: a release build would enable the testing feature of dwight-sdk" >&2
    failed=1
fi

[ "$failed" -eq 0 ] || exit 1
echo "Dependency boundaries hold."
