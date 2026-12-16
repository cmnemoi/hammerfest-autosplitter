#!/usr/bin/env bash
# Run EternalTwin and LiveSplit for Windows under Wine, in the distrobox of
# distrobox.ini. Called by the `wine:*` tasks of mise, from the host.
#
#     wine_box.sh setup       create the box, and install both programs
#     wine_box.sh etwin       start EternalTwin
#     wine_box.sh livesplit   start LiveSplit
#     wine_box.sh stop        stop every Windows program of the prefix
#
# Both programs share one prefix: a LiveSplit in another prefix would not see
# the processes of the game.
set -euo pipefail

BOX=hammerfest-wine
ROOT="${HAMMERFEST_WINE_HOME:-${XDG_DATA_HOME:-$HOME/.local/share}/hammerfest-wine}"
REPOSITORY="$(cd "$(dirname "$0")/.." && pwd)"

ETWIN_URL="https://gitlab.com/eternaltwin/etwin-app/-/jobs/artifacts/v1.0.0/raw/etwin-windows-64bit.zip?job=release"
ETWIN_SHA256=6b266c0d11a2f6222fdc6174468c5c22c19549cdb77d8ddfe519d2039b76afdf
LIVESPLIT_URL="https://github.com/LiveSplit/LiveSplit/releases/download/1.8.37/LiveSplit_1.8.37.zip"
LIVESPLIT_SHA256=14bc8ef8ded9ef4033fb2f0cb6a152386d393127da18a4de14f096c5347aa991

in_box() {
    distrobox enter "$BOX" -- env WINEPREFIX="$ROOT/prefix" WINEDEBUG="${WINEDEBUG:--all}" "$@"
}

# install_zip <name> <url> <sha256>
install_zip() {
    local target="$ROOT/$1" archive="$ROOT/$1.zip"
    if [[ -d "$target" ]]; then
        echo "$1: already installed"
        return
    fi
    curl -fL --progress-bar -o "$archive" "$2"
    echo "$3  $archive" | sha256sum --check --quiet
    # Unpacked beside its place, then moved: a setup cut in the middle must
    # not look like a finished one.
    rm -rf "$target.partial"
    in_box unzip -q "$archive" -d "$target.partial"
    mv "$target.partial" "$target"
    rm "$archive"
}

windows_path() {
    printf 'Z:%s' "${1//\//\\}"
}

# LiveSplit sends the log of the module to the .NET trace, and drops it unless
# something listens.
log_to_a_file() {
    local config="$ROOT/livesplit/LiveSplit.exe.config"
    grep -q livesplit.log "$config" && return
    sed -i 's|</configuration>|<system.diagnostics><trace autoflush="true"><listeners><add name="file" type="System.Diagnostics.TextWriterTraceListener" initializeData="livesplit.log" /></listeners></trace></system.diagnostics>\n&|' "$config"
}

# Kept when it is already there: LiveSplit saves the changes of the user in it.
write_the_layout() {
    local layout="$ROOT/layout.lsl" template module
    [[ -e "$layout" ]] && return
    template="$(<"$REPOSITORY/scripts/wine_layout.lsl")"
    module="$(windows_path "$REPOSITORY/target/wasm32-unknown-unknown/release/hammerfest_autosplitter.wasm")"
    printf '%s\n' "${template/<ScriptPath>@MODULE@/<ScriptPath>"$module"}" >"$layout"
}

case "${1:-}" in
setup)
    mkdir -p "$ROOT"
    distrobox assemble create --file "$REPOSITORY/distrobox.ini"
    in_box wineboot --init
    in_box wineserver --wait
    install_zip etwin "$ETWIN_URL" "$ETWIN_SHA256"
    install_zip livesplit "$LIVESPLIT_URL" "$LIVESPLIT_SHA256"
    log_to_a_file
    write_the_layout
    ;;
etwin)
    # Electron 11 dies on the standard output Wine makes of a pipe, and the box
    # always gives one: `EINVAL: invalid argument, uv_pipe_open`.
    in_box sh -c 'exec wine "$@" </dev/null >/dev/null 2>&1' sh \
        "$ROOT/etwin/Eternaltwin.exe" "${@:2}"
    ;;
livesplit)
    in_box wine "$ROOT/livesplit/LiveSplit.exe" -l "$(windows_path "$ROOT/layout.lsl")" "${@:2}"
    ;;
stop)
    in_box wineserver --kill
    ;;
*)
    sed -n '5,8s/^# *//p' "$0" >&2
    exit 2
    ;;
esac
