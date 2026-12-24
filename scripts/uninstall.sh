#!/bin/bash
# Removes the app, its extensions, and what they changed.
set -euo pipefail
target="$HOME/Applications/Markdown Quick Look.app"
id=io.github.furkansariboga.MarkdownQuickLook
lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister

pkill -x MarkdownQuickLook || true
if [[ -d "$target" ]]; then
    for extension in Preview Thumbnail; do
        pluginkit -r "$target/Contents/PlugIns/$extension.appex" 2>/dev/null || true
    done
    "$lsregister" -u "$target" || true
    rm -rf "$target"
fi
qlmanage -r >/dev/null 2>&1
echo "Markdown Quick Look is removed."
