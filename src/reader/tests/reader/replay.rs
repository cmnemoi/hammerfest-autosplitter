//! Replaying a capture of a real game.
//!
//! Every other test of the reader is served a heap this project wrote. Those
//! tests prove that the reader follows its own rules. They cannot prove that
//! `MEASURED`, `vendor/hf.map.json` and the layout derivation still match the
//! player and the SWF that ship, because nothing in them comes from Flash.
//!
//! This one does. The bytes were read out of a running game by
//! `scripts/capture_heap.py`, and turned into two dependency-free files by
//! `scripts/replay_fixture.py`:
//!
//! ```text
//!    heap.bin.gz  the bytes of the regions that were kept
//!    index.txt    the plugin range, the state the game was in, the map
//! ```
//!
//! The capture stays out of git when it is whole, so the test skips itself
//! when the files are absent. See `docs/how-to/capture-a-fixture.md`.

extern crate std;

use alloc::{string::String, vec::Vec};
use core::cell::RefCell;
use std::{fs, io::Read, path::PathBuf, println};

use hammerfest_reader::avm1::Memory;

/// A `0x...` address, as `index.txt` writes it.
fn hex(word: &str) -> Option<u64> {
    u64::from_str_radix(word.trim_start_matches("0x"), 16).ok()
}

/// One region of the captured heap.
struct Region {
    base: u64,
    size: u64,
    /// Where its bytes are in `heap.bin`, or `None` when the region was
    /// emptied. An emptied region is still part of the map, at its address and
    /// its size, and it reads as zeros.
    offset: Option<usize>,
}

/// What the game showed when the capture was taken.
///
/// It comes from `metadata.json`, which the capture tool filled by reading the
/// running game. So the oracle of this test is the Python reader, written
/// separately from the Rust one and sharing none of its constants.
///
/// The clocks are not here on purpose. A capture takes half a second, and the
/// game runs during it, so no clock in the file is exact. The fixture says so
/// itself, in its own `note`.
struct Says {
    level: i64,
    set: String,
    dim: i64,
}

pub struct Capture {
    bytes: Vec<u8>,
    regions: Vec<Region>,
    pub module: (u64, u64),
    /// The base and the size of the linear memory, for a capture of Ruffle in
    /// a browser. Every pointer in it is an offset from that base.
    pub linear: Option<(u64, u64)>,
    says: Says,
    /// Regions that must read as zeros, whatever the file holds.
    ///
    /// Only `smallest_set_of_regions` writes this. It is how that search drops
    /// a region without rewriting eighty-five MiB.
    masked: RefCell<Vec<u64>>,
}

impl Memory for Capture {
    /// A read may run across regions that follow each other: the trimming
    /// cut one mapping into runs of pages kept and emptied, and the process
    /// served them as one. A gap between two regions still refuses the read.
    fn read_into(&self, address: u64, buf: &mut [u8]) -> Option<()> {
        let end = address.checked_add(buf.len() as u64)?;
        let mut at = address;
        while at < end {
            let region = self
                .regions
                .iter()
                .find(|r| at >= r.base && at < r.base + r.size)?;
            let upto = end.min(region.base + region.size);
            let piece = &mut buf[(at - address) as usize..(upto - address) as usize];
            match region.offset {
                _ if self.masked.borrow().contains(&region.base) => piece.fill(0),
                None => piece.fill(0),
                Some(offset) => {
                    let from = offset + (at - region.base) as usize;
                    piece.copy_from_slice(self.bytes.get(from..from + piece.len())?);
                }
            }
            at = upto;
        }
        Some(())
    }
}

impl Capture {
    /// Loads the capture of that name, or nothing when it is not there.
    pub fn load(name: &str) -> Option<Self> {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("fixtures")
            .join("replay")
            .join(name);
        let index = fs::read_to_string(dir.join("index.txt")).ok()?;
        let packed = fs::File::open(dir.join("heap.bin.gz")).ok()?;
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(packed)
            .read_to_end(&mut bytes)
            .ok()?;

        let mut regions = Vec::new();
        let mut module = (0, 0);
        let mut linear = None;
        let mut says = Says {
            level: -1,
            set: String::new(),
            dim: -1,
        };

        for line in index.lines() {
            let mut word = line.split_whitespace();
            match word.next() {
                Some("plugin") => {
                    module = (hex(word.next()?)?, hex(word.next()?)?);
                }
                Some("linear") => {
                    linear = Some((hex(word.next()?)?, word.next()?.parse().ok()?));
                }
                Some("state") => {
                    for field in word {
                        let (key, value) = field.split_once('=')?;
                        match key {
                            "level" => says.level = value.parse().ok()?,
                            "set" => says.set = String::from(value),
                            "dim" => says.dim = value.parse().ok()?,
                            _ => {}
                        }
                    }
                }
                Some("region") => {
                    let base = hex(word.next()?)?;
                    let size = word.next()?.parse().ok()?;
                    let offset = word.next()?;
                    regions.push(Region {
                        base,
                        size,
                        offset: (offset != "-").then(|| offset.parse().ok()).flatten(),
                    });
                }
                _ => {}
            }
        }

        Some(Self {
            bytes,
            regions,
            module,
            linear,
            says,
            masked: RefCell::new(Vec::new()),
        })
    }

