# Play for points

For a player who wants the most points, and not the best time. LiveSplit then
shows, for each level, the points won there and the gap to your best game.

The exact rules are in [the points mode spec](../specs/points-mode.md).

---

## Turn it on

On Windows, install `hammerfest-points.zip`: the steps are in
[its LISEZ-MOI](../../src/windows/player/LISEZ-MOI.txt), in French.
`mise run pack:points` makes that zip, and each release carries it.

On Linux, one command does all of this: see [Run it on Linux](run-on-linux.md).

By hand:

1. Make a splits file of its own for your games for points: the record lives in
   it. Do not mix two game modes, or two community games, in one file.
2. Open the settings of the autosplitter, and tick **Mode points**.
3. Start a game. A change of the setting waits for the next game.

## Show the points

The autosplitter publishes five variables:

| variable | what it shows |
| --- | --- |
| `Level points` | the points won in the level |
| `Level best` | the most points you ever won in that level |
| `Score` | the score of the game |
| `Gap` | the points of the level, less the ones your record won in the same level |
| `Game` | whether the game goes on, and how it compares with your record once it is over |

LiveSplit for Windows 1.8.37 cannot show them in its table. The zip brings a
component that does, **Hammerfest : partie à points**.

In LiveSplit One, open the settings of the **Splits** in the layout, add a
column, and choose a variable as its content. Its name is the name of the
variable, spelled as above. `Level points` and `Gap` are enough for most
players. A **Text** component can show `Score` alone, in the place of the timer:
the time says nothing here.

On entering a level, the gap starts below zero: it is what your record won there,
and it rises with your points. A `+` is ahead of the record, a `−` is behind.

In LiveSplit One, to see them in green and red, and the score in large digits,
install the font
[`scripts/points_font.ttf`](../../scripts/points_font.ttf), and choose
**Hammerfest Points** as the **Custom Times Font** of the layout. On Linux,
`mise run livesplit:points` does it. It was tried under Linux only.

A `-` says there is nothing to show: no record yet, a level the record jumped
over, or a game the autosplitter found after its start.

## What is kept

| how the game ends | the best of each level | the record |
| --- | --- | --- |
| the elevator | kept | kept, if the score is at least as high |
| a game over | kept | kept, if the score is at least as high |
| you leave the game | kept | not judged |

**Save your splits before you close LiveSplit.** The record and the bests are
written with them, as your times are. Without it, they are lost.

After a game over, the table stays on the screen, and the next game empties it.
If you leave a game in the middle, the timer resets.
