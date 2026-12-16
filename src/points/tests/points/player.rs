//! A player in front of the game and of LiveSplit, and what they see.

use hammerfest_core::{EndSequence, Level, State, World};
use hammerfest_points::{Mode, Session};

use crate::livesplit::{LiveSplit, Variables};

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
        session: Session::new(),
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

impl Player {
    pub fn turns_the_mode_on(mut self) -> Self {
        self.mode = Mode::Points;
        self
    }

    pub fn turns_the_mode_off(mut self) -> Self {
        self.mode = Mode::Race;
        self
    }

    /// The menus, then a game from its first level.
    pub fn starts_a_game(self) -> Self {
        self.waits_in_the_menus().joins_a_game_in(level(0), 0)
    }

    pub fn waits_in_the_menus(mut self) -> Self {
        self.game = None;
        self.plays_for(READINGS_THAT_CONFIRM)
    }

    /// A game the module never saw before, on a level and with a total.
    pub fn joins_a_game_in(self, level: Level, total: i64) -> Self {
        self.finds_a_game(level, Some(total))
    }

    fn finds_a_game(mut self, level: Level, score: Option<i64>) -> Self {
        let chrono_ms = BLACK_SCREEN_MS;
        self.game = Some(State {
            level,
            chrono_ms,
            frame_timer: 1_000 + chrono_ms,
            end_sequence: EndSequence::NONE,
            score,
            ..State::default()
        });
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
            if let Some(state) = &mut self.game {
                state.chrono_ms += TICK_MS;
                state.frame_timer += TICK_MS;
                state.duration_ms += TICK_MS;
            }
        }
        self
    }

    pub fn then_sees(self, name: &str, text: &str) -> Self {
        assert_eq!(
            self.livesplit.variables.get(name).map(String::as_str),
            Some(text),
            "{name}"
        );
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
        assert_eq!(self.row.get(name).map(String::as_str), Some(text), "{name}");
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
}
