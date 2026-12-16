//! Hammerfest autosplitter for LiveSplit (Auto Splitting Runtime).
//!
//! This module decides nothing. It does three things, all of them turned
//! toward the runtime:
//!
//! 1. find the Flash plugin process and read the game state inside it;
//! 2. hand that state to [`hammerfest_points::Session`], which decides;
//! 3. execute the answer, and publish the time and the variables.
//!
//! Everything that is decided lives in the `core` and `points` crates, with no
//! memory access and no runtime, under tests. That is the only way to test those rules: the
//! ASR runtime symbols exist only inside the WebAssembly sandbox.
//!
//! The memory measurements are in `docs/reverse-engineering.md`.
//!
//! **What measures does not live here.** The normal build holds the
//! autosplitter and nothing else: no trace, no counter, no timestamp. All of
//! that is in [`diagnostics`], behind the feature of the same name, and the
//! product code only calls into it -- without the feature, those calls have no
//! body. One command checks it: no `HF_` string appears in the normal
//! `.wasm`.

#![no_std]

extern crate alloc;

#[global_allocator]
static ALLOC: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

mod diagnostics;
mod plugin;
mod runtime;
mod runtime_log;

use alloc::vec::Vec;

use asr::{future::next_tick, time::Duration, timer, Process};
use hammerfest_core::{Command, Pacing, State, TimerState};
use hammerfest_points::{Kept, Mode, Order, Session, Stored, Turn};

use hammerfest_process::ProcessMemory;
use hammerfest_reader::avm1::{Memory, Word};
use hammerfest_reader::hammerfest::{self, Game};
use hammerfest_reader::heap::FlashPlayer;
use hammerfest_reader::linear_memory::LinearMemory;
use hammerfest_reader::pepper_flash::{Binary, PepperFlash, WINDOWS_PROJECTOR};
use hammerfest_reader::ruffle::Ruffle;

use runtime::Runtime;

asr::async_main!(stable);
asr::panic_handler!();

/// EternalTwin starts several processes. Only the one that loaded Pepper
/// Flash matters to us.
///
/// On Windows and Linux they all carry the same name. On macOS the plugin
/// process carries its own: the runtime reports the name of the helper
/// bundle, not the name of the application.
const PROCESS_NAMES: &[&str] = &[
    "Eternaltwin.exe",
    "Eternaltwin",
    "etwin",
    "Eternaltwin Helper (Plugin)",
];

fn timer_state() -> TimerState {
    match timer::state() {
        timer::TimerState::NotRunning => TimerState::NotRunning,
        timer::TimerState::Running => TimerState::Running,
        // A Hammerfest run has no legal pause: the time counts whatever the
        // player does. A runner who pauses the LiveSplit timer is still in a
        // run, so the core is told the run goes on.
        timer::TimerState::Paused => TimerState::Running,
        timer::TimerState::Ended => TimerState::Ended,
        _ => TimerState::Unknown,
    }
}

