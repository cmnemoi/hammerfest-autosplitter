#!/usr/bin/env bash
# Make the zip a player installs to play for points in LiveSplit for Windows:
# the component that shows the table, the splits, the layout, and how to install
# them. Called by `mise run pack:points`.
set -euo pipefail

REPOSITORY="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/livesplit_for_windows.sh
source "$REPOSITORY/scripts/livesplit_for_windows.sh"
TARGET="$REPOSITORY/target/windows"
LIVESPLIT="$TARGET/livesplit"
PACK="$TARGET/pack/hammerfest-points"
ZIP="$TARGET/hammerfest-points.zip"

# The component is compiled against the libraries of LiveSplit itself.
download_livesplit() {
    [[ -e "$LIVESPLIT/LiveSplit.Core.dll" ]] && return
    local archive="$TARGET/livesplit.zip"
    mkdir -p "$LIVESPLIT"
    curl -fL --progress-bar -o "$archive" "$LIVESPLIT_URL"
    echo "$LIVESPLIT_SHA256  $archive" | sha256sum --check --quiet
    unzip -q -o "$archive" UpdateManager.dll LiveSplit.Core.dll -d "$LIVESPLIT"
    rm "$archive"
}

# Notepad of an old Windows needs both ends of line.
windows_text() {
    sed 's/$/\r/' "$1"
}

download_livesplit
dotnet build "$REPOSITORY/src/windows/component" --configuration Release --nologo -p:LiveSplitFolder="$LIVESPLIT"

rm -rf "$PACK" "$ZIP"
mkdir -p "$PACK"
cp "$TARGET/bin/LiveSplit.HammerfestPoints/release/LiveSplit.HammerfestPoints.dll" "$PACK"
cp "$REPOSITORY/src/windows/player/points.lss" "$PACK/hammerfest-points.lss"
cp "$REPOSITORY/src/windows/player/points.lsl" "$PACK/hammerfest-points.lsl"
windows_text "$REPOSITORY/src/windows/player/LISEZ-MOI.md" >"$PACK/LISEZ-MOI.md"
cp -r "$REPOSITORY/src/windows/player/images" "$PACK"
(cd "$PACK/.." && uv run --no-project python -m zipfile -c "$ZIP" hammerfest-points)
echo "$ZIP"
