//! A session of LiveSplit: one game after the other, for a time or for points.

use alloc::vec::Vec;

use hammerfest_core::{Actions, Command, GameEnd, GameEvent, Policy, State, TimerState};

use crate::display::Variable;
use crate::game::PointsGame;
use crate::kept::Kept;
use crate::storage::Stored;

/// What the player plays for. A setting says it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Race,
    Points,
}

/// One thing to ask of LiveSplit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Timer(Command),
    Show(Variable),
    /// Write these texts in the splits file.
    Save(Stored),
}

/// What one tick decided.
#[derive(Debug)]
pub struct Turn {
    /// What the timer policy decided.
    pub actions: Actions,
    /// What to ask of LiveSplit, in this order.
    pub orders: Vec<Order>,
}

#[derive(Default)]
pub struct Session {
    policy: Policy,
    current_game: CurrentGame,
    /// `None` in a race.
    points: Option<PointsGame>,
    kept: Kept,
}

impl Session {
    pub fn new(kept: Kept) -> Self {
        Self {
            kept,
            ..Self::default()
        }
    }

    /// The record, and what else outlives a game.
    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    /// One tick. `read` is `None` when no game could be read.
    ///
    /// `chosen_mode` is asked when a game starts, and never in between.
    ///
    /// @spec points::the-mode-is-a-choice
    pub fn tick(
        &mut self,
        timer: TimerState,
        read: Option<State>,
        chosen_mode: impl FnOnce() -> Mode,
    ) -> Turn {
        if let Some(state) = read {
            if self.current_game.gives_way_to(&state) {
                self.start_a_game(chosen_mode());
            }
            self.current_game.follow(&state);
        }

        let actions = self.policy.tick(timer, read);
        let orders = match (&mut self.points, read) {
            (Some(points), Some(state)) if !points.is_over() => {
                play_for_points(points, &mut self.kept, &state, &actions)
            }
            _ => timer_orders(&actions),
        };
        Turn { actions, orders }
    }

    fn start_a_game(&mut self, mode: Mode) {
        let (game_end, points) = match mode {
            Mode::Race => (GameEnd::ResetsTheTimer, None),
            Mode::Points => (
                GameEnd::KeepsTheTable,
                Some(PointsGame::against(self.kept.record.clone())),
            ),
        };
        self.policy.set_game_end(game_end);
        self.points = points;
    }
}

fn timer_orders(actions: &Actions) -> Vec<Order> {
    actions.commands().iter().map(Order::Timer).collect()
}

/// A split copies the variables into the row it closes. So the level left is
/// shown before the timer is asked anything, and the level entered after.
fn play_for_points(
    points: &mut PointsGame,
    kept: &mut Kept,
    state: &State,
    actions: &Actions,
) -> Vec<Order> {
    let mut orders = Vec::new();
    let mut is_to_save = false;

    points.read(state);
    if let Some(event) = actions.event {
        if leaves_a_level(event) {
            points.leave_the_level();
            orders.extend(points.closing_variables().into_iter().map(Order::Show));
            is_to_save |= keep_the_best(points, kept);
        }
        points.follow(event, state, &kept.bests);
    }
    orders.extend(timer_orders(actions));
    orders.extend(points.current_variables().into_iter().map(Order::Show));
    if points.is_over() {
        is_to_save |= keep_the_record(points, kept);
    }

    if is_to_save {
        orders.push(Order::Save(kept.written()));
    }
    orders
}

fn leaves_a_level(event: GameEvent) -> bool {
    matches!(
        event,
        GameEvent::LevelCrossed { .. } | GameEvent::ElevatorEntered
    )
}

/// Says whether the level just left has a new best.
fn keep_the_best(points: &PointsGame, kept: &mut Kept) -> bool {
    let Some(won) = points.level_won().filter(|won| kept.best_falls_to(won)) else {
        return false;
    };
    kept.bests.set(won.level, won.points);
    true
}

/// Says whether the game is the new record.
fn keep_the_record(points: &PointsGame, kept: &mut Kept) -> bool {
    let Some(game) = points
        .as_a_record()
        .filter(|game| kept.record_falls_to(game))
    else {
        return false;
    };
    kept.record = Some(game);
    true
}

/// What tells one game from the next.
#[derive(Default)]
struct CurrentGame {
    /// `GameMode.duration` at the last reading, or `None` before any game.
    duration_ms: Option<i64>,
    is_over: bool,
}

impl CurrentGame {
    /// Is this the state of another game?
    ///
    /// `GameMode.duration` only grows inside a game, and each game starts it
    /// again from zero. So the same game found again after a moment without a
    /// reading is still the same game.
    fn gives_way_to(&self, state: &State) -> bool {
        let Some(duration_ms) = self.duration_ms else {
            return true;
        };
        let comes_back_to_life = self.is_over && !state.game_over;
        comes_back_to_life || state.duration_ms < duration_ms
    }

    fn follow(&mut self, state: &State) {
        self.duration_ms = Some(state.duration_ms);
        self.is_over = state.game_over;
    }
}
