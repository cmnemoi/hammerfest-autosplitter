# Points mode

What the module shows a player who plays for points, and what it keeps
from one game to the next: a record, and the best of each level.

**Status:** built. On 2026-12-16, a real game in EternalTwin under Linux showed
its points. What is left to check is in [the plan](../plans/lot-01-points-mode.md).

---

## Why

Some players do not race. They play to collect the most points, and many of
their games end before the elevator: the player dies, and the score counts all
the same.

LiveSplit compares times and nothing else. But it shows one variable per
segment, and it keeps a map of settings for the module in the splits file. So
the module compares the points itself.

## Scope

The points of the first player, in one game, against the best game kept in the
splits file. The timer still starts, splits and shows the time as it does
today.

## Words

| word | meaning |
| --- | --- |
| total | the score of the game, at one instant |
| points of a level | what the total gained between entering that level and leaving it |
| record | the best game kept: its total on leaving each level, and its final total |
| best of a level | the most points ever won in that level, in any game: what a gold segment is to a time |
| gap | the points of a level, less the points the record won in it |

## Facts the rules rest on

| fact | origin |
| --- | --- |
| `GameInterface.realScores[0]` is the score. `fakeScores`, beside it, is the number on the screen, and runs after it | measured, `cmnemoi/hammerfest-re` |
| the score starts at 0, and the official game only adds to it | read, `hf/entity/Player.hx` |
| a community game may take points back: *Docteur d'Enfer* sells items for points | read, `docteur-denfer/.../Minimoi.hx` |
| a split copies every variable into the segment it closes. A skip clears them, and so does a reset | read, `TimerModel.cs` and `livesplit-core` |
| the settings map is written with the splits, and lost when they are not saved | measured on 2026-12-16, LiveSplit One Druid 0.9.1, Linux |
| saving the splits resets the timer first | read, LiveSplit One Druid 0.9.1 |

---

## Rules

Each row of a matrix is one test. The letter is the ZOMBIES dimension; `A` is
an attack.

### The score is read, or it is unknown

`{#points::the-score-is-read-or-unknown}`

The state carries the score of the first player. A score that cannot be read
is unknown: it is never 0, and it never makes the rest of the state fail,
because a race does not need it.

