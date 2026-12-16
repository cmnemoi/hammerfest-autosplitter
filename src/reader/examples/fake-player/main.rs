//! A process that looks like Ruffle for Linux, and holds the memory it is
//! told to hold.
//!
//! The end-to-end check of the points mode reads it through the real runtime:
//! see `src/harness/points.rs`. It runs no game. Each line it receives is a
//! state of the game, which it writes in the bytes of Ruffle with the heap
//! writer of the reader's tests, and then it answers `done`. So nothing moves
//! while the module reads.
//!
//! ```text
//! menus
//! game <world> <level> <score> <frame timer> <duration> <is over>
//! ```

// The heap writers serve a hundred tests, and this program uses a few.
#![allow(dead_code, unused_imports, unused_macros)]

extern crate alloc;

#[path = "../../tests/reader/memory_contract.rs"]
mod memory_contract;
#[path = "../../tests/reader/pepper_flash_heap.rs"]
mod pepper_flash_heap;
#[path = "../../tests/reader/ruffle_heap.rs"]
mod ruffle_heap;
#[path = "../../tests/reader/scenarios.rs"]
mod scenarios;

#[cfg(target_os = "linux")]
mod linux;

fn main() {
    #[cfg(target_os = "linux")]
    linux::hold_what_is_told();
    #[cfg(not(target_os = "linux"))]
    eprintln!("this process looks like Ruffle for Linux, and runs there only");
}
