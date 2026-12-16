//! What a player keeps from one game to the next.

use crate::by_level::PointsByLevel;

/// One whole game: the best, when it is kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub total: i64,
    pub totals_on_leaving: PointsByLevel,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub record: Option<Record>,
}

impl Kept {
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