Origin: measured, and `{#reader::refuses-rather-than-defaults}` in
[the memory reader](memory-reader.md), to which this is the one exception.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.read::no-interface` | a game with no `GameInterface` yet | the state is read, its score is unknown |
| Z | `points.read::zero-is-a-score` | a game at 0 points | the score is 0, and not unknown |
| O | `points.read::one-player` | 157 605 points | the score is 157 605 |
| M | `points.read::two-players` | 500 points for the first player, 9 000 for the second | the score is 500 |
| B | `points.read::beyond-an-integer-atom` | 300 000 000 points, which a 32-bit player stores as a double | the score is 300 000 000 |
| B | `points.read::below-zero` | −250 points | the score is −250 |
| I | `points.read::not-the-number-on-the-screen` | `realScores` at 21 020 and `fakeScores` at 20 520 | the score is 21 020 |
| E | `points.read::not-a-number` | `realScores[0]` holds a string, `NaN` or a number with a fraction | the score is unknown, the level is still read |
| E | `points.read::an-empty-list` | `realScores` has no entry `0` | the score is unknown |
| A | `points.read::the-interface-is-rebuilt` | the game replaces its `GameInterface` between two readings | the score is the one of the new interface |
| A | `points.read::the-interface-is-a-corpse` | `gi` leads to memory that was recycled | the score is unknown, and never a number found there |
| A | `points.read::a-race-does-not-notice` | the same game with a score and without one | the two states differ by the score alone |

### The mode is a choice, off by default

`{#points::the-mode-is-a-choice}`

A setting turns the mode on. Off, a race sends the timer exactly the commands
and the variables it sends today. A change of the setting takes effect at the
next game. A game found again after a moment without a reading, or after a
pause, is not another game: the clock of a game only goes back with the next
one.

Origin: user decision, 2026-12-16. The moment of the change is a proposal.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.mode::never-set` | a splits file that never saw the setting | the mode is off |
| O | `points.mode::on` | the mode on, a game at 1 200 points | `Score` shows `1 200` |
| I | `points.mode::off-changes-nothing` | the mode off, a whole game, deaths and elevator included | the commands and the variables are the ones of the module before this page |
| E | `points.mode::switched-in-the-middle` | the mode turned on at level 12 | nothing changes before the next game |
| A | `points.mode::off-keeps-the-record` | a record in the file, the mode off, a game with a higher total | the record in the file does not change |

### A level holds the points won in it

`{#points::a-level-holds-the-points-won-in-it}`

The points of a level are the last total read in it, less the last total read
before it. They are published before the split that closes the level, so that
LiveSplit writes them on its row. Then the count of the next level starts.

A row is what one split closes. A move that makes no split makes no row.

**The sum of the levels is always the total of the game.** No point is lost,
and none is counted twice.

Origin: user decision, 2026-12-16; the order comes from the split that copies
the variables.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.level::no-point-won` | a level crossed without a point | its row shows `0` |
| O | `points.level::one-level` | 27 500 on entering level 11, 32 000 on leaving it | the row of 11 shows `4 500`, and the total `32 000` |
| M | `points.level::the-sum-is-the-total` | any series of levels and of gains | the sum of the rows is the total |
| M | `points.level::a-warp-zone` | an umbrella from 42 to 45 | 42 takes its points, 43 and 44 show nothing, 45 starts at 0 |
| M | `points.level::a-dimension-has-its-row` | 6, its dimension, then 7 | three rows, each with its own points |
| B | `points.level::points-in-the-frame-of-the-crossing` | the total and the level change between the same two readings | the points go to the level entered, and the sum still holds |
| B | `points.level::the-last-level` | the elevator closes the run | the last row holds the points of the last level |
| I | `points.level::published-before-the-split` | a crossing | the variables of the level left come before its split, the ones of the level entered after it |
| I | `points.level::thousands-are-spaced` | 1 234 567 points | `1 234 567` |
| E | `points.level::unknown-at-the-crossing` | the score cannot be read while the level changes | the last total read is used |
| E | `points.level::found-in-the-middle` | the module starts while the player is in level 12 | the total is shown, level 12 shows `-`, and level 13 counts |
| A | `points.level::sent-back` | a community game sends the player from 10 back to 5, then they reach 6 | no split closes 10: one single row holds the points of both |
| A | `points.level::points-are-taken-back` | a community game takes 2 000 points back | the level shows `−2 000`, and the sum still holds |
| A | `points.level::one-false-zero` | one single reading of 0 in the middle of a game | nothing moves: a lower total must be read twice |
| A | `points.level::the-flash-of-the-entrance` | on the way out of a dimension, the game shows its entrance for 60 ms | no row is made for it |
| A | `points.level::the-game-crosses-itself` | `nextLevel` writes 1, 0 then 10 in one frame | level 0 has one row, and its points |

### A game over leaves the table on the screen

`{#points::a-game-over-leaves-the-table}`

In a race, a game over resets the timer. Here it would erase the points the
player wants to read. So the game ends without a reset, and the reset comes
with the start of the next game.

Origin: user decision, 2026-12-16.

| | id | given | then |
| --- | --- | --- | --- |
| O | `points.end::a-game-over` | a game over at level 34 | no reset, and the total stays on the screen |
| M | `points.end::the-next-game` | another game after that game over | one reset then one start, and the table is empty |
| B | `points.end::a-game-over-on-the-first-level` | a game over before any split | the same, with no row |
| A | `points.end::the-corpse-still-reads` | the mode that is over stays readable, with a plausible total | the total no longer moves |
| A | `points.end::the-player-resets-by-hand` | the player resets the timer during a game | no start before the next game, and the game still counts |
| A | `points.end::the-splits-run-out` | a splits file with fewer segments than the game has levels | the total goes on, and the game still counts |

### Leaving a game resets the timer

`{#points::leaving-a-game-resets-the-timer}`

A game the player leaves in the middle did not end. The timer resets after two
seconds without a game, as in a race. The bests of the levels already left are
kept.

Origin: user decision, 2026-12-16, after the first real game. The table stayed
before that, and the player took it for a timer that had not seen them leave.

| | id | given | then |
| --- | --- | --- | --- |
| E | `points.end::the-player-closes-the-game` | the plugin closes in the middle of a game | one reset, and the table is empty |
| A | `points.end::closed-after-a-game-over` | a game over, then the player closes the game | no reset: the table stays |
| A | `points.end::closed-after-the-elevator` | the elevator, then the player closes the game | no reset: the table stays |

### A game that ends can be the record

`{#points::a-game-that-ends-can-be-the-record}`

The elevator and a game over both end a game: it is then judged against the
record, once, with the last total read. A game the player leaves in the middle
is not judged, as a run that stops makes no record of time. What it won level
by level is kept all the same: see
`{#points::the-best-of-each-level-is-kept}`.

A game over is where the mode leaves the rule of the time: many games played
for points end there.

Origin: user decisions, 2026-12-16.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.count::the-menus` | no game since the module started | nothing is judged |
| O | `points.count::a-game-over` | a game over at 80 000, a record at 70 000 | the record is 80 000 |
| O | `points.count::the-elevator` | the elevator at 80 000, a record at 70 000 | the record is 80 000 |
| M | `points.count::one-after-the-other` | three games at 10, 30 and 20 thousand | the record is 30 000 |
| B | `points.count::points-in-the-last-frame` | points won between the last reading of the game and the game over | they count |
| E | `points.count::a-game-left` | the player closes the game at 80 000, a record at 70 000 | the record stays at 70 000 |
| E | `points.count::the-game-is-lost-for-a-moment` | the reader loses the game for one second, then finds it and reaches a game over | one single game is judged, with all its points |
| A | `points.count::judged-once` | the elevator, then the game over that follows fourteen seconds later | one single game is judged |
| A | `points.count::closed-after-the-elevator` | the elevator, then the player closes the game before the game over | the game is judged: it had ended |
| A | `points.count::a-new-game-unseen` | another game starts and no reading shows the end of the first | the first is not judged, and gives nothing to the second |
| A | `points.count::found-in-the-middle` | the module starts at level 12, the game ends at 80 000 | it counts, and the levels before 12 are absent from the record |

### The record is the highest total

`{#points::the-record-is-the-highest-total}`

A game replaces the record when its total is at least as high: on a tie, the
latest game wins. The whole game replaces it: a record never mixes the levels
of two games.

Origin: user decisions, 2026-12-16.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.record::the-first-game` | no record, a game at 12 000 | the record is that game |
| Z | `points.record::a-game-without-a-point` | no record, a game at 0 | there is still no record |
| O | `points.record::a-better-game` | a record at 70 000, a game at 70 005 | the game replaces it |
| B | `points.record::the-same-total` | a record at 70 000, a game at 70 000 with other levels | the latest one replaces it |
| B | `points.record::just-below` | a record at 70 000, a game at 69 995 | the record stays |
| M | `points.record::never-a-mix` | a better game, with a level where the record had more | every level of the record comes from the better game |
| E | `points.record::never-a-score` | a game whose score was never read | it is not judged |
| A | `points.record::further-but-poorer` | a game that goes to level 80 with fewer points than a record that died at 34 | the record stays |
| A | `points.record::a-peak-is-not-a-total` | a community game reaches 90 000, then spends down to 60 000, against 70 000 | the record stays |

### The best of each level is kept

`{#points::the-best-of-each-level-is-kept}`

When the player leaves a level, its points are compared with the best of that
level, at once, however the game ends later. The level where the game stops
was not left: like a segment that was not finished, it gives nothing.

`Level best` shows the best of the level in progress, as it stood when the
player entered it.

Origin: user decision, 2026-12-16. The variable is a proposal.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.best::a-level-never-left` | a level with no best | `Level best` shows `-` |
| Z | `points.best::no-point-won` | a level left with 0 point, and no best | its best is 0 |
| O | `points.best::a-better-level` | a best of 4 000, the level left with 4 500 | the best is 4 500 |
| B | `points.best::just-below` | a best of 4 000, the level left with 3 995 | the best stays |
| M | `points.best::from-several-games` | two games, each better on one level | each level keeps its own best |
| I | `points.best::shown-on-its-row` | a level left with more than its best | its row still shows the best to beat, the next visit shows the new one |
| E | `points.best::a-game-left` | level 11 left, then the player closes the game in 12 | the best of 11 is kept, 12 has none |
| E | `points.best::a-game-over` | a game over in level 34 | the points won in 34 give no best |
| E | `points.best::found-in-the-middle` | the module starts inside level 12 | 12 gives no best: its points are not known |
| A | `points.best::a-poor-game` | a game far below the record, with one great level | that level gives its best, the record stays |
| A | `points.best::the-same-number-in-another-world` | level 34 of the adventure, and 34 of `xml_deepnight` | two bests, never mixed |
| A | `points.best::a-level-jumped-over` | an umbrella from 42 to 45 | 43 and 44 get no best, and above all not 0 |
| A | `points.best::sent-back` | a community game sends the player from 10 back to 5 | the row that holds both gives no best |
| A | `points.best::points-are-taken-back` | a community game, a level left with −2 000, and a best of 500 | the best stays |

### What is kept survives a restart

`{#points::what-is-kept-survives-a-restart}`

The record and the bests live in the settings map of the module, so in the splits file. They
follow the rule of a time: kept when the splits are saved, lost when they are
not. Each splits file has its own.

They are two texts, one for the record and one for the bests. Each names the
version of its format, and ends by a word of its own, so that a text cut short
is seen as such.

Origin: measured on 2026-12-16, under Linux.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.store::an-empty-file` | a splits file that never held anything | no record, no best, and no error |
| O | `points.store::there-and-back` | a record and bests written then read | the same ones |
| M | `points.store::every-level-of-a-long-game` | 103 levels and five worlds | the same record, in the same order |
| B | `points.store::big-and-negative-totals` | 300 000 000 and −250 | the same totals |
| I | `points.store::the-other-settings-stay` | the player changed a setting since the last write | the setting, the record and the bests are all kept |
| E | `points.store::damaged` | a text in the place of a number, a level with no total, a list cut short | the damaged part is ignored, the other is kept, and the module goes on |
| E | `points.store::a-later-format` | a record, or bests, in the format of another version of the module | they are not read, and not overwritten |
| A | `points.store::another-splits-file` | the player opens another splits file | the record is the one of that file |

### The gap is against the record, in the same level

`{#points::the-gap-is-at-the-same-level}`

The gap of a level is the points won in it, less the points the record won in
the same one. Gaps are never added up. The record is the one that stood when
the game began. The level is a world and a number, and never a row of the
table.

It moves with the points: on entering a level, it shows all the points the
record won there, still to win.

A level the record never left has no gap, the one where it died included: there
is nothing finished to compare with.

Origin: user decision, 2026-12-16, after the first real games. The gap was
between the two totals before that.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.gap::no-record` | no record | the gap is `-` |
| O | `points.gap::ahead` | 1 500 points in a level where the record won 1 000 | `+500` |
| O | `points.gap::behind` | 2 500 points in a level where the record won 3 000 | `−500` |
| B | `points.gap::level-with-it` | the same points as the record in that level, from another total | `0`, without a sign |
| B | `points.gap::past-the-record` | a level after the last one the record left, the one where it died included | `-` |
| M | `points.gap::never-added-up` | `+500`, then `−500`, then 100 more than the record | the third row shows `+100` |
| M | `points.gap::an-umbrella-in-this-game` | this game skips 43 and 44, the record played them | 43 and 44 show nothing, and 45 is compared |
| M | `points.gap::an-umbrella-in-the-record` | the record skipped 43, this game plays it | 43 shows `-`, and 44 is compared |
| I | `points.gap::inside-a-level` | the player enters a level where the record won 4 000, and wins 4 100 | `−4 000` on entering, then `+100` |
| E | `points.gap::a-record-found-in-the-middle` | the first level of the record is 12 | 12 shows `-`, and 13 is compared |
| A | `points.gap::the-same-number-in-another-world` | level 34 of `xml_deepnight`, and a record that only has the 34 of the adventure | `-`, and never a gap between two worlds |
| A | `points.gap::a-dimension-the-record-missed` | this game visits an optional dimension, the record did not | `-` inside, and the next level is compared |
| A | `points.gap::the-record-falls-in-the-middle` | the total passes the final total of the record at level 20 | the gaps that follow are still against the old record |
| A | `points.gap::sent-back` | a community game sends the player back, and one row holds two levels | `-` |

### The end of a game is told

`{#points::the-end-of-a-game-is-told}`

After a game over, the table stays where the player left it, so nothing in it
says that the game ended. The variable `Game` does, and says how the final total
compares with the record the game had to beat.

Origin: user decision, 2026-12-16. A player who quit a game with the keys of the
game took it for a game that was still running.

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.told::no-point-and-no-record` | no record, a game over at 0 | `Partie terminée` |
| Z | `points.told::the-first-record` | no record, a game over at 1 000 | `Partie terminée : premier record` |
| O | `points.told::in-progress` | a game that goes on | `Partie en cours` |
| O | `points.told::against-the-record` | a record at 1 000, then a game over at 1 250, at 1 000 or at 400 | `Partie terminée : nouveau record, +250`, `Partie terminée : record égalé` or `Partie terminée : record manqué, −600` |
| I | `points.told::the-elevator` | the elevator | said at once, and not at the game over that follows |
| E | `points.told::no-score` | a game whose score was never read | `Partie terminée` |

### The layout colours the gap, and enlarges the score

`{#points::the-layout-colours-and-enlarges}`

LiveSplit colours a time, and not the text of a module. It does draw a font that
has colours. So the layout for points uses a font of its own, which reads the
text: green after a `+`, red after a `−`, and twice as large after the
mark that opens the score. Without that font, the same text is plain.

The mark is not a space: LiveSplit One cuts the spaces that open a text, when the
text changes.

Origin: user decision, 2026-12-16; read in `livesplit-core`, and seen in
LiveSplit One 0.9.1 under Linux. It is for LiveSplit One only: LiveSplit for
Windows has the component below.

| | id | given | then |
| --- | --- | --- | --- |
| I | `points.shown::the-score-is-marked` | 1 200 points, or a score that is unknown | `Score` opens with a word joiner, U+2060, that nobody sees |
| I | `points.shown::a-number-is-never-broken` | 1 234 567 points | the groups are held by no-break spaces, U+00A0 |

### LiveSplit for Windows has a table of its own

`{#points::windows-has-its-own-table}`

The table of LiveSplit 1.8.37 shows times, and no variable. Version 1.8.34 had
such a column, 1.8.35 took it back, and it waits in the repository of LiveSplit
since 2026. But LiveSplit still copies the variables into each level it leaves.
So a component of ours, `LiveSplit.HammerfestPoints.dll`, draws the table, the
score and the end of the game. It decides nothing: it shows what the module
says.

Origin: read in the source of LiveSplit 1.8.37, and seen in that version under
Wine 10.0 on 2026-12-16, with the points code of the module and a scripted game.
The record was saved, and found again after a restart. No real Windows yet.

| | id | given | then |
| --- | --- | --- | --- |
| O | `points.windows::a-level-left-keeps-its-points` | a level left with 1 500 points and `+500` | its row keeps them when the game goes on |
| O | `points.windows::the-current-level-is-live` | the level being played | its row shows the points as they come |
| Z | `points.windows::a-level-never-played-is-empty` | a level not reached yet, or skipped | nothing in its row |
| B | `points.windows::the-current-level-stays-in-sight` | 95 levels, and 16 rows | the table follows the game, with the next level in sight, and stops at the last one |
| I | `points.windows::the-gap-has-a-colour` | `+500`, `−1 300`, `0` or `-` | green, red, and no colour for the last two |
| I | `points.windows::the-mark-of-the-score-is-dropped` | the score, opened by its word joiner | the number alone |
| A | `points.windows::a-long-number-is-never-cut` | a text wider than its column | it shrinks, and loses no digit |

---

## Out of scope

**Which game is played.** Nothing stops a player from mixing two game modes, or
the official game and a community one, in one splits file. They keep one file
for each, as they do for times.

**Other languages.** The texts are in French, as most of the players are:
user decision, 2026-12-16. LiveSplit does not tell a module the language of its
user. If another one is needed, a setting can choose it. The names of the
variables stay in English: the layouts of the players refer to them.

**Two players.** The score of the second is ignored.

**A LiveSplit closed in the middle of a game.** That game is a game left
in the middle.

## Risks accepted until they are measured

- If the module loses the game while the player crosses a level, the points won
  out of its sight go to the level entered, and can make it a false best.

- A community game that sends the player back, then lets them leave a level a
  second time, makes the record of that one level wrong: the record keeps the
  total of the last leaving only.

- The component for LiveSplit for Windows was only seen under Wine.
- LiveSplit One offers to save when the run changed, and not when only the
  module did. A first game that dies on level 0 makes no split, so it may
  close without the question. To check with a real game.
