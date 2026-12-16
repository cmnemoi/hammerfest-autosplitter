//! What LiveSplit shows of the points, as text.

use alloc::format;
use alloc::string::{String, ToString};

/// A named text LiveSplit can show beside the timer, or in a column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variable {
    pub name: &'static str,
    pub text: String,
}

impl Variable {
    pub fn score(total: Option<i64>) -> Self {
        Self {
            name: "Score",
            text: points_or_dash(total),
        }
    }

    pub fn level_best(points: Option<i64>) -> Self {
        Self {
            name: "Level best",
            text: points_or_dash(points),
        }
    }

    pub fn gap(points: Option<i64>) -> Self {
        Self {
            name: "Gap",
            text: match points {
                Some(ahead) if ahead > 0 => format!("+{}", spaced(ahead)),
                _ => points_or_dash(points),
            },
        }
    }

    pub fn level_points(points: Option<i64>) -> Self {
        Self {
            name: "Level points",
            text: points_or_dash(points),
        }
    }
}

/// What stands for points nobody knows. A `0` would be a lie.
const UNKNOWN: &str = "-";
/// The sign LiveSplit puts in front of a negative time.
const MINUS: char = '−';
const DIGITS_IN_A_GROUP: usize = 3;

fn points_or_dash(points: Option<i64>) -> String {
    points.map_or_else(|| UNKNOWN.to_string(), spaced)
}

/// `1234567` becomes `1 234 567`.
fn spaced(points: i64) -> String {
    let digits = points.unsigned_abs().to_string();
    let mut text = String::new();
    if points < 0 {
        text.push(MINUS);
    }
    for (index, digit) in digits.chars().enumerate() {
        let digits_left = digits.len() - index;
        if index > 0 && digits_left.is_multiple_of(DIGITS_IN_A_GROUP) {
            text.push(' ');
        }
        text.push(digit);
    }
    text
}
