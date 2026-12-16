# Memory reader

The layer that turns the bytes of a Flash heap into a `State`, or into nothing.

How the net around it is built is a separate page:
[About testing the memory reader](../internals/testing-the-memory-reader.md).

---

## Why

About 1400 lines of Rust stand between a process and a `State`. For a long
time none of it had a test, and none of it could: `cargo test` on that crate
failed to link, with 30 unresolved `asr` symbols.

The risk is not that the layer finds nothing. It is that it finds something
wrong. A missing `State` costs a few hundred milliseconds of display. A false
one starts the timer on a dead game, or reports a level the player is not on,
and says nothing while it does.

## Scope

From "here is a memory, and the range of the plugin module" to "here is a
`State`, or none".

Outside: finding the process, attaching to it, and every decision made from the
`State`.

---

## Rules

### A true state, or none

`{#reader::a-true-state-or-none}`

The layer produces a `State` whose every field comes from the object graph of
the `GameMode` the game is running, or it produces nothing. It never produces a
`State` that is partly true.

Four objects carry the fields:

```text
   GameMode           dim, game_over, locked, duration_ms, end_sequence
     .world           level, previous            a GameMechanics
     .gameChrono      chrono_ms, frame_timer     a Chrono
     .gi              score                      a GameInterface
```

The `GameManager` carries none. It is a cheap route to the `GameMode`, and a
proof that the object found is one: `current` leads to a mode whose `manager`
points back. A game can be read without it, more slowly and on weaker evidence.

### It is a GameMode

`{#reader::it-is-a-game-mode}`

Other objects carry a `world` property and point at the same `GameMechanics`.
A `View` is one. The layer returns the `GameMode` and never one of them.

The proof is the `manager` back-pointer. The mode names its `GameManager`, and
that manager's `current` names the mode. A mode whose manager points at another
mode is refused: it is a game that is over, and the manager has moved on.

A mode that names no manager at all is kept, on weaker evidence: it owns a
`gameChrono`, and a `View` does not. That is what keeps an orphan game
readable.