async fn main() {
    // EternalTwin processes already examined and set aside: see
    // `attach_plugin`.
    let mut rejected = alloc::vec::Vec::new();
    // What each player keeps about its binary outlives its process.
    let mut pepper_flash = PepperFlash::new(
        Word::Eight,
        plugin::pepper_flash_build().map_or_else(Binary::unknown, Binary::of_build),
    );
    let mut flash_projector = PepperFlash::new(
        Word::Eight,
        Binary::of_build(plugin::flash_projector_build()),
    );
    let mut flash_projector_32_bits =
        PepperFlash::new(Word::Four, Binary::of_build(WINDOWS_PROJECTOR));
    let mut ruffle = Ruffle::default();
    // Ticks left before the Firefox tabs are looked at again.
    let mut ticks_before_the_tabs = 0;
    // The session crosses processes: a plugin that disappears is part of the
    // story of a game.
    let mut session = Session::new(load_what_is_kept());

    // What build is running, with the commit it was built from (`build.rs`).
    //
    // The registry has no field for a version, so the module shows it itself:
    // as a title in its settings, where a runner finds it without touching
    // their layout, and as the first line of the log, which is the first
    // thing we look for in a log someone sends us.
    let version = alloc::format!("Hammerfest autosplitter {}", env!("AUTOSPLITTER_VERSION"));
    asr::settings::gui::add_title("version", &version, 0);
    offer_the_points_mode();
    asr::print_message(&alloc::format!(
        "{version} started (budget={}, diagnostics={})",
        cfg!(feature = "scan-budget"),
        cfg!(feature = "diagnostics"),
    ));
    diagnostics::event("module_started");

    loop {
        // Pepper Flash first: the runs that count are made on EternalTwin.
        if let Some((process, module, pid)) = plugin::attach_plugin(PROCESS_NAMES, &mut rejected) {
            announce_attached(Runtime::PepperFlash);
            // Nothing another process learned is valid here: ASLR moves the
            // module, and the AVM1 heap is built again.
            pepper_flash.attach(module);
            #[cfg(feature = "known-flash")]
            {
                let matched = pepper_flash.recognize(&ProcessMemory(&process));
                asr::print_message(&alloc::format!(
                    "HF_DIAG event=binary_profile t_us={} matched={matched}",
                    diagnostics::now_us()
                ));
            }
            run(
                &process,
                pid,
                Runtime::PepperFlash,
                &mut pepper_flash,
                &mut session,
            )
            .await;
            asr::print_message("Hammerfest: the Flash plugin of EternalTwin closed");
        } else if let Some((word, (process, module, pid))) = plugin::attach_flash_projector() {
            let runtime = Runtime::FlashProjector(word);
            announce_attached(runtime);
            let projector = match word {
                Word::Eight => &mut flash_projector,
                Word::Four => &mut flash_projector_32_bits,
            };
            projector.attach(module);
            run(&process, pid, runtime, projector, &mut session).await;
            announce_closed(runtime, 1);
        } else if let Some((process, module, pid)) = plugin::attach_by_executable(plugin::RUFFLE) {
            announce_attached(Runtime::Ruffle);
            ruffle.attach(module);
            run(&process, pid, Runtime::Ruffle, &mut ruffle, &mut session).await;
            asr::print_message("Hammerfest: Ruffle closed");
        } else if ticks_before_the_tabs > 0 {
            ticks_before_the_tabs -= 1;
            execute(session.tick(timer_state(), None, chosen_mode).orders);
            next_tick().await;
        } else {
            // Firefox may be open for anything else: its tabs are looked at
            // every two seconds, and not on every tick like the two players
            // above, since a look reads the map of every tab.
            ticks_before_the_tabs = TABS_LOOKED_AT_AGAIN_AFTER;
            let tabs = plugin::ruffle_tabs().await;
            for tab in &tabs {
                let runtime = Runtime::RuffleWeb {
                    base: tab.base,
                    span: tab.span,
                };
                let mut player = Ruffle::in_browser(tab.build);
                if run(&tab.process, tab.pid, runtime, &mut player, &mut session).await
                    == Ended::Closed
                {
                    announce_closed(runtime, tabs.len());
                    break;
                }
            }
            execute(session.tick(timer_state(), None, chosen_mode).orders);
        }
    }
}

/// Ticks between two looks at the Firefox tabs: about two seconds.
const TABS_LOOKED_AT_AGAIN_AFTER: u32 = 240;

/// How a run on one process ends.
#[derive(PartialEq, Eq)]
enum Ended {
    /// The process closed.
    Closed,
    /// No `GameManager` in this tab, and another tab runs Ruffle: that one
    /// may be the game.
    NoGameHere,
}

/// Says a tab was read, and how many others ran Ruffle beside it.
fn announce_closed(runtime: Runtime, tabs: usize) {
    asr::print_message(&alloc::format!("Hammerfest: {} closed", runtime.name()));
    if tabs > 1 {
        asr::print_message(&alloc::format!(
            "Hammerfest: {} other Firefox tab(s) ran Ruffle, and held no game.",
            tabs - 1
        ));
    }
}

/// Says which player is read, and warns when EternalTwin and Ruffle both run.
///
/// The runner must start one game, in one player. When both players run, the
/// module reads EternalTwin, and a log someone sends us must say so at once.
///
/// Only the other player is counted. The runtime's list of processes also
/// holds threads under Linux, so two processes of the same name cannot be
/// told from one process with two threads.
fn announce_attached(runtime: Runtime) {
    asr::print_message(&alloc::format!("Hammerfest: {} attached", runtime.name()));
    diagnostics::event("plugin_attached");
    if runtime == Runtime::PepperFlash && plugin::count_running(plugin::RUFFLE) > 0 {
        asr::print_message(
            "Hammerfest: Ruffle runs too, and is not read. Start one game, in one player.",
        );
    }
}

