//! Points, level by level.

use alloc::vec::Vec;

use hammerfest_core::Level;

/// One number of points for each level that has one, in the order the levels
/// came.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointsByLevel(Vec<(Level, i64)>);

impl PointsByLevel {
    pub fn get(&self, level: Level) -> Option<i64> {
        self.iter()
            .find(|(known, _)| *known == level)
            .map(|(_, points)| points)
    }

    /// Gives a level its points, in place of the ones it had.
    pub fn set(&mut self, level: Level, points: i64) {
        match self.0.iter_mut().find(|(known, _)| *known == level) {
            Some((_, known_points)) => *known_points = points,
            None => self.0.push((level, points)),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Level, i64)> + '_ {
        self.0.iter().copied()
    }
}

impl FromIterator<(Level, i64)> for PointsByLevel {
    fn from_iter<Entries: IntoIterator<Item = (Level, i64)>>(entries: Entries) -> Self {
        let mut points_by_level = Self::default();
        for (level, points) in entries {
            points_by_level.set(level, points);
        }
        points_by_level
    }
}
