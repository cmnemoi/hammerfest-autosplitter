//! LiveSplit, as the orders drive it: a timer, its variables, its table.
//!
//! It holds the rules read in `TimerModel.cs` and in `livesplit-core`: a split
//! copies every variable into the segment it closes, a skip and a reset clear
//! them.

use std::collections::BTreeMap;

use hammerfest_core::{Command, TimerState};
use hammerfest_points::{Order, Stored, Variable};

pub type Variables = BTreeMap<&'static str, String>;

/// A text as the player reads it: one space looks like another, and the mark
/// that opens the score is not seen.
pub fn as_read(text: &str) -> String {
    text.replace('\u{a0}', " ").replace('\u{2060}', "")
}

pub struct LiveSplit {
    segments: usize,
    pub state: TimerState,
    pub variables: Variables,
    pub rows: Vec<Variables>,
    /// Everything it was asked, in order.
    pub orders: Vec<Order>,
    pub saves: usize,
    pub splits_file: Stored,
}

impl LiveSplit {
    pub fn with_segments(segments: usize) -> Self {
        Self {
            segments,
            state: TimerState::NotRunning,
            variables: Variables::new(),
            rows: Vec::new(),
            orders: Vec::new(),
            saves: 0,
            splits_file: Stored::default(),
        }
    }

    pub fn obey(&mut self, order: Order) {
        self.orders.push(order.clone());
        match order {
            Order::Show(Variable { name, text }) => {
                self.variables.insert(name, text);
            }
            Order::Timer(command) => self.run(command),
            Order::Save(texts) => {
                self.saves += 1;
                self.splits_file = Stored {
                    record: texts.record.or(self.splits_file.record.take()),
                    bests: texts.bests.or(self.splits_file.bests.take()),
                };
            }
        }
    }

    pub fn reset(&mut self) {
        self.run(Command::Reset);
    }

    fn run(&mut self, command: Command) {
        match command {
            Command::Reset => {
                self.state = TimerState::NotRunning;
                self.rows.clear();
            }
            Command::Start if self.state == TimerState::NotRunning => {
                self.state = TimerState::Running;
            }
            Command::Split if self.state == TimerState::Running => {
                self.close_the_segment(self.variables.clone());
            }
            // LiveSplit refuses to skip the last segment.
            Command::SkipSplit
                if self.state == TimerState::Running && self.rows.len() + 1 < self.segments =>
            {
                self.close_the_segment(Variables::new());
            }
            _ => {}
        }
    }

    fn close_the_segment(&mut self, variables: Variables) {
        self.rows.push(variables);
        if self.rows.len() == self.segments {
            self.state = TimerState::Ended;
        }
    }
}
