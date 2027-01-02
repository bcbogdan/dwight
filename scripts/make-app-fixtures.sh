#!/bin/sh
# Builds disposable app folders for DWIGHT_APP_ROOTS. Nothing in them can run: the executables are
# empty files without execute permission. Delete the folder when done.
#
# The folder stands in for `/`, and its Home for the home folder:
#   Applications, System/Applications, System/Library/CoreServices/Finder.app, Home/Applications
set -eu

[ $# -eq 1 ] || { echo "usage: $0 <new folder>" >&2; exit 2; }
mkdir -p "$(dirname "$1")"
root=$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")
# macOS registers apps it finds in its own app folders.
case $root in
*/Applications | */Applications/*) echo "error: choose a folder outside Applications" >&2; exit 1 ;;
esac
mkdir "$root"
touch "$root/.metadata_never_index"

# app <path> <bundle ID or empty> <name> [extra plist XML]
app() {
    contents=$root/$1/Contents
    mkdir -p "$contents/MacOS"
    : >"$contents/MacOS/stub"
    id=
    [ -z "$2" ] || id="<key>CFBundleIdentifier</key><string>$2</string>"
    cat >"$contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
$id<key>CFBundleName</key><string>$3</string>
<key>CFBundleExecutable</key><string>stub</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>CFBundleVersion</key><string>1</string>
${4-}
</dict></plist>
EOF
}

app Applications/Terminal.app com.example.terminal Terminal
app Applications/TextEdit.app com.example.textedit TextEdit
app "Applications/Demo Editor.app" com.example.demo-editor "Demo Editor"
app "Home/Applications/Demo Editor.app" com.example.demo-editor "Demo Editor"
app "Applications/Demo Editor copy.app" com.example.demo-editor "Demo Editor"
app "Home/Applications/Café Notes.app" com.example.cafe "Café Notes"
app "System/Applications/Utilities/System Settings.app" com.example.settings "System Settings"
app System/Library/CoreServices/Finder.app com.example.finder Finder
app Applications/Unnamed.app "" Unnamed
app "Home/Applications/Web Apps.localized/Web Demo.app" com.example.web "Web Demo"

app Applications/Agent.app com.example.agent Agent '<key>LSUIElement</key><true/>'
app Applications/Background.app com.example.background Background '<key>LSBackgroundOnly</key><string>1</string>'
app "Applications/Demo Editor.app/Contents/Library/LoginItems/Helper.app" com.example.helper Helper
app Applications/.Hidden.app com.example.hidden Hidden
mkdir -p "$root/Applications/Damaged.app/Contents"
echo "not a property list" >"$root/Applications/Damaged.app/Contents/Info.plist"

app Applications/Localized.app com.example.localized Localized
mkdir -p "$root/Applications/Localized.app/Contents/Resources/de.lproj"
echo '"CFBundleDisplayName" = "Übersetzt";' >"$root/Applications/Localized.app/Contents/Resources/de.lproj/InfoPlist.strings"

# An iOS app as installed on Apple silicon.
app Ios/Phone.app com.example.phone Phone
mkdir -p "$root/Applications/Phone Demo.app/Wrapper/Phone.app"
mv "$root/Ios/Phone.app/Contents/Info.plist" "$root/Applications/Phone Demo.app/Wrapper/Phone.app/"
rm -r "$root/Ios"
ln -s Wrapper/Phone.app "$root/Applications/Phone Demo.app/WrappedBundle"

# Safari is a link into another volume, and package managers link versioned folders.
app System/Cryptexes/App/Safari.app com.example.safari Safari
ln -s ../System/Cryptexes/App/Safari.app "$root/Applications/Safari.app"
app Store/v1/Linked.app com.example.linked Linked
app Store/v2/Linked.app com.example.linked Linked
mkdir "$root/opt"
ln -s ../Store/v1 "$root/opt/linked"
ln -s ../opt/linked/Linked.app "$root/Applications/Linked.app"
app Store/tools/Tool.app com.example.tool Tool
ln -s ../../Store/tools "$root/Home/Applications/Tools"

# Aliases and a cycle that must not add anything.
ln -s TextEdit.app "$root/Applications/A TextEdit alias.app"
ln -s "../../Applications/Terminal.app" "$root/Home/Applications/Terminal.app"
ln -s . "$root/Applications/A loop"
ln -s ../.. "$root/Home/Applications/Everything"
ln -s nowhere.app "$root/Applications/Dangling.app"
echo "$root"
