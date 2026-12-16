//! Plays for points in front of the module, in LiveSplit's own runtime.
//!
//! `mise run e2e` needs a live game. This needs none: it starts a process that
//! looks like Ruffle (`src/reader/examples/fake-player`), writes one game after
//! the other in its memory, and reads the table LiveSplit would show. The
//! `.wasm`, the runtime, the process and its memory are real. The game is not.
//!
//! ```sh
//! mise run e2e:points
//! ```
//!
//! Linux only, because the process looks like Ruffle for Linux.

use std::{
    collections::HashMap,
    env, fmt, fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{self, Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use livesplit_auto_splitting::{
    settings::{Map, Value},
    AutoSplitter, Config, LogLevel, Runtime, Timer, TimerState,
};

const MODULE: &str = "target/wasm32-unknown-unknown/release/hammerfest_autosplitter.wasm";
const FAKE_PLAYER: &str = "target/debug/examples/fake-player";
const TICK: Duration = Duration::from_millis(1);
/// The module searches again at most every few seconds: this many ticks are
/// more than it waits.
const TICKS_TO_FIND_A_GAME: usize = 3_000;
/// Enough for the policy to confirm a level, and to notice nothing froze.
const FRAMES_PER_CHANGE: i64 = 5;

// -- LiveSplit ---------------------------------------------------------------

type Variables = HashMap<String, String>;

#[derive(Default)]
struct Table {
    is_running: bool,
    starts: usize,
    variables: Variables,
    /// The variables as they stood at each split.
    rows: Vec<Variables>,
}

struct LiveSplit(Arc<Mutex<Table>>);

impl Timer for LiveSplit {
    fn state(&self) -> TimerState {
        if self.0.lock().unwrap().is_running {
            TimerState::Running
        } else {
            TimerState::NotRunning
        }
    }
    fn current_split_index(&self) -> Option<usize> {
        None
    }
    fn segment_splitted(&self, _: usize) -> Option<bool> {
        None
    }
    fn start(&mut self) {
        let mut table = self.0.lock().unwrap();
        table.is_running = true;
        table.starts += 1;
    }
    fn split(&mut self) {
        let mut table = self.0.lock().unwrap();
        let row = table.variables.clone();
        table.rows.push(row);
    }
    fn skip_split(&mut self) {
        self.0.lock().unwrap().rows.push(Variables::new());
    }
    fn undo_split(&mut self) {}
    fn reset(&mut self) {
        let mut table = self.0.lock().unwrap();
        table.is_running = false;
        table.rows.clear();
    }
    fn set_game_time(&mut self, _: time::Duration) {}
    fn pause_game_time(&mut self) {}
    fn resume_game_time(&mut self) {}
    fn set_variable(&mut self, key: &str, value: &str) {
        let mut table = self.0.lock().unwrap();
        table.variables.insert(key.to_owned(), value.to_owned());
    }
    fn log_auto_splitter(&mut self, message: fmt::Arguments) {
        println!("    {message}");
    }
    fn log_runtime(&mut self, message: fmt::Arguments, level: LogLevel) {
        if matches!(level, LogLevel::Warning | LogLevel::Error) {
            println!("    runtime: {message}");
        }
    }
}

// -- the player --------------------------------------------------------------

/// The process that looks like Ruffle. It closes with this value.
struct FakePlayer {
    process: Child,
    orders: ChildStdin,
    answers: BufReader<ChildStdout>,
    folder: PathBuf,
}

impl FakePlayer {
    fn start() -> Self {
        let folder = env::temp_dir().join(format!("hammerfest-fake-player-{}", process::id()));
        fs::create_dir_all(&folder).expect("no folder for the fake player");
        let mut process = Command::new(FAKE_PLAYER)
            .arg(&folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the fake player does not start");
        let orders = process.stdin.take().unwrap();
        let answers = BufReader::new(process.stdout.take().unwrap());
        Self {
            process,
            orders,
            answers,
            folder,
        }
    }

    fn shows(&mut self, state: &str) {
        writeln!(self.orders, "{state}").expect("the fake player closed");
        let mut answer = String::new();
        self.answers.read_line(&mut answer).unwrap();
        assert_eq!(answer, "done\n", "the fake player failed on {state}");
    }
}

impl Drop for FakePlayer {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

// -- one session -------------------------------------------------------------

struct Session {
    splitter: AutoSplitter<LiveSplit>,
    table: Arc<Mutex<Table>>,
    player: FakePlayer,
    world: &'static str,
    level: i64,
    score: i64,
    /// Frames since the game started, at 32 per second.
    frame: i64,
    updates: Vec<Duration>,
}

impl Session {
    /// LiveSplit opens a splits file, and the player opens the game.
    fn open(settings: Map) -> Self {
        let wasm = fs::read(MODULE).expect("no module: run `mise run build` first");
        let table = Arc::new(Mutex::new(Table::default()));
        let splitter = Runtime::new(Config::default())
            .and_then(|runtime| runtime.compile(&wasm))
            .and_then(|module| {
                module.instantiate(LiveSplit(Arc::clone(&table)), Some(settings), None)
            })
            .expect("the runtime refused the module");
        let mut player = FakePlayer::start();
        player.shows("menus");
        let mut session = Self {
            splitter,
            table,
            player,
            world: "xml_adventure",
            level: 0,
            score: 0,
            frame: 0,
            updates: Vec::new(),
        };
        session.ticks(20);
        session
    }

    fn ticks(&mut self, count: usize) {
        for _ in 0..count {
            let before = Instant::now();
            self.splitter.lock().update().expect("the module trapped");
            self.updates.push(before.elapsed());
            std::thread::sleep(TICK);
        }
    }

    fn shows_the_game(&mut self, is_over: bool) {
        let Self {
            world,
            level,
            score,
            frame,
            ..
        } = self;
        let clock_ms = 10_000 + *frame * 31;
        let state = format!("game {world} {level} {score} {clock_ms} {frame} {is_over}");
        self.player.shows(&state);
    }

    fn plays(&mut self) {
        for _ in 0..FRAMES_PER_CHANGE {
            self.frame += 1;
            self.shows_the_game(false);
            self.ticks(3);
        }
    }

    fn starts_a_game(&mut self) {
        (self.world, self.level, self.score, self.frame) = ("xml_adventure", 0, 0, 0);
        self.player.shows("menus");
        self.ticks(20);
        let starts = self.table.lock().unwrap().starts;
        for _ in 0..TICKS_TO_FIND_A_GAME {
            self.frame += 1;
            self.shows_the_game(false);
            self.ticks(1);
            if self.table.lock().unwrap().starts > starts {
                return;
            }
        }
        panic!("the module found no game");
    }

    fn wins(&mut self, points: i64) {
        self.score += points;
        self.plays();
    }

    fn enters(&mut self, world: &'static str, level: i64) {
        (self.world, self.level) = (world, level);
        self.plays();
    }

    fn dies(&mut self) {
        self.shows_the_game(true);
        self.ticks(10);
        self.player.shows("menus");
        self.ticks(10);
    }

    /// What an update costs, to compare a race with the points mode.
    fn closes(mut self) -> Map {
        self.updates.sort_unstable();
        let last = self.updates.len() - 1;
        println!(
            "    {} updates, p50 {:?}, p99 {:?}",
            self.updates.len(),
            self.updates[last / 2],
            self.updates[last * 99 / 100]
        );
        self.splitter.settings_map()
    }

    /// The columns of a row, in the order of the table in the spec.
    fn row(&self, index: usize) -> String {
        in_columns(&self.table.lock().unwrap().rows[index])
    }

    fn now(&self) -> String {
        in_columns(&self.table.lock().unwrap().variables)
    }

    fn shown(&self, name: &str) -> String {
        as_read(&self.table.lock().unwrap().variables[name])
    }

    fn rows(&self) -> usize {
        self.table.lock().unwrap().rows.len()
    }
}

/// A text as the player reads it: the spaces that hold a number together look
/// like others, and the mark that opens the score is not seen.
fn as_read(text: &str) -> String {
    text.replace('\u{a0}', " ").replace('\u{2060}', "")
}

fn in_columns(variables: &Variables) -> String {
    ["Level points", "Level best", "Score", "Gap"]
        .map(|name| variables.get(name).map_or("", String::as_str))
        .map(as_read)
        .join(" | ")
}

fn text_of(settings: &Map, key: &str) -> String {
    match settings.get(key) {
        Some(Value::String(text)) => text.to_string(),
        other => panic!("{key} holds {other:?}"),
    }
}

// -- the check ---------------------------------------------------------------

fn main() {
    let mut settings = Map::new();
    settings.insert("points_mode".into(), Value::Bool(true));
    settings.insert("chosen_by_the_player".into(), Value::I64(42));

    println!("A first game, that dies in level 11");
    let mut first = Session::open(settings);
    first.starts_a_game();
    first.wins(1_000);
    first.enters("xml_adventure", 10);
    first.wins(4_500);
    first.enters("xml_deepnight", 34);
    first.wins(300);
    first.enters("xml_adventure", 11);
    first.wins(200);
    first.dies();
    assert_eq!(first.rows(), 3);
    assert_eq!(first.row(0), "1 000 | - | 1 000 | -");
    assert_eq!(first.row(1), "4 500 | - | 5 500 | -");
    assert_eq!(first.row(2), "300 | - | 5 800 | -");
    assert_eq!(first.now(), "200 | - | 6 000 | -");
    let saved = first.closes();

    // @spec points.store::the-other-settings-stay
    println!("What the splits file holds");
    assert!(matches!(saved.get("points_mode"), Some(Value::Bool(true))));
    assert!(matches!(
        saved.get("chosen_by_the_player"),
        Some(Value::I64(42))
    ));
    assert_eq!(
        text_of(&saved, "points_record"),
        "v1 total=6000 xml_adventure:0=1000 xml_adventure:10=5500 xml_deepnight:34=5800 end"
    );
    assert_eq!(
        text_of(&saved, "points_bests"),
        "v1 xml_adventure:0=1000 xml_adventure:10=4500 xml_deepnight:34=300 end"
    );

    println!("LiveSplit opened again, and a better game");
    let mut second = Session::open(saved);
    second.starts_a_game();
    second.wins(1_250);
    second.enters("xml_adventure", 10);
    second.wins(4_000);
    second.enters("xml_adventure", 13);
    second.wins(2_000);
    second.enters("xml_adventure", 14);
    second.dies();
    assert_eq!(second.rows(), 5);
    assert_eq!(second.shown("Game"), "Partie terminée : nouveau record, +1 250");
    assert_eq!(second.row(0), "1 250 | 1 000 | 1 250 | +250");
    assert_eq!(second.row(1), "4 000 | 4 500 | 5 250 | −500");
    assert_eq!(second.row(2), " |  |  | ");
    assert_eq!(second.row(3), " |  |  | ");
    assert_eq!(second.row(4), "2 000 | - | 7 250 | -");

    println!("Another game empties the table, and makes no record");
    second.starts_a_game();
    second.wins(10);
    second.dies();
    assert_eq!(second.rows(), 0);
    assert_eq!(second.now(), "10 | 1 250 | 10 | −1 240");
    let saved = second.closes();
    assert!(text_of(&saved, "points_record").starts_with("v1 total=7250 "));

    println!("The mode off: a race, and no points");
    let mut race = Session::open(Map::new());
    race.starts_a_game();
    race.wins(1_000);
    race.enters("xml_adventure", 10);
    assert_eq!(race.rows(), 1);
    assert_eq!(race.now(), " |  |  | ");
    assert!(race.closes().get("points_record").is_none());

    println!("PASS");
}
