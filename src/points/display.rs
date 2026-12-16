//! What LiveSplit shows of the points, as text.

use alloc::format;
use alloc::string::{String, ToString};

/// A named text LiveSplit can show beside the timer, or in a column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variable {
    pub name: &'static str,
    pub text: String,
}

/// Where a game stands, and what it did to the record.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Playing,
    /// Nothing to compare: no point, or a score that was never read.
    Over,
    OverWithAFirstRecord,
    /// The final total, less the one of the record.
    OverAgainstARecord(i64),
}

impl Variable {
    /// @spec points::the-layout-colours-and-enlarges
    pub fn score(total: Option<i64>) -> Self {
        Self {
            name: "Score",
            text: format!("{SHOWN_LARGE}{}", points_or_dash(total)),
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
            text: points.map_or_else(|| UNKNOWN.to_string(), signed),
        }
    }

    /// In French, as most of the players are: LiveSplit tells no module the
    /// language of its user.
    pub fn game(progress: Progress) -> Self {
        Self {
            name: "Game",
            text: match progress {
                Progress::Playing => "Partie en cours".to_string(),
                Progress::Over => "Partie terminée".to_string(),
                Progress::OverWithAFirstRecord => "Partie terminée : premier record".to_string(),
                Progress::OverAgainstARecord(0) => "Partie terminée : record égalé".to_string(),
                Progress::OverAgainstARecord(ahead) if ahead > 0 => {
                    format!("Partie terminée : nouveau record, {}", signed(ahead))
                }
                Progress::OverAgainstARecord(behind) => {
                    format!("Partie terminée : record manqué, {}", signed(behind))
                }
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
/// Opens the score, and is not seen: a word joiner. It tells the font of the
/// layout to show the number as large as a timer. A space would not do, since
/// LiveSplit One cuts the ones that open a text.
const SHOWN_LARGE: char = '\u{2060}';
/// Between two groups of digits. The font of the layout gives one colour to a
/// whole number, and a plain space would end it.
const NO_BREAK_SPACE: char = '\u{a0}';
const DIGITS_IN_A_GROUP: usize = 3;

fn points_or_dash(points: Option<i64>) -> String {
    points.map_or_else(|| UNKNOWN.to_string(), spaced)
}

/// The same, with a `+` in front of points ahead.
fn signed(points: i64) -> String {
    if points > 0 {
        format!("+{}", spaced(points))
    } else {
        spaced(points)
    }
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
            text.push(NO_BREAK_SPACE);
        }
        text.push(digit);
    }
    text
}