async fn run<P: FlashPlayer>(
    process: &Process,
    pid: asr::ProcessId,
    runtime: Runtime,
    player: &mut P,
    session: &mut Session,
) -> Ended {
    // What one resolution learns and the next one reuses, within this
    // process only.
    let mut anchor = hammerfest::Anchor::default();
    let mut game: Option<Game<P::Heap>> = None;
    // When a full scan is allowed. The rules are in `core::pacing`, with their
    // spec and their tests.
    let mut pacing = Pacing::new();
    // The origin is announced once per game. It is the only line that says how
    // late the scan arrived.
    let mut announced = false;
    let mut fresh_map = diagnostics::FreshMap::default();
    #[cfg(feature = "diagnostics")]
    let mut last_read = None;
    #[cfg(feature = "diagnostics")]
    let mut last_loop = diagnostics::now_us();

    // Every read goes through here, so the diagnostics build can count them.
    let process_memory = diagnostics::Counted(ProcessMemory(process));
    // In a browser, the reader asks for offsets in the linear memory.
    let linear;
    let memory: &dyn Memory = match runtime {
        Runtime::RuffleWeb { base, span } => {
            linear = LinearMemory::new(&process_memory, base, span);
            &linear
        }
        _ => &process_memory,
    };
    let mut announced_attached = !runtime.is_one_of_several();
    // A tab that runs Ruffle and shows no `GameManager` yet is kept: its game
    // may be loading, and leaving it would date the start late. But another
    // tab may be the one that plays Hammerfest, so every two seconds, the
    // tabs are looked at again.
    let mut ticks_before_other_tabs = TABS_LOOKED_AT_AGAIN_AFTER;

    while process.is_open() {
        if let Runtime::RuffleWeb { base, .. } = runtime {
            if game.is_none() && !anchor.holds_a_manager() {
                ticks_before_other_tabs -= 1;
                if ticks_before_other_tabs == 0 {
                    ticks_before_other_tabs = TABS_LOOKED_AT_AGAIN_AFTER;
                    let other_tab = plugin::ruffle_tabs()
                        .await
                        .iter()
                        .any(|tab| (tab.pid, tab.base) != (pid, base));
                    if other_tab {
                        return Ended::NoGameHere;
                    }
                }
            }
        }

        #[cfg(feature = "diagnostics")]
        {
            let now = diagnostics::now_us();
            if now - last_loop > 50_000 {
                asr::print_message(&alloc::format!(
                    "HF_DIAG event=loop_gap t_us={now} elapsed_us={}",
                    now - last_loop
                ));
            }
            last_loop = now;
        }

        if game.is_none() {
            // The fast path follows `GameManager.current`. It is a few reads,
            // so we can try it every tick. The full scan only runs to learn
            // the anchor, or when the anchor has moved.
            game = hammerfest::resolve_via_manager(memory, &mut anchor);

            if game.is_none() {
                // A heap that grows in one step is the SWF creating its
                // objects. Scan again at once, without the wait. That is the
                // only window that matters -- the game starts half a second
                // later -- and a fixed wait added up to one second of delay
                // there, at the mercy of the previous attempt.
                let ranges = fresh_map.poll(pid, runtime);
                let now = ranges.map_or_else(
                    || runtime.heap_size(process),
                    |rs| rs.iter().map(|(a, b)| b - a).sum(),
                );
                if pacing.may_scan(now) {
                    #[cfg(feature = "diagnostics")]
                    asr::print_message(&alloc::format!(
                        "HF_DIAG event=resolve_trigger t_us={} heap={now}",
                        diagnostics::now_us()
                    ));
                    // While the SWF loads, a player whose objects are born in
                    // memory already committed is swept whole: what changed
                    // would miss the game.
                    if runtime.births_in_reused_memory() && pacing.is_loading() {
                        anchor.sweep_everything_next();
                    }
                    // The ranges are gathered here, and not inside `resolve`.
                    // That is what keeps the reader off the runtime API.
                    let all = ranges.map_or_else(|| runtime.heap_ranges(process), |rs| rs.to_vec());
                    game = hammerfest::resolve(
                        memory,
                        player,
                        &mut anchor,
                        &all,
                        &mut runtime_log::RuntimeLog::default(),
                    )
                    .await;
                    if !announced_attached && anchor.holds_a_manager() {
                        announce_attached(runtime);
                        announced_attached = true;
                    }
                    if game.is_none() {
                        pacing.scan_failed();
                        #[cfg(feature = "diagnostics")]
                        asr::print_message(&alloc::format!(
                            "HF_DIAG event=retry_wait t_us={} ticks={}",
                            diagnostics::now_us(),
                            pacing.wait()
                        ));
                    }
                }
            }
            if game.is_some() {
                pacing.game_found();
            }
        }

        let read = game.as_mut().and_then(|g| g.read(memory));
        #[cfg(feature = "diagnostics")]
        {
            let signature = read
                .as_ref()
                .map(|s| (game.as_ref().unwrap().game_mode, s.locked));
            if signature != last_read {
                asr::print_message(&alloc::format!(
                    "HF_DIAG event=read t_us={} state={signature:?}",
                    diagnostics::now_us()
                ));
                last_read = signature;
            }
        }
        if let Some(state) = read.as_ref() {
            publish(state);
        }

        let Turn { actions, orders } = session.tick(timer_state(), read, chosen_mode);
        if actions.start {
            diagnostics::started(actions.real_time_ms.unwrap_or(-1), pid);
        }
        match actions.real_time_ms {
            Some(ms) if !announced => {
                announced = true;
                asr::print_message(&alloc::format!(
                    "Hammerfest: start dated, {ms} ms already elapsed"
                ));
                #[cfg(feature = "diagnostics")]
                asr::print_message(&alloc::format!(
                    "HF_DIAG event=origin t_us={} elapsed_ms={ms} start={} fresh={}",
                    diagnostics::now_us(),
                    actions.start,
                    true
                ));
            }
            None => announced = false,
            _ => {}
        }

        execute(orders);

        if actions.drop_resolution {
            // Losing a game almost always announces the next one. The game
            // builds a new GameManager at every launch, so the anchor dies
            // with the game and we must scan again. Waiting on top of that
            // would be pure delay, so we restart with no wait.
            game = None;
            pacing.game_lost();
        }

        next_tick().await;
    }
    Ended::Closed
}