    pub fn ranges(&self) -> Vec<(u64, u64)> {
        self.regions
            .iter()
            .map(|r| (r.base, r.base + r.size))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hammerfest_core::{Level, Policy, State, TimerState, World};

    use crate::scenarios::block_on;
    use hammerfest_reader::avm1::Word;
    use hammerfest_reader::hammerfest::{resolve, Anchor};
    use hammerfest_reader::linear_memory::LinearMemory;
    use hammerfest_reader::pepper_flash::{
        under_rosetta, Binary, KnownBuild, PepperFlash, LINUX_PLUGIN, LINUX_PROJECTOR,
        MACOS_PLUGIN, MACOS_PROJECTOR, WINDOWS_PROJECTOR,
    };
    use hammerfest_reader::ruffle::{Ruffle, RuffleBuild};
    use hammerfest_reader::search_log::Silent;

    /// @spec reader::the-right-layout
    /// @spec points::the-score-is-read-or-unknown
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_capture() {
        let Some(capture) = Capture::load("windows-pepper-flash") else {
            println!("no capture in fixtures/replay/windows-pepper-flash, test skipped");
            return;
        };

        let found = block_on(resolve(
            &capture,
            &mut PepperFlash::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(
            Some(state.level.world),
            World::from_set_name(&capture.says.set),
            "world of the level"
        );
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
        // The only capture that kept its `GameInterface`. The others were
        // trimmed before the reader asked for it.
        assert_eq!(state.score, Some(0), "score");
    }

    /// The same, on the bytes Pepper Flash wrote in EternalTwin under Linux:
    /// the other table geometry, `linux-x64`.
    ///
    /// @spec reader.replay::linux-pepper-flash
    /// @spec reader::the-right-layout
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_linux_pepper_flash_capture() {
        let capture = Capture::load("linux-pepper-flash")
            .expect("the capture fixtures/replay/linux-pepper-flash is missing");

        let found = block_on(resolve(
            &capture,
            &mut PepperFlash::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real Linux heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// The same, on the bytes Ruffle 0.6.0 wrote under Linux.
    ///
    /// The capture is committed, so a missing one is a failure and not a skip.
    ///
    /// @spec ruffle.replay::the-main-world
    /// @spec ruffle::a-real-game-is-read
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_ruffle_capture() {
        let capture = Capture::load("linux-ruffle")
            .expect("the capture fixtures/replay/linux-ruffle is missing");

        let found = block_on(resolve(
            &capture,
            &mut Ruffle::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real Ruffle heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// The same, on the bytes Adobe's Flash projector 32.0.0.465 wrote under
    /// Linux. Its AVM1 is the one of Pepper Flash, so the Pepper Flash reader
    /// reads it, with the executable as its module.
    ///
    /// @spec projector.replay::the-main-world
    /// @spec projector::a-real-game-is-read
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_flash_projector_capture() {
        let capture = Capture::load("linux-projector")
            .expect("the capture fixtures/replay/linux-projector is missing");

        let found = block_on(resolve(
            &capture,
            &mut PepperFlash::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real projector heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// The same, on the bytes the macOS projector 32.0.0.465 wrote. It is an
    /// x86-64 program, and Rosetta 2 translates it on an ARM Mac.
    ///
    /// @spec projector.replay::the-macos-main-world
    /// @spec projector::macos-is-read
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_macos_flash_projector_capture() {
        let capture = Capture::load("macos-projector")
            .expect("the capture fixtures/replay/macos-projector is missing");

        let found = block_on(resolve(
            &capture,
            &mut PepperFlash::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real macOS projector heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// The stages a search went through, in order.
    #[derive(Default)]
    struct Stages(Vec<&'static str>);

    impl hammerfest_reader::search_log::SearchLog for Stages {
        fn stage(&mut self, next: &'static str, _requested: u64, _calls: u64) {
            self.0.push(next);
        }
    }

    /// The seed of a projector finds the game of its capture in one pass over
    /// the String headers, with no search by content.
    ///
    /// Only the search of `world` is judged: a trimmed capture keeps what
    /// finds the game, and its `GameManager` was emptied with the rest.
    fn the_seed_holds(capture: &str, word: Word, build: KnownBuild) {
        let capture =
            Capture::load(capture).unwrap_or_else(|| panic!("the capture {capture} is missing"));
        let mut player = PepperFlash::new(word, Binary::of_build(build));
        player.attach(capture.module);
        let mut stages = Stages::default();

        let found = block_on(resolve(
            &capture,
            &mut player,
            &mut Anchor::default(),
            &capture.ranges(),
            &mut stages,
        ));

        assert!(found.is_some(), "the seed found no game");
        let world = stages.0.iter().rposition(|&stage| stage == "world");
        let search_of_world = &stages.0[world.expect("no search of world")..];
        assert!(
            search_of_world.contains(&"string_seed") && !search_of_world.contains(&"string_bytes"),
            "the seed did not hold: {:?}",
            stages.0
        );
    }

    /// The same, on the bytes Pepper Flash wrote in EternalTwin under macOS,
    /// translated by Rosetta 2. The game was paused: a capture takes three
    /// seconds, and a running game allocates a new `duration` meanwhile.
    ///
    /// @spec reader.replay::macos-pepper-flash
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_macos_pepper_flash_capture() {
        let capture = Capture::load("macos-pepper-flash")
            .expect("the capture fixtures/replay/macos-pepper-flash is missing");

        let found = block_on(resolve(
            &capture,
            &mut PepperFlash::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real macOS heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// The same capture, swept as the module sweeps it under Rosetta 2.
    ///
    /// @spec projector.find::adjacent-ranges-under-rosetta
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_under_rosetta_through_its_merged_ranges() {
        let capture = Capture::load("macos-pepper-flash")
            .expect("the capture fixtures/replay/macos-pepper-flash is missing");
        let ranges = under_rosetta(capture.ranges());
        let mut player = PepperFlash::new(Word::Eight, Binary::of_build(MACOS_PLUGIN));
        player.attach(capture.module);

        let found = block_on(resolve(
            &capture,
            &mut player,
            &mut Anchor::default(),
            &ranges,
            &mut Silent,
        ));

        assert!(
            ranges.len() * 10 < capture.ranges().len(),
            "{} ranges were merged into {}",
            capture.ranges().len(),
            ranges.len()
        );
        let mut game = found.expect("the reader found no game through the merged ranges");
        let state = game.read(&capture).expect("the reader read no state");
        assert_eq!(state.level.id, capture.says.level, "level");
    }

    /** @spec reader.seed::macos-plugin */
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn the_seed_of_the_macos_plugin_holds() {
        the_seed_holds("macos-pepper-flash", Word::Eight, MACOS_PLUGIN);
    }

    /** @spec reader.seed::linux-plugin */
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn the_seed_of_the_linux_plugin_holds() {
        the_seed_holds("linux-pepper-flash", Word::Eight, LINUX_PLUGIN);
    }

    /** @spec projector.seed::linux */
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn the_seed_of_the_linux_projector_holds() {
        the_seed_holds("linux-projector", Word::Eight, LINUX_PROJECTOR);
    }

    /** @spec projector.seed::macos */
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn the_seed_of_the_macos_projector_holds() {
        the_seed_holds("macos-projector", Word::Eight, MACOS_PROJECTOR);
    }

    /** @spec projector.seed::windows */
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn the_seed_of_the_windows_projector_holds() {
        the_seed_holds("windows-projector-wine", Word::Four, WINDOWS_PROJECTOR);
    }

    /// The same, on the bytes the Windows build of Ruffle 0.6.0 wrote under
    /// Wine. Its objects are the ones of the Linux build: the same Rust, on
    /// the same processor.
    ///
    /// @spec ruffle.replay::the-windows-main-world
    /// @spec ruffle::windows-is-read
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_windows_ruffle_capture() {
        let capture = Capture::load("windows-ruffle-wine")
            .expect("the capture fixtures/replay/windows-ruffle-wine is missing");

        let found = block_on(resolve(
            &capture,
            &mut Ruffle::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real Windows Ruffle heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// The same, on the bytes the Windows projector 32.0.0.465 wrote under
    /// Wine. It is a 32-bit program: its pointers and its atoms are words of
    /// four bytes.
    ///
    /// @spec projector.replay::the-windows-main-world
    /// @spec projector::words-of-four-bytes
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_32_bit_flash_projector_capture() {
        let capture = Capture::load("windows-projector-wine")
            .expect("the capture fixtures/replay/windows-projector-wine is missing");
        let mut player = PepperFlash::with_words(Word::Four);
        player.attach(capture.module);

        let found = block_on(resolve(
            &capture,
            &mut player,
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real 32-bit heap");
        let state = game.read(&capture).expect("the reader read no state");

        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// The same, on the bytes Ruffle 0.6.0 wrote in a Firefox tab.
    ///
    /// @spec browser.replay::the-main-world
    /// @spec browser::a-real-game-is-read
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn reads_a_real_game_out_of_a_firefox_capture() {
        let capture = Capture::load("linux-ruffle-web")
            .expect("the capture fixtures/replay/linux-ruffle-web is missing");
        let (base, size) = capture.linear.expect("the capture names no linear memory");
        let linear = LinearMemory::new(&capture, base, size);
        let build = RuffleBuild::recognised_in(&linear).expect("no known build of Ruffle");

        let found = block_on(resolve(
            &linear,
            &mut Ruffle::in_browser(build),
            &mut Anchor::default(),
            &[linear.range()],
            &mut Silent,
        ));

        let mut game = found.expect("the reader found no game in a real Firefox capture");
        let state = game.read(&linear).expect("the reader read no state");

        assert_eq!(build, RuffleBuild::Extensions, "build");
        assert_eq!(game.set, capture.says.set, "world");
        assert_eq!(state.level.id, capture.says.level, "level");
        assert_eq!(state.dim, capture.says.dim, "dimension");
    }

    /// From the bytes a Flash player wrote, to the command LiveSplit gets.
    ///
    /// The two halves of the program never meet in any other test. The reader
    /// is proven on a heap we wrote, and the policy on states we wrote. Here
    /// the state comes out of a real game, and the level that follows it is
    /// the only thing this test invents.
    ///
    /// @spec crossing::one-split-per-crossing
    #[test]
    #[ignore = "slow: replays a real capture, run by `mise run test`"]
    fn a_real_game_that_crosses_a_level_splits() {
        let Some(capture) = Capture::load("windows-pepper-flash") else {
            println!("no capture in fixtures/replay/windows-pepper-flash, test skipped");
            return;
        };
        let mut game = block_on(resolve(
            &capture,
            &mut PepperFlash::attached_to(capture.module),
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ))
        .expect("the reader found no game in a real heap");
        let state = game.read(&capture).expect("the reader read no state");

        // The policy acts on a confirmed level, so every state is read twice.
        let mut policy = Policy::new();
        policy.tick(TimerState::Running, Some(state));
        policy.tick(TimerState::Running, Some(state));

        // The next level, as the game would write it one second later.
        let next = State {
            level: Level::new(state.level.world, state.level.id + 1),
            previous: state.level.id,
            chrono_ms: state.chrono_ms + 1_000,
            frame_timer: state.frame_timer + 32,
            ..state
        };
        policy.tick(TimerState::Running, Some(next));
        let actions = policy.tick(TimerState::Running, Some(next));

        assert!(actions.split, "a crossing of one level must split");
        assert_eq!(actions.skips, 0, "it must skip nothing");
    }

    /// How long the first search takes on each real capture, in processor
    /// time. The reads are held by the cost baseline; this measures what the
    /// baseline cannot, as `docs/internals/speed-matters.md` says, by hand:
    ///
    /// ```sh
    /// cargo test --release -p hammerfest-reader times_the_first_search -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "a measure, not a test: it times the first search"]
    fn times_the_first_search() {
        const RUNS: u32 = 20;
        let pepper_flash = Capture::load("windows-pepper-flash").expect("no windows-pepper-flash");
        let ruffle = Capture::load("linux-ruffle").expect("no linux-ruffle");
        let firefox = Capture::load("linux-ruffle-web").expect("no linux-ruffle-web");
        let (base, size) = firefox.linear.expect("no linear memory");
        let linear = LinearMemory::new(&firefox, base, size);
        let build = RuffleBuild::recognised_in(&linear).expect("no build");

        let time = |name: &str, search: &dyn Fn() -> bool| {
            let started = std::time::Instant::now();
            for _ in 0..RUNS {
                assert!(search(), "{name}: no game");
            }
            println!(
                "{name:12} {:7.2} ms",
                started.elapsed().as_secs_f64() * 1000.0 / RUNS as f64
            );
        };
        time("pepper flash", &|| {
            block_on(resolve(
                &pepper_flash,
                &mut PepperFlash::attached_to(pepper_flash.module),
                &mut Anchor::default(),
                &pepper_flash.ranges(),
                &mut Silent,
            ))
            .is_some()
        });
        time("ruffle", &|| {
            block_on(resolve(
                &ruffle,
                &mut Ruffle::attached_to(ruffle.module),
                &mut Anchor::default(),
                &ruffle.ranges(),
                &mut Silent,
            ))
            .is_some()
        });
        time("firefox", &|| {
            block_on(resolve(
                &linear,
                &mut Ruffle::in_browser(build),
                &mut Anchor::default(),
                &[linear.range()],
                &mut Silent,
            ))
            .is_some()
        });
    }

    /// Does the reader still find the game when those regions read as zeros?
    fn still_finds_the_game(capture: &Capture, word: Word, masked: &[u64]) -> bool {
        capture.masked.replace(masked.to_vec());
        let mut player = PepperFlash::with_words(word);
        player.attach(capture.module);
        let found = block_on(resolve(
            capture,
            &mut player,
            &mut Anchor::default(),
            &capture.ranges(),
            &mut Silent,
        ));
        let Some(mut game) = found else {
            return false;
        };
        let Some(state) = game.read(capture) else {
            return false;
        };
        game.set == capture.says.set && state.level.id == capture.says.level
    }

    /// The smallest set of regions that still holds the game.
    ///
    /// A capture is eighty-five MiB, and git keeps a file for ever. Only the
    /// regions that carry the object graph are worth that, and no rule tells
    /// which ones they are: the search reads the whole heap, so "the regions
    /// it read" is every region.
    ///
    /// So we ask instead. Empty a group of regions, the biggest first, look
    /// again, and keep them emptied while the game is still found. When the
    /// game is lost, the group is cut in two and each half is asked again.
    /// What is left is needed. A capture under Rosetta holds three thousand
    /// regions: one question per region would take two hours.
    ///
    /// It is not a test. Run it when a new capture has to be trimmed:
    ///
    /// ```sh
    /// cargo test -p hammerfest-reader smallest -- --ignored --nocapture
    /// ```
    ///
    /// It trims `windows-pepper-flash`, or the capture `HF_CAPTURE` names. A capture of
    /// a 32-bit build says `HF_WORD_BYTES=4`.
    #[test]
    #[ignore = "a tool, not a test: it trims a new capture"]
    fn smallest_set_of_regions() {
        let name =
            std::env::var("HF_CAPTURE").unwrap_or_else(|_| String::from("windows-pepper-flash"));
        let word = match std::env::var("HF_WORD_BYTES").as_deref() {
            Ok("4") => Word::Four,
            _ => Word::Eight,
        };
        let Some(capture) = Capture::load(&name) else {
            println!("no capture in fixtures/replay/{name}");
            return;
        };
        assert!(
            still_finds_the_game(&capture, word, &[]),
            "the game is not there to begin with"
        );

        let mut order: Vec<(u64, u64)> = capture.regions.iter().map(|r| (r.size, r.base)).collect();
        order.sort_unstable();
        order.reverse();

        let bases: Vec<u64> = order.into_iter().map(|(_, base)| base).collect();
        let mut masked: Vec<u64> = Vec::new();
        mask_what_is_not_needed(&capture, word, &bases, &mut masked);

        let kept: Vec<&Region> = capture
            .regions
            .iter()
            .filter(|r| !masked.contains(&r.base))
            .collect();
        let bytes: u64 = kept.iter().map(|r| r.size).sum();
        println!(
            "{} regions of {} kept, {:.1} MiB",
            kept.len(),
            capture.regions.len(),
            bytes as f64 / (1 << 20) as f64
        );
        let mut line = std::format!("mise run replay-fixture -- {name} --keep");
        for region in kept {
            line.push_str(&std::format!(" {:#x}", region.base));
        }
        println!("{line}");
    }

    /// Empty `group` when the game is still found without it, or else each
    /// of its halves, down to a single region.
    fn mask_what_is_not_needed(
        capture: &Capture,
        word: Word,
        group: &[u64],
        masked: &mut Vec<u64>,
    ) {
        masked.extend_from_slice(group);
        if still_finds_the_game(capture, word, masked) {
            return;
        }
        masked.truncate(masked.len() - group.len());
        if let [_, _, ..] = group {
            let (first, second) = group.split_at(group.len() / 2);
            mask_what_is_not_needed(capture, word, first, masked);
            mask_what_is_not_needed(capture, word, second, masked);
        }
    }
}
