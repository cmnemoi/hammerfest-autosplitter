//! A player in front of the game and of LiveSplit, and what they see.

use hammerfest_core::{Command, EndSequence, Level, State, World};
use hammerfest_points::{Kept, Mode, Order, Session};

use crate::livesplit::{as_read, LiveSplit, Variables};

/// Two readings of the game in a row: the policy acts on a level read twice.
const READINGS_THAT_CONFIRM: usize = 2;
const TICK_MS: i64 = 8;
/// What the game spends on a black screen before its first level.
const BLACK_SCREEN_MS: i64 = 550;
const SEGMENTS: usize = 200;

pub struct Player {
    session: Session,
    mode: Mode,
    pub livesplit: LiveSplit,
    /// What the game would say now, or `None` when no game runs.
    game: Option<State>,
}

pub fn a_player() -> Player {
    Player {
        session: Session::new(Kept::default()),
        mode: Mode::Race,
        livesplit: LiveSplit::with_segments(SEGMENTS),
        game: None,
    }
}

pub fn a_player_for_points() -> Player {
    a_player().turns_the_mode_on()
}

pub fn level(id: i64) -> Level {
    Level::new(World::Adventure, id)
}

/// A level of the parallel dimensions of the adventure.
pub fn dimension(id: i64) -> Level {
    Level::new(World::Deepnight, id)
}

/// The state of a game in the frame its first level appears.
fn a_new_game(level: Level, score: Option<i64>) -> State {
    State {
        level,
        chrono_ms: BLACK_SCREEN_MS,
        frame_timer: 1_000 + BLACK_SCREEN_MS,
        end_sequence: EndSequence::NONE,
        score,
        ..State::default()
    }
}

/// The same state, some readings later.
fn after(readings: usize, state: State) -> State {
    let elapsed_ms = readings as i64 * TICK_MS;
    State {
        chrono_ms: state.chrono_ms + elapsed_ms,
        frame_timer: state.frame_timer + elapsed_ms,
        duration_ms: state.duration_ms + elapsed_ms,
        ..state
    }
}

impl Player {
    pub fn turns_the_mode_on(mut self) -> Self {
        self.mode = Mode::Points;
        self
    }

    pub fn turns_the_mode_off(mut self) -> Self {
        self.mode = Mode::Race;
        self
    }

    /// A splits file that already holds something.
    pub fn who_kept(mut self, kept: Kept) -> Self {
        self.session = Session::new(kept);
        self
    }

    pub fn kept(&self) -> &Kept {
        self.session.kept()
    }

    /// LiveSplit is closed, its splits saved, then opened again.
    pub fn opens_livesplit_again(mut self) -> Self {
        let splits_file = self.livesplit.splits_file.clone();
        self.session = Session::new(Kept::read(&splits_file));
        self.livesplit = LiveSplit::with_segments(SEGMENTS);
        self.livesplit.splits_file = splits_file;
        self
    }

    /// A splits file of another length.
    pub fn with_segments(mut self, segments: usize) -> Self {
        self.livesplit = LiveSplit::with_segments(segments);
        self
    }

    pub fn resets_by_hand(mut self) -> Self {
        self.livesplit.reset();
        self
    }

    /// The menus, then a game from its first level.
    pub fn starts_a_game(self) -> Self {
        self.waits_in_the_menus().joins_a_game_in(level(0), 0)
    }

    pub fn waits_in_the_menus(self) -> Self {
        self.waits_without_a_game(READINGS_THAT_CONFIRM)
    }

    pub fn waits_without_a_game(mut self, readings: usize) -> Self {
        self.game = None;
        self.plays_for(readings)
    }

    /// The game runs all the same, and the module does not see it.
    pub fn loses_sight_of_the_game_for(mut self, readings: usize) -> Self {
        let game = self.game.take();
        self = self.plays_for(readings);
        self.game = game.map(|state| after(readings, state));
        self
    }

    /// A game is there, and its first level is not shown yet.
    pub fn waits_behind_a_black_screen(mut self) -> Self {
        for _ in 0..READINGS_THAT_CONFIRM {
            self.game = Some(State {
                locked: true,
                ..a_new_game(level(0), Some(0))
            });
            self = self.plays_for(1);
        }
        self
    }

    pub fn sees_the_first_level_appear(mut self) -> Self {
        self.game = Some(a_new_game(level(0), Some(0)));
        self.plays_for(READINGS_THAT_CONFIRM)
    }

    /// A game the module never saw before, on a level and with a total.
    pub fn joins_a_game_in(self, level: Level, total: i64) -> Self {
        self.finds_a_game(level, Some(total))
    }

    fn finds_a_game(mut self, level: Level, score: Option<i64>) -> Self {
        self.game = Some(a_new_game(level, score));
        self.plays_for(READINGS_THAT_CONFIRM)
    }

    pub fn joins_a_game_without_a_score(self) -> Self {
        self.finds_a_game(level(0), None)
    }

    pub fn has(self, total: i64) -> Self {
        self.game_says(|state| state.score = Some(total))
    }

    pub fn enters(self, level: Level) -> Self {
        self.game_says(|state| state.level = level)
    }

    pub fn dies_for_good(self) -> Self {
        self.sees_the_game_over().waits_in_the_menus()
    }

    pub fn sees_the_game_over(self) -> Self {
        self.game_says(|state| state.game_over = true)
    }

