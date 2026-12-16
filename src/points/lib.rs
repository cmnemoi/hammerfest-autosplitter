//! The points mode: what a player who plays for points sees and keeps.
//!
//! The rules are in [the spec](../../docs/specs/points-mode.md). Like the
//! core, this crate reads no process and talks to no timer: a [`Session`]
//! receives what the game says, and answers a list of [`Order`]s.

#![no_std]

extern crate alloc;

mod display;
mod game;
mod session;

pub use display::Variable;
pub use session::{Mode, Order, Session, Turn};
