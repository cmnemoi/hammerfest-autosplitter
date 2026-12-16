//! What is kept, as the texts of a splits file.
//!
//! ```text
//! v1 total=80000 xml_adventure:0=1200 xml_deepnight:34=3400 end
//! v1 xml_adventure:0=1500 end
//! ```
//!
//! The first is the record, the second the bests. A player may open the file,
//! so the texts are plain words. They end by a word of their own: without it,
//! the text was cut, and its last number may have lost digits.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use hammerfest_core::{Level, World};

use crate::by_level::PointsByLevel;
use crate::kept::{Kept, Record};

/// The texts of a splits file. `None` is a text the file does not hold, or one
/// that must not be written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stored {
    pub record: Option<String>,
    pub bests: Option<String>,
}

/// The texts another version of the module wrote, a later one most likely. They are neither read nor
/// overwritten.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OtherFormat {
    record: bool,
    bests: bool,
}

const VERSION: u32 = 1;
const TOTAL: &str = "total";
const END: &str = "end";

impl Kept {
    /// @spec points::what-is-kept-survives-a-restart
    pub fn read(stored: &Stored) -> Self {
        let record = Text::read(stored.record.as_deref());
        let bests = Text::read(stored.bests.as_deref());
        Self {
            record: record.entries().and_then(read_record),
            bests: bests.entries().map(read_levels).unwrap_or_default(),
            other_format: OtherFormat {
                record: matches!(record, Text::OfAnotherVersion),
                bests: matches!(bests, Text::OfAnotherVersion),
            },
        }
    }

    pub fn written(&self) -> Stored {
        let record = self.record.as_ref().filter(|_| !self.other_format.record);
        let bests = (!self.other_format.bests).then_some(&self.bests);
        Stored {
            record: record.map(|record| {
                let total = format!(" {TOTAL}={}", record.total);
                written(&total, &record.totals_on_leaving)
            }),
            bests: bests.map(|bests| written("", bests)),
        }
    }
}

fn written(first_words: &str, points_by_level: &PointsByLevel) -> String {
    let mut text = format!("v{VERSION}{first_words}");
    for (level, points) in points_by_level.iter() {
        text += &format!(" {}:{}={points}", level.world.set_name(), level.id);
    }
    text + " " + END
}

enum Text<'a> {
    Entries(Vec<(&'a str, &'a str)>),
    OfAnotherVersion,
    Unreadable,
}

impl<'a> Text<'a> {
    fn read(text: Option<&'a str>) -> Self {
        let mut words: Vec<&str> = text.unwrap_or_default().split_whitespace().collect();
        // The end word, or the one a cut may have damaged.
        let last_word = words.pop();
        let version = words
            .first()
            .copied()
            .or(last_word)
            .and_then(|word| word.strip_prefix('v')?.parse::<u32>().ok());
        match version {
            Some(VERSION) => Self::Entries(
                words
                    .iter()
                    .filter_map(|word| word.split_once('='))
                    .collect(),
            ),
            Some(_) => Self::OfAnotherVersion,
            _ => Self::Unreadable,
        }
    }

    fn entries(&self) -> Option<&[(&'a str, &'a str)]> {
        match self {
            Self::Entries(entries) => Some(entries),
            Self::OfAnotherVersion | Self::Unreadable => None,
        }
    }
}

fn read_record(entries: &[(&str, &str)]) -> Option<Record> {
    let (_, total) = entries.iter().find(|(name, _)| *name == TOTAL)?;
    Some(Record {
        total: total.parse().ok()?,
        totals_on_leaving: read_levels(entries),
    })
}

/// The entries that name a level and its points. The others are ignored.
fn read_levels(entries: &[(&str, &str)]) -> PointsByLevel {
    entries
        .iter()
        .filter_map(|(name, points)| Some((read_level(name)?, points.parse().ok()?)))
        .collect()
}

fn read_level(name: &str) -> Option<Level> {
    let (set_name, id) = name.split_once(':')?;
    Some(Level::new(
        World::from_set_name(set_name)?,
        id.parse().ok()?,
    ))
}
