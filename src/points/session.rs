//! A session of LiveSplit: one game after the other, for a time or for points.

use alloc::vec::Vec;

use hammerfest_core::{Actions, Command, Policy, State, TimerState};

use crate::display::Variable;
use crate::game::PointsGame;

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
}

impl Session {
    pub fn new() -> Self {
        Self::default()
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
                self.points = (chosen_mode() == Mode::Points).then(PointsGame::default);
            }
            self.current_game.follow(&state);
        }

        let actions = self.policy.tick(timer, read);
        let mut orders: Vec<Order> = actions.commands().iter().map(Order::Timer).collect();
        if let (Some(points), Some(state)) = (&mut self.points, read) {
            points.read(&state);
            orders.extend(points.variables().into_iter().map(Order::Show));
        }
        Turn { actions, orders }
    }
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
