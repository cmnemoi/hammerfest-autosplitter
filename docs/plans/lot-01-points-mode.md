# Lot 1 — a tracker for the games played for points

At the end of this lot, a player turns on a setting, and LiveSplit shows for
each level the points won, the best ever won there, the total, and the gap to
their best game. The bests and that game are kept in the splits file.

The rules are in [the points mode spec](../specs/points-mode.md), which wins
over this page when the two differ.

**Approved on 2026-12-16.**

## The rules of the lot

| rule | state |
| --- | --- |
| `points::the-score-is-read-or-unknown` | done |
| `points::the-mode-is-a-choice` | done |
| `points::a-level-holds-the-points-won-in-it` | done |
| `points::a-game-over-leaves-the-table` | done |
| `points::leaving-a-game-resets-the-timer` | done |
| `points::a-game-that-ends-can-be-the-record` | done |
| `points::the-record-is-the-highest-total` | done |
| `points::the-best-of-each-level-is-kept` | done |
| `points::what-is-kept-survives-a-restart` | done |
| `points::the-gap-is-at-the-same-level` | done |
| `points::the-end-of-a-game-is-told` | done |
| `points::the-layout-colours-and-enlarges` | done |
| `points::windows-has-its-own-table` | done |

`mise run progress` prints that table.

The order is the order of use: after the second rule the player already has
the total on the screen, after the third the points of each level, and the
record comes last.

## Decisions

All taken by the user on 2026-12-16.

| | decision |
| --- | --- |
| D1 | a game over can make a record, as the elevator does |
| D2 | a game left in the middle makes no record, and its levels can still be bests |
| D3 | ~~past the last level of the record, the gap is against its final total~~ replaced after the first real games: the gap compares one level, and there is none past the record |
| D4 | on a tie, the latest game becomes the record |
| D5 | the setting takes effect at the next game |
| D6 | one module with a setting, and not a second module: LiveSplit ties one module to a game name, and the choice then follows the splits file |

## Domain objects

In a crate of its own, `src/points`, with no runtime and no memory access. A
race does not go through it, and a second module stays one thin shell away:

- the session: one game after the other, each for a time or for points, and the
  one entry of the module loop;
- the points of the game in progress: the total, and what each level won;
- the record: the totals of one game, by world and level, and its final total;
- the best of each level;
- the gap between the game in progress and the record.

`Policy` keeps the timer and learns one thing: whether a game over resets it.
It keeps its commands. The session puts the variables around them in one list
of orders, so that their order against a split is a value a test reads. The
reader gains one field. `src/lib.rs` only carries the settings
map in and out.

## Tests

Every row of the matrices below is one test, traced by its id.

| driver | what it runs | rules |
| --- | --- | --- |
| in memory | a series of states through the two crates, down to the list of commands | all but the first |
| synthetic heap | the bytes of the four players, through the reader and the core | the first, and one whole game |
| real runtime | `mise run e2e:points`, the real `.wasm` in front of a process that looks like Ruffle | one long scenario, by hand |

The real runtime is also reached without a game: `mise run e2e:points` starts
a process that looks like Ruffle and holds a heap written by the reader's
tests. It plays three games for points and one race, opens LiveSplit again in
between, and reads the table and the splits file.

The second driver stops at the runtime of LiveSplit, which
[no test crosses](../internals/what-the-net-does-not-hold.md).

`points.level::the-sum-is-the-total` is a property, over random games.

`cargo-mutants` runs after each rule.

## Commits

One per rule, with its tests, its code and its line in the table above. Every
commit leaves the module fit to ship: the mode stays off by default.

## Delivery

Every rule is built. A first real game, in EternalTwin for Linux, counted its
points on 2026-12-16, and changed two things: a game left resets the timer, and
the layout shows less. The lot is done once the player has checked this, on
EternalTwin for Linux. `mise run livesplit:points` opens what it takes: see [Run it on Linux](../how-to/run-on-linux.md).

On 2026-12-16, the window of LiveSplit One 0.9.1 showed the gaps, kept the
record across a restart, and offered to save after a death on level 0. The game
was the process that looks like Ruffle, so the boxes stay empty.

- [ ] `Score` follows the score of the game, above zero too
- [ ] the rows of the levels add up to it, through a dimension and an umbrella
- [ ] after a game over, the table stays, and the next game empties it
- [ ] a better game shows its gaps, and becomes the record
- [ ] a game left in the middle resets the timer, makes no record, and keeps its
      bests
- [ ] the splits saved, LiveSplit closed and opened again: all is still there
- [ ] LiveSplit offers to save after a first game that dies on level 0
- [ ] the same, on LiveSplit for Windows
- [ ] the mode off: a race is as it was

---

## The matrices

Copied from the spec.

### `points::the-score-is-read-or-unknown`: the score is read, or it is unknown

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

Mutation: 6 mutants, 6 caught. The steady cost of a reading grows by 3 reads
on Ruffle, and by 27 on the Windows capture of Pepper Flash. Of the real
captures, only that one still holds a score, and it is 0: a score above zero is
proven on the synthetic heaps only, until a live game is read.

