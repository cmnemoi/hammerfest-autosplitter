#!/usr/bin/env bash
# Open a LiveSplit for Linux that is ready for a game played for points: the
# module built here, its points mode on, and a layout that shows points and no time.
# Called by `mise run livesplit:points`.
#
# It keeps its configuration and its splits in a folder of its own, so the
# LiveSplit One of the user is left alone. `--reset` starts that folder again,
# and forgets the record.
set -euo pipefail

ROOT="${XDG_DATA_HOME:-$HOME/.local/share}/hammerfest-livesplit"
REPOSITORY="$(cd "$(dirname "$0")/.." && pwd)"
MODULE="$REPOSITORY/target/wasm32-unknown-unknown/release/hammerfest_autosplitter.wasm"

URL="https://github.com/AlexKnauth/livesplit-one-druid/releases/download/0.9.1/livesplit-one-0.9.1-x86_64-unknown-linux-gnu.tar.gz"
SHA256=538450da3c191c05777a424a413656d5ddef5a1bf18a131cdd021af33da75628

install_livesplit() {
    [[ -x "$ROOT/LiveSplitOne" ]] && return
    local archive="$ROOT/livesplit-one.tar.gz"
    curl -fL --progress-bar -o "$archive" "$URL"
    echo "$SHA256  $archive" | sha256sum --check --quiet
    tar -xzf "$archive" -C "$ROOT" LiveSplitOne
    rm "$archive"
}

# The levels of a game that takes the level 0 shortcut, and the dimension of
# level 97, which is on the main route.
levels() {
    echo 0
    seq 10 97
    echo 97.0
    seq 99 103
}

segments() {
    local level
    for level in $(levels); do
        echo "<Segment><Name>$level</Name><Icon /><SplitTimes /><BestSegmentTime /><SegmentHistory /></Segment>"
    done
}

# Kept when they are already there: the record lives in them.
write_the_splits() {
    if [[ -e "$ROOT/points.lss" ]]; then
        # The name the category had in the first files.
        sed -i 's|<CategoryName>Points</CategoryName>|<CategoryName>Partie à points</CategoryName>|' "$ROOT/points.lss"
        return
    fi
    cat >"$ROOT/points.lss" <<XML
<?xml version="1.0" encoding="UTF-8"?>
<Run version="1.7.0"><GameIcon /><GameName>Hammerfest</GameName><CategoryName>Partie à points</CategoryName>
<Metadata><Run id="" /><Platform usesEmulator="False" /><Region /><Variables /></Metadata>
<Offset>00:00:00</Offset><AttemptCount>0</AttemptCount><AttemptHistory />
<Segments>
$(segments)
</Segments>
<AutoSplitterSettings><Version>1.0</Version><CustomSettings><Setting id="points_mode" type="bool">True</Setting></CustomSettings></AutoSplitterSettings>
</Run>
XML
}

# LiveSplit One looks for fonts beside its configuration. This one gives its
# colours to the gap, and its size to the score.
install_the_font() {
    mkdir -p "$ROOT/fonts"
    cp "$REPOSITORY/scripts/points_font.ttf" "$ROOT/fonts/hammerfest-points.ttf"
}

# LiveSplit One takes the module on its command line by `-a`, and under Linux
# that option never reaches it. So the configuration names it.
write_the_configuration() {
    local config="$ROOT/livesplitone/config.yml"
    [[ -e "$config" ]] && return
    mkdir -p "$ROOT/livesplitone"
    cp "$REPOSITORY/scripts/points_layout.ls1l" "$ROOT/points.ls1l"
    cat >"$config" <<YAML
splits:
  current: "$ROOT/points.lss"
general:
  layout: "$ROOT/points.ls1l"
  timing-method: GameTime
  comparison: null
  auto-splitter: "$MODULE"
log:
  enable: true
  level: INFO
  clear: true
window:
  width: 460.0
  height: 560.0
YAML
}

warn_when_memory_is_closed() {
    local scope=/proc/sys/kernel/yama/ptrace_scope
    [[ -r "$scope" && "$(<"$scope")" != 0 ]] || return 0
    if command -v getcap >/dev/null && [[ "$(getcap "$ROOT/LiveSplitOne")" == *cap_sys_ptrace* ]]; then
        return 0
    fi
    echo "This system does not let LiveSplit read the memory of the game. Allow it, once:" >&2
    echo "    sudo setcap cap_sys_ptrace=ep '$ROOT/LiveSplitOne'" >&2
}

# Without a program for its dialogs, LiveSplit One gives up the save, and says
# nothing.
warn_when_dialogs_are_missing() {
    command -v zenity >/dev/null || command -v kdialog >/dev/null && return
    echo "LiveSplit cannot save without zenity or kdialog. Install one:" >&2
    echo "    sudo apt install zenity" >&2
}

if [[ "${1:-}" == --reset ]]; then
    rm -rf "$ROOT/points.lss" "$ROOT/points.ls1l" "$ROOT/livesplitone"
fi
[[ -e "$MODULE" ]] || { echo "No module: run \`mise run build\` first." >&2; exit 1; }
mkdir -p "$ROOT"
install_livesplit
write_the_splits
install_the_font
write_the_configuration
warn_when_memory_is_closed
warn_when_dialogs_are_missing

echo "Splits: $ROOT/points.lss"
echo "Log:    $ROOT/livesplitone/log.txt"
# X11, even under Wayland: GNOME moves the window correctly only there.
exec env XDG_DATA_HOME="$ROOT" GDK_BACKEND=x11 WAYLAND_DISPLAY= "$ROOT/LiveSplitOne"
