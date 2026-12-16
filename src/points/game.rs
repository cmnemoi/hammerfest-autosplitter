//! One game played for points.

use alloc::vec::Vec;

use hammerfest_core::{GameEvent, Level, State, World};

use crate::by_level::PointsByLevel;
use crate::display::{Progress, Variable};
use crate::kept::{LevelWon, Record};

/// The level where every game starts, at 0 points.
pub const FIRST_LEVEL: Level = Level::new(World::Adventure, 0);

#[derive(Default)]
pub struct PointsGame {
    total: Total,
    /// The row of the table the player is filling, once they are on a level.
    row: Option<Row>,
    totals_on_leaving: PointsByLevel,
    /// The record as it stood when the game started.
    record_to_beat: Option<Record>,
    is_over: bool,
}

impl PointsGame {
    pub fn against(record_to_beat: Option<Record>) -> Self {
        Self {
            record_to_beat,
            ..Self::default()
        }
    }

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

    /// The points of the level in progress, less the ones the record won in
    /// the same level.
    ///
    /// @spec points::the-gap-is-at-the-same-level
    fn gap(&self) -> Option<i64> {
        let won = self.level_won()?;
        let record = self.record_to_beat.as_ref()?;
        Some(won.points - record.points_won_in(won.level)?)
    }

    /// @spec points::the-end-of-a-game-is-told
    fn progress(&self) -> Progress {
        if !self.is_over {
            return Progress::Playing;
        }
        let record = self.record_to_beat.as_ref().map(|record| record.total);
        match (self.total.believed, record) {
            (Some(total), Some(record)) => Progress::OverAgainstARecord(total - record),
            (Some(total), None) if total > 0 => Progress::OverWithAFirstRecord,
            _ => Progress::Over,
        }
    }

    /// The points of the level in progress, when they are all known, and all
    /// won in that one level.
    pub fn level_won(&self) -> Option<LevelWon> {
        let row = self.row.as_ref().filter(|row| !row.covers_two_levels)?;
        Some(LevelWon {
            level: row.level,
            points: row.points()?,
        })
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
    pub fn follow(&mut self, event: GameEvent, state: &State, bests: &PointsByLevel) {
        match event {
            GameEvent::LevelCrossed { entered } => {
                let total_left = self.row.as_ref().and_then(|row| row.total);
                self.row = Some(Row::opened(entered, total_left, bests.get(entered)));
            }
            GameEvent::PlacedOn(level) => match &mut self.row {
                Some(row) => {
                    row.covers_two_levels |= row.level != level;
                    row.level = level;
                    row.best_to_beat = bests.get(level);
                }
                None => self.row = Some(Row::found(level, self.total.believed, bests.get(level))),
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
        let row = self.row.as_ref();
        [
            Variable::score(score),
            Variable::level_points(row.and_then(Row::points)),
            Variable::level_best(row.and_then(|row| row.best_to_beat)),
            Variable::gap(self.gap()),
            Variable::game(self.progress()),
        ]
        .into()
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
    /// The best of the level, as it stood when the player entered it.
    best_to_beat: Option<i64>,
    /// A game sent the player back, and no split closed the row.
    covers_two_levels: bool,
}

impl Row {
    fn opened(level: Level, total: Option<i64>, best_to_beat: Option<i64>) -> Self {
        Self {
            level,
            total_on_entering: total,
            total,
            best_to_beat,
            covers_two_levels: false,
        }
    }

    fn found(level: Level, total: Option<i64>, best_to_beat: Option<i64>) -> Self {
        Self {
            total_on_entering: (level == FIRST_LEVEL).then_some(0),
            ..Self::opened(level, total, best_to_beat)
        }
    }

    fn points(&self) -> Option<i64> {
        Some(self.total? - self.total_on_entering?)
    }
}