### `points::the-mode-is-a-choice`: the mode is a choice, off by default

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.mode::never-set` | a splits file that never saw the setting | the mode is off |
| O | `points.mode::on` | the mode on, a game at 1 200 points | `Score` shows `1 200` |
| I | `points.mode::off-changes-nothing` | the mode off, a whole game, deaths and elevator included | the commands and the variables are the ones of the module before this page |
| E | `points.mode::switched-in-the-middle` | the mode turned on at level 12 | nothing changes before the next game |
| A | `points.mode::off-keeps-the-record` | a record in the file, the mode off, a game with a higher total | the record in the file does not change |

The last row needs a record: its test comes with
`points::what-is-kept-survives-a-restart`.

Mutation: 5 survivors on the first pass, all about telling one game from the
next (a pause, a game that starts unseen, a quick death) or about 6 digits.
Five tests more, and none survives.

### `points::a-level-holds-the-points-won-in-it`: a level holds the points won in it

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

Mutation: 35 mutants, 24 caught, 11 that do not compile, none survives. The code
asked for one more row: a game that sends the player back.

### `points::a-game-over-leaves-the-table`: a game over leaves the table on the screen

| | id | given | then |
| --- | --- | --- | --- |
| O | `points.end::a-game-over` | a game over at level 34 | no reset, and the total stays on the screen |
| M | `points.end::the-next-game` | another game after that game over | one reset then one start, and the table is empty |
| B | `points.end::a-game-over-on-the-first-level` | a game over before any split | the same, with no row |
| E | `points.end::the-player-closes-the-game` | the plugin closes in the middle of a game | one reset, and the table is empty |
| A | `points.end::closed-after-a-game-over` | a game over, then the player closes the game | no reset: the table stays |
| A | `points.end::closed-after-the-elevator` | the elevator, then the player closes the game | no reset: the table stays |
| A | `points.end::the-corpse-still-reads` | the mode that is over stays readable, with a plausible total | the total no longer moves |
| A | `points.end::the-player-resets-by-hand` | the player resets the timer during a game | no start before the next game, and the game still counts |
| A | `points.end::the-splits-run-out` | a splits file with fewer segments than the game has levels | the total goes on, and the game still counts |

Mutation: 20 mutants in the change, 19 caught, 1 that does not compile. Over the
whole tick of the policy, 2 survive, in a line older than this lot: no test
sees the clock of the player restart with a new process.

### `points::a-game-that-ends-can-be-the-record`: a game that ends can be the record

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

Built in one commit with the next rule: neither can be seen without the other.

### `points::the-record-is-the-highest-total`: the record is the highest total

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

Mutation, for both rules: 23 mutants, 17 caught, 6 that do not compile.

### `points::the-best-of-each-level-is-kept`: the best of each level is kept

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

Mutation: 34 mutants, 1 survivor: no test saw that a record made by a game over is
saved. One test more, and none survives.

### `points::what-is-kept-survives-a-restart`: what is kept survives a restart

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

`points.store::the-other-settings-stay` is held by `save`, in `src/lib.rs`, which no
test of this crate reaches. `mise run e2e:points` checks it.

Mutation: 2 survivors, about a version older than the first, which never
existed. The code no longer makes the difference, and none survives.

### `points::the-gap-is-at-the-same-level`: the gap is against the record, in the same level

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

### `points::the-end-of-a-game-is-told`: the end of a game is told

| | id | given | then |
| --- | --- | --- | --- |
| Z | `points.told::no-point-and-no-record` | no record, a game over at 0 | `Partie terminée` |
| Z | `points.told::the-first-record` | no record, a game over at 1 000 | `Partie terminée : premier record` |
| O | `points.told::in-progress` | a game that goes on | `Partie en cours` |
| O | `points.told::against-the-record` | a record at 1 000, then a game over at 1 250, at 1 000 or at 400 | `Partie terminée : nouveau record, +250`, `Partie terminée : record égalé` or `Partie terminée : record manqué, −600` |
| I | `points.told::the-elevator` | the elevator | said at once, and not at the game over that follows |
| E | `points.told::no-score` | a game whose score was never read | `Partie terminée` |

Mutation, for this rule and the new gap: 39 mutants, 1 survivor. It is
equivalent: a gap of zero has its own text, so `> 0` and `>= 0` are the same.

### `points::the-layout-colours-and-enlarges`: the layout colours the gap, and enlarges the score

| | id | given | then |
| --- | --- | --- | --- |
| I | `points.shown::the-score-is-marked` | 1 200 points, or a score that is unknown | `Score` opens with a word joiner, U+2060, that nobody sees |
| I | `points.shown::a-number-is-never-broken` | 1 234 567 points | the groups are held by no-break spaces, U+00A0 |

### `points::windows-has-its-own-table`: LiveSplit for Windows has a table of its own

| | id | given | then |
| --- | --- | --- | --- |
| O | `points.windows::a-level-left-keeps-its-points` | a level left with 1 500 points and `+500` | its row keeps them when the game goes on |
| O | `points.windows::the-current-level-is-live` | the level being played | its row shows the points as they come |
| Z | `points.windows::a-level-never-played-is-empty` | a level not reached yet, or skipped | nothing in its row |
| B | `points.windows::the-current-level-stays-in-sight` | 95 levels, and 16 rows | the table follows the game, with the next level in sight, and stops at the last one |
| I | `points.windows::the-gap-has-a-colour` | `+500`, `−1 300`, `0` or `-` | green, red, and no colour for the last two |
| I | `points.windows::the-mark-of-the-score-is-dropped` | the score, opened by its word joiner | the number alone |
| A | `points.windows::a-long-number-is-never-cut` | a text wider than its column | it shrinks, and loses no digit |