An orphan game still runs under a `GameManager`: only a manager starts a mode,
and its constructor sets `fVersion` first (`hf/GameManager.hx` in
[`eternalfest/hammerfest-haxe`](https://gitlab.com/eternalfest/hammerfest-haxe)).
The key of the manager is in the heap; it is its table that the search cannot
prove.

### Its world is a known world

`{#reader::a-known-world}`

`setName` must be one of the five worlds the game ships. This is checked when
the game is found and again on every reading, because memory is recycled.

### Its level is a level

`{#reader::a-level-in-range}`

`currentId` must be between 0 and 255. Levels above 103 exist, in the parallel
worlds.

### The bytes were decoded with the right layout

`{#reader::the-right-layout}`

The offsets of a String, a property table and a ScriptObject are measured at
run time. Under a layout that does not match the binary, neighbouring bytes
decode into plausible numbers. The layer must then find nothing.

A layout that has already read something is kept and trusted. So a player who
updates the plugin between two games gets nothing until the autosplitter is
started again. That is the decision this rule makes: no reading beats a wrong
level.

### The reading refuses rather than defaults

`{#reader::refuses-rather-than-defaults}`

When a field the `State` needs cannot be read, the whole reading fails. No
field is filled with a default value.

`duration` is the field that makes this a rule rather than a taste. Reading it
as zero would place the origin of the run at the instant of the resolution, so
the timer would be short by the whole delay of the search, silently.

The score is the one field a `State` can do without: no race depends on it. A
score that cannot be read is unknown, and never zero. Its rule and its
situations are in [the points mode](points-mode.md).

---

## Acceptance criteria

### Finding the game

| id | given | then |
| --- | --- | --- |
| `reader.find::nothing-in-the-menus` | a heap with no `GameMode` | nothing is found |
| `reader.find::a-game-and-its-manager` | a game and its `GameManager` | the game is found |
| `reader.find::an-orphan-game` | a game, and the key of a `GameManager` on an object the search cannot prove | the game is found |
| `reader.find::rejects-a-game-already-over` | a game whose `fl_gameOver` is true | nothing is found |
| `reader.find::the-game-not-one-of-its-views` | a game and three `View` objects of it | the game is found, not a view |
| `reader.find::the-mode-the-manager-owns` | two modes, and a manager that owns the second, which the search cannot find by itself | the second is found |
| `reader.find::the-first-of-two-candidates` | two games that both pass every rule | the first is found |
| `reader.find::a-parallel-world` | a game in `xml_deepnight`, dimension 1 | the game is found, with dimension 1 |
| `reader.find::nothing-on-another-flash-build` | a game written by another Flash build, and a reader that has already proven the layout of the first build | nothing is found, and never a wrong level |
| `reader.find::the-same-game-when-looking-again` | a game, looked for twice, the heap unchanged | the same game is found |
| `reader.find::the-new-game-not-the-corpse` | a game replaced by another between two looks | the new game is found |
| `reader.find::a-key-that-is-not-a-string` | a game and its manager, whose tables hold a key that is not a String object in front of the anchor key, as the Linux player writes them | the game is found |
| `reader.find::the-first-ranges-first` | a game and its manager in the first ranges, then 256 MiB more, and no vtable known | the game is found, and the 256 MiB are not read |
| `reader.find::a-known-build-is-trusted` | the menus of a player whose two vtables start with the methods of a known build | the key is looked for by its seed alone, never by content |
| `reader.find::another-build-is-not-trusted` | the same, with another first method | the search by content still runs |
| `reader.find::no-manager-no-game` | the menus of a known build: no key of the `GameManager` | `world` is not looked for |
| `reader.seed::linux-plugin` | the capture of `linux-pepper-flash`, and `LINUX_PLUGIN` | the String of `world` is found by its header, with no search by content |
| `reader.seed::macos-plugin` | the capture of `macos-pepper-flash`, and `MACOS_PLUGIN` | the same |
| `reader.replay::macos-pepper-flash` | the capture of a paused game at level 12 of `xml_adventure`, in Pepper Flash under macOS | the game is found, at level 12, in `xml_adventure`, dimension 0 |

### Reading the state

| id | given | then |
| --- | --- | --- |
| `reader.read::the-nominal-state` | a game at level 2 in `xml_adventure` | the state carries the level, the world, the dimension and the clocks |
| `reader.read::rejects-an-unknown-world` | a game whose `setName` is no longer a known world | nothing is read |
| `reader.read::rejects-a-level-out-of-bounds` | a game whose level is above 255 | nothing is read |
| `reader.read::rejects-a-missing-duration` | a game whose `duration` cannot be read | nothing is read |
| `reader.read::rejects-a-missing-chrono` | a game whose `gameChrono` cannot be read | nothing is read |
| `reader.read::the-halted-clock-when-stopped` | a game whose `fl_stop` is true | the clock comes from `haltedTimer` |
| `reader.read::a-property-that-moved-slot` | a game whose `world` property changed slot between two readings | the value read is still right |
| `reader.replay::linux-pepper-flash` | the capture of a game at level 7 of `xml_adventure`, in EternalTwin under Linux | the game is found, at level 7, in `xml_adventure`, dimension 0 |

A behaviour counts as covered when its id appears in three places: this page, a
test, and the code that implements it.

```rust
/** @spec reader.find::the-game-not-one-of-its-views */
#[test]
fn finds_the_game_and_not_one_of_its_views() { ... }
```

---

## Out of scope

**Whether the object is still alive.** A corpse has bytes identical to a live
game. Only a frozen `frameTimer` gives it away, which takes two readings
separated in time. Time lives in `core`, which tests it with
`drops_the_resolution_when_the_heartbeat_freezes`.

**What it cost.** Read counts, byte counts and the ticks given back are held
by a baseline of their own: [Read cost](read-cost.md).

**Which path found the game.** The fast path, the `fVersion` search and the
`world` fallback produce the same answer. A test that asserts the path asserts
an implementation detail, and the redesign will move all three.

**Finding the process.** Listing the EternalTwin processes and attaching to the
one that loaded the plugin stays outside this layer.

**A rule that lives here and belongs to `core`.** `validate` rejects a
`GameMode` whose `fl_gameOver` is true, which means the caller cannot tell "no
game" from "a game, and it is over". Keeping it was a decision, on the grounds
that attaching during a game over screen is rare and the time lost is
acceptable. It is listed here so that the redesign does not mistake it for an
accident.

**Whether the constants match what ships, on the synthetic heap.** A test
writes its heap with a layout table of its own, and with the obfuscated names
from `keys::`. It therefore cannot see a `MEASURED` seed or an obfuscation
table that is wrong for the binary and the SWF in use.

One test does see it, and it is the only one served bytes a Flash player wrote:
`src/reader/tests/reader/replay.rs` replays a capture of a real game. Change one name in
`vendor/hf.map.json` and it is the only test that reddens.

**The number of situations above.** Seventeen is where the search stopped, not
where the defects end. The list grows with the bugs we find.
