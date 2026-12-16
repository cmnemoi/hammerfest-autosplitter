//! One game played for points.

use alloc::vec::Vec;

use hammerfest_core::{GameEvent, Level, State, World};

use crate::by_level::PointsByLevel;
use crate::display::Variable;
use crate::kept::Record;

/// The level where every game starts, at 0 points.
const FIRST_LEVEL: Level = Level::new(World::Adventure, 0);

#[derive(Default)]
pub struct PointsGame {
    total: Total,
    /// The row of the table the player is filling, once they are on a level.
    row: Option<Row>,
    totals_on_leaving: PointsByLevel,
    is_over: bool,
}

impl PointsGame {
    /// The elevator ends a game, and so does a game over. What the game says
    /// past that point is not followed any more.
    pub fn is_over(&self) -> bool {
        self.is_over
    }

    /// Reads the game, up to the last point won in the level the player
    /// leaves.
    pub fn read(&mut self, state: &State) {
        self.total.read(state.score);
        self.is_over = state.game_over;
        self.give_the_total_to_its_level(state);
    }

    /// The player leaves their level, and its points are final.
    pub fn leave_the_level(&mut self) {
        let Some(row) = &self.row else {
            return;
        };
        if let Some(total) = row.total {
            self.totals_on_leaving.set(row.level, total);
        }
    }

    /// This game, as a record would hold it. `None` when no score was read.
    pub fn as_a_record(&self) -> Option<Record> {
        Some(Record {
            total: self.total.believed?,
            totals_on_leaving: self.totals_on_leaving.clone(),
        })
    }

    /// Moves the player. The total of a level they left does not change any
    /// more, and the count of the next one starts from it.
    ///
    /// @spec points::a-level-holds-the-points-won-in-it
    pub fn follow(&mut self, event: GameEvent, state: &State) {
        match event {
            GameEvent::LevelCrossed { entered } => {
                let total_left = self.row.as_ref().and_then(|row| row.total);
                self.row = Some(Row::opened(entered, total_left));
            }
            GameEvent::PlacedOn(level) => match &mut self.row {
                Some(row) => row.level = level,
                None => self.row = Some(Row::found(level, self.total.believed)),
            },
            GameEvent::ElevatorEntered => self.is_over = true,
        }
        self.give_the_total_to_its_level(state);
    }

    /// What the row says when its split closes it.
    pub fn closing_variables(&self) -> Vec<Variable> {
        self.variables(self.row.as_ref().and_then(|row| row.total))
    }

    /// What the player sees now.
    pub fn current_variables(&self) -> Vec<Variable> {
        self.variables(self.total.believed)
    }

    fn variables(&self, score: Option<i64>) -> Vec<Variable> {
        let level_points = self.row.as_ref().and_then(Row::points);
        [Variable::score(score), Variable::level_points(level_points)].into()
    }

    /// A total read on another level than the one of the row is kept aside:
    /// the crossing is not confirmed yet, and those points go to the level
    /// entered.
    fn give_the_total_to_its_level(&mut self, state: &State) {
        if let Some(row) = &mut self.row {
            if row.level == state.level {
                row.total = self.total.believed;
            }
        }
    }
}

/// The score of the game, as far as the readings can be believed.
#[derive(Default)]
struct Total {
    believed: Option<i64>,
    was_lower: bool,
}

impl Total {
    /// A score that goes down must be read twice. The official game never
    /// takes a point back, so one single lower reading is likely false.
    fn read(&mut self, score: Option<i64>) {
        let Some(score) = score else {
            return;
        };
        let is_lower = self.believed.is_some_and(|believed| score < believed);
        if !is_lower || self.was_lower {
            self.believed = Some(score);
        }
        self.was_lower = is_lower;
    }
}

/// A row of the table, from one split to the next.
struct Row {
    level: Level,
    /// `None` when the module found the game after its start.
    total_on_entering: Option<i64>,
    /// The last total read on the level.
    total: Option<i64>,
}

impl Row {
    fn opened(level: Level, total: Option<i64>) -> Self {
        Self {
            level,
            total_on_entering: total,
            total,
        }
    }

    fn found(level: Level, total: Option<i64>) -> Self {
        Self {
            level,
            total_on_entering: (level == FIRST_LEVEL).then_some(0),
            total,
        }
    }

    fn points(&self) -> Option<i64> {
        Some(self.total? - self.total_on_entering?)
    }
}
