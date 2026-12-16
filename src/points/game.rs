//! One game played for points.

use alloc::vec::Vec;

use hammerfest_core::State;

use crate::display::Variable;

#[derive(Default)]
pub struct PointsGame {
    /// The last total read, or `None` before the first one.
    total: Option<i64>,
}

impl PointsGame {
    pub fn read(&mut self, state: &State) {
        self.total = state.score.or(self.total);
    }

    pub fn variables(&self) -> Vec<Variable> {
        [Variable::score(self.total)].into()
    }
}