/// The setting that turns the points mode on, in the splits file.
const POINTS_MODE: &str = "points_mode";

/// Puts the setting of the points mode on the screen of LiveSplit.
fn offer_the_points_mode() {
    asr::settings::gui::add_bool(POINTS_MODE, "Mode points", false);
    asr::settings::gui::set_tooltip(
        POINTS_MODE,
        "Pour jouer aux points et non au temps. Affiche les points de chaque niveau. \
         Prend effet à la prochaine partie.",
    );
}

/// What the player chose to play for.
fn chosen_mode() -> Mode {
    let is_on = asr::settings::Map::load()
        .get(POINTS_MODE)
        .and_then(|setting| setting.get_bool())
        .unwrap_or_default();
    if is_on {
        Mode::Points
    } else {
        Mode::Race
    }
}

/// Where the record and the bests live, beside the setting above.
const RECORD: &str = "points_record";
const BESTS: &str = "points_bests";

fn load_what_is_kept() -> Kept {
    let settings = asr::settings::Map::load();
    let text = |key| settings.get(key)?.get_string();
    Kept::read(&Stored {
        record: text(RECORD),
        bests: text(BESTS),
    })
}

/// Writes the texts beside the settings the player may have changed since.
/// LiveSplit writes them in the splits file when the player saves it.
fn save(stored: &Stored) {
    loop {
        let current = asr::settings::Map::load();
        let updated = current.clone();
        for (key, text) in [(RECORD, &stored.record), (BESTS, &stored.bests)] {
            if let Some(text) = text {
                updated.insert(key, text.as_str());
            }
        }
        if updated.store_if_unchanged(&current) {
            return;
        }
    }
}

/// Executes what one tick decided.
///
/// The order is not decided here. It is a value, held by the specs of
/// [timer commands](../docs/specs/timer-commands.md) and of the
/// [points mode](../docs/specs/points-mode.md).
fn execute(orders: Vec<Order>) {
    for order in orders {
        match order {
            Order::Timer(command) => send(command),
            Order::Save(stored) => save(&stored),
            Order::Show(variable) => timer::set_variable(variable.name, &variable.text),
        }
    }
}

/// Sends one command to LiveSplit.
///
/// This is the whole of what the autosplitter asks of a timer. Driving another
/// one means writing another one of these.
///
/// @spec crossing::one-split-per-crossing
/// @spec crossing::warp-skips-the-levels-never-played
fn send(command: Command) {
    match command {
        Command::Reset => timer::reset(),
        Command::Start => {
            asr::print_message("Hammerfest: game started");
            timer::start();
            diagnostics::event("start_called");
        }
        Command::Split => timer::split(),
        // The levels a warp zone carried the player over. A skipped segment
        // records no time, so it takes no gold and stays out of the sum of
        // best segments.
        Command::SkipSplit => timer::skip_split(),
        // An absolute value: the detection delay does not shift the time, and
        // LiveSplit must not add its own advance between two readings.
        Command::PauseGameTime => timer::pause_game_time(),
        Command::SetGameTime(ms) => timer::set_game_time(Duration::milliseconds(ms)),
    }
}

/// What LiveSplit shows next to the timer.
fn publish(state: &State) {
    // `GameInterface.setLevel` writes `""+currentId`. The number the game
    // displays is that index, with no offset.
    timer::set_variable_int("Level", state.level.id);
    // The world of the level, read with it: inside a dimension, that is
    // the dimension, not the world the game was found in.
    timer::set_variable("World", state.level.world.set_name());
    // The clock the game itself reports at the end of a game
    // (`"T="+gameChrono.get()`). It excludes pauses and level transitions, so
    // it cannot serve as real time -- but it is the number the player sees, so
    // we show it next to the timer.
    timer::set_variable_int("Game clock (ms)", state.chrono_ms);
    // What dates the start of the run. On the first display, the timer must
    // hold this same value. That is what separates a normal catch up from a
    // wrong origin.
    timer::set_variable_int("Play time (ms)", state.duration_ms);
    if state.dim != 0 {
        timer::set_variable_int("Dimension", state.dim);
    }
}
