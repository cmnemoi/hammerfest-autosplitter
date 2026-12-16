//! The points mode: what a player who plays for points sees and keeps.
//!
//! The rules are in [the spec](../../docs/specs/points-mode.md). Like the
//! core, this crate reads no process and talks to no timer: a [`Session`]
//! receives what the game says, and answers a list of [`Order`]s.

#![no_std]

extern crate alloc;

mod by_level;
mod display;
mod game;
mod kept;
mod session;
mod storage;

pub use by_level::PointsByLevel;
pub use display::Variable;
pub use kept::{Kept, Record};
pub use session::{Mode, Order, Session, Turn};
pub use storage::{OtherFormat, Stored};
