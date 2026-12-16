//! What a player keeps from one game to the next.

use hammerfest_core::Level;

use crate::by_level::PointsByLevel;
use crate::game::FIRST_LEVEL;
use crate::storage::OtherFormat;

/// One whole game: the best, when it is kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub total: i64,
    pub totals_on_leaving: PointsByLevel,
}

impl Record {
    /// The points the record won in a level it left.
    ///
    /// `None` on a level it jumped over, never reached or died in. `None` too
    /// on its first level when that is not where a game starts: the module
    /// found that game in the middle.
    ///
    /// @spec points::the-gap-is-at-the-same-level
    pub fn points_won_in(&self, level: Level) -> Option<i64> {
        let mut total_on_entering = (level == FIRST_LEVEL).then_some(0);
        for (left, total) in self.totals_on_leaving.iter() {
            if left == level {
                return Some(total - total_on_entering?);
            }
            total_on_entering = Some(total);
        }
        None
    }
}

/// The points one game won in one level it left.
pub struct LevelWon {
    pub level: Level,
    pub points: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub record: Option<Record>,
    /// The most points ever won in each level, in any game.
    pub bests: PointsByLevel,
    /// What the file holds and this version cannot read.
    pub other_format: OtherFormat,
}

impl Kept {
    /// @spec points::the-best-of-each-level-is-kept
    pub fn best_falls_to(&self, won: &LevelWon) -> bool {
        self.bests
            .get(won.level)
            .is_none_or(|best| won.points > best)
    }

    /// On a tie, the latest game wins. A first game needs one point: a game at
    /// 0 is nothing to beat.
    ///
    /// @spec points::the-record-is-the-highest-total
    /// @spec points::a-game-that-ends-can-be-the-record
    pub fn record_falls_to(&self, game: &Record) -> bool {
        match &self.record {
            Some(record) => game.total >= record.total,
            None => game.total > 0,
        }
    }
}
