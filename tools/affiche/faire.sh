#!/bin/sh
# Refait le logo et la jaquette. D'abord : `cargo run -p sacripants -- --teaser affiche`.
cd "$(dirname "$0")" || exit 1
here=$(cygpath -m "$PWD"); root=$(cygpath -m "$PWD/../..")
chrome="/c/Program Files/Google/Chrome/Application/chrome.exe"
shoot() { "$chrome" --headless=new --disable-gpu --hide-scrollbars --allow-file-access-from-files --virtual-time-budget=4000 --user-data-dir="$(cygpath -m "${TMPDIR:-/tmp}")/affiche-chrome" "$@" 2>/dev/null; }
shoot --force-device-scale-factor=0.6 --default-background-color=00000000 --window-size=2400,900 --screenshot="$root/crates/client/assets/ui/logo.png" "file:///$here/logo.html"
shoot --force-device-scale-factor=1 --window-size=2400,3600 --screenshot="$root/captures/jaquette.png" "file:///$here/jaquette.html"