    /// Pauses the game: its clock stops, and the module still reads it.
    pub fn pauses(mut self) -> Self {
        let played_ms = self.game.expect("no game runs").duration_ms;
        for _ in 0..READINGS_THAT_CONFIRM {
            self = self.plays_for(1);
            self.game.as_mut().expect("no game runs").duration_ms = played_ms;
        }
        self
    }

    pub fn takes_the_elevator(self) -> Self {
        self.game_says(|state| {
            state.end_sequence = EndSequence::from_cycles(EndSequence::FULL_CYCLES)
        })
    }

    /// The last points come in the same reading as the elevator.
    pub fn takes_the_elevator_with(self, total: i64) -> Self {
        self.game_says(|state| {
            state.score = Some(total);
            state.end_sequence = EndSequence::from_cycles(EndSequence::FULL_CYCLES);
        })
    }

    /// Nothing moves in the game, its clocks no more than the rest.
    pub fn freezes_for(mut self, readings: usize) -> Self {
        let frozen = self.game;
        for _ in 0..readings {
            self = self.plays_for(1);
            self.game = frozen;
        }
        self
    }

    /// Something changes in the game, and is read one single time.
    pub fn game_says_once(mut self, change: impl FnOnce(&mut State)) -> Self {
        change(self.game.as_mut().expect("no game runs"));
        self.plays_for(1)
    }

    pub fn forgets_the_orders(mut self) -> Self {
        self.livesplit.orders.clear();
        self
    }

    /// Something changes in the game, and the module reads it long enough to
    /// trust it.
    pub fn game_says(mut self, change: impl FnOnce(&mut State)) -> Self {
        change(self.game.as_mut().expect("no game runs"));
        self.plays_for(READINGS_THAT_CONFIRM)
    }

    pub fn plays_for(mut self, readings: usize) -> Self {
        for _ in 0..readings {
            let mode = self.mode;
            let turn = self.session.tick(self.livesplit.state, self.game, || mode);
            for order in turn.orders {
                self.livesplit.obey(order);
            }
            self.game = self.game.map(|state| after(1, state));
        }
        self
    }

    pub fn then_sees(self, name: &str, text: &str) -> Self {
        assert_eq!(
            self.livesplit
                .variables
                .get(name)
                .map(|shown| as_read(shown)),
            Some(text.to_string()),
            "{name}"
        );
        self
    }

    /// The same, to the last invisible character.
    pub fn then_is_sent(self, name: &str, text: &str) -> Self {
        assert_eq!(self.livesplit.variables[name], text, "{name}");
        self
    }

    /// Everything the timer was asked, its clock left out.
    pub fn then_the_timer_was_asked(self, expected: &[Command]) -> Self {
        let asked: Vec<Command> = self
            .livesplit
            .orders
            .iter()
            .filter_map(|order| match order {
                Order::Timer(Command::PauseGameTime | Command::SetGameTime(_)) => None,
                Order::Timer(command) => Some(*command),
                _ => None,
            })
            .collect();
        assert_eq!(asked, expected);
        self
    }

    pub fn then_there_is_no_record(self) -> Self {
        assert_eq!(self.session.kept().record, None);
        self
    }

    pub fn then_the_record_is(self, total: i64) -> Self {
        let record = self.session.kept().record.as_ref().expect("no record");
        assert_eq!(record.total, total);
        self
    }

    /// The total of the record when it left a level, if it ever did.
    pub fn then_the_record_left(self, level: Level, total: Option<i64>) -> Self {
        let record = self.session.kept().record.as_ref().expect("no record");
        assert_eq!(record.totals_on_leaving.get(level), total, "{level:?}");
        self
    }

    pub fn then_the_best_of(self, level: Level, points: Option<i64>) -> Self {
        assert_eq!(self.session.kept().bests.get(level), points, "{level:?}");
        self
    }

    pub fn then_it_was_saved(self, times: usize) -> Self {
        assert_eq!(self.livesplit.saves, times);
        self
    }

    pub fn then_nothing_was_saved(self) -> Self {
        self.then_it_was_saved(0)
    }

    pub fn forgets_the_saves(mut self) -> Self {
        self.livesplit.saves = 0;
        self
    }

    pub fn then_the_table_is_empty(self) -> Self {
        assert!(self.livesplit.rows.is_empty());
        self
    }

    /// The row of one segment, counted from zero.
    pub fn then_row(self, index: usize) -> SeenRow {
        let row = self.livesplit.rows.get(index);
        SeenRow {
            row: row.expect("LiveSplit has no such row").clone(),
            player: self,
        }
    }

    pub fn then_sees_no_points(self) -> Self {
        assert!(self.livesplit.variables.is_empty());
        self
    }
}

/// A row of the table, under the eyes of the player.
pub struct SeenRow {
    row: Variables,
    player: Player,
}

impl SeenRow {
    pub fn shows(self, name: &str, text: &str) -> Self {
        let shown = self.row.get(name).map(|shown| as_read(shown));
        assert_eq!(shown, Some(text.to_string()), "{name}");
        self
    }

    pub fn shows_nothing(self) -> Self {
        assert!(self.row.is_empty(), "{:?}", self.row);
        self
    }

    pub fn then_row(self, index: usize) -> SeenRow {
        self.player.then_row(index)
    }

    pub fn then_sees(self, name: &str, text: &str) -> Player {
        self.player.then_sees(name, text)
    }

    pub fn has(self, total: i64) -> Player {
        self.player.has(total)
    }

    pub fn starts_a_game(self) -> Player {
        self.player.starts_a_game()
    }
}
