//! The process itself: its name, its module, its heap.

use std::ffi::c_void;
use std::io::{stdin, stdout, BufRead, Write};
use std::os::fd::AsRawFd;
use std::{env, fs, io, ptr, slice};

use crate::ruffle_heap::RuffleDesktopHeap;
use crate::scenarios::{World, WrittenHeap};

/// Larger than any heap written here.
const HEAP_SIZE: usize = 1 << 20;

const READ: i32 = 1;
const WRITE: i32 = 2;
const PRIVATE: i32 = 0x02;
const AT_THIS_ADDRESS: i32 = 0x10_0000; // MAP_FIXED_NOREPLACE
const ANONYMOUS: i32 = 0x20;

extern "C" {
    fn mmap(
        address: *mut c_void,
        length: usize,
        protection: i32,
        flags: i32,
        file: i32,
        offset: i64,
    ) -> *mut c_void;
}

fn map(address: u64, length: usize, protection: i32, flags: i32, file: i32) {
    let wanted = ptr::without_provenance_mut(address as usize);
    // SAFETY: the kernel refuses an address that is already taken.
    let mapped = unsafe {
        mmap(
            wanted,
            length,
            protection,
            flags | PRIVATE | AT_THIS_ADDRESS,
            file,
            0,
        )
    };
    assert_eq!(mapped, wanted, "{}", io::Error::last_os_error());
}

type Heap = (u64, Vec<u8>);

/// The heap, then the module with the vtables it cites.
fn bytes_of(world: World<RuffleDesktopHeap>) -> (Heap, Heap) {
    let regions = world.build().written.memory().regions;
    let [heap, module] = regions.try_into().ok().expect("a heap and a module");
    (heap, module)
}

fn world_of(line: &str) -> World<RuffleDesktopHeap> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let ["game", set_name, level, score, frame_timer, duration, is_over] = words[..] else {
        return World::default().with_nothing_in_it();
    };
    let number = |word: &str| word.parse::<i64>().expect("a number");
    let world = World::default()
        .with_a_manager_and_a_game()
        .in_world(String::from(set_name).leak())
        .at_level(number(level))
        .with_a_score_of(number(score))
        .with_frame_timer(number(frame_timer))
        .with_game_timer(0)
        .with_duration(number(duration) as f64);
    if is_over == "true" {
        world.that_is_over()
    } else {
        world
    }
}

/// The module is a file called `ruffle`, as the runtime finds a module by the
/// name of its file.
fn load_the_module((address, bytes): &Heap) {
    let folder = env::args().nth(1).expect("a folder for the module");
    let path = format!("{folder}/ruffle");
    fs::write(&path, bytes).expect("the module cannot be written");
    let file = fs::File::open(&path).expect("the module cannot be read");
    map(*address, bytes.len(), READ, 0, file.as_raw_fd());
}

pub fn hold_what_is_told() {
    if env::args().len() < 2 {
        eprintln!("usage: fake-player <folder>, then one state per line");
        return;
    }
    fs::write("/proc/self/comm", "ruffle").expect("the process cannot be renamed");

    let ((heap_address, _), module) = bytes_of(world_of("menus"));
    load_the_module(&module);
    map(heap_address, HEAP_SIZE, READ | WRITE, ANONYMOUS, -1);
    // SAFETY: this range was just mapped, and nothing else points into it.
    let heap = unsafe {
        slice::from_raw_parts_mut(
            ptr::with_exposed_provenance_mut::<u8>(heap_address as usize),
            HEAP_SIZE,
        )
    };

    for line in stdin().lock().lines() {
        let ((_, bytes), _) = bytes_of(world_of(&line.expect("a line of text")));
        heap.fill(0);
        heap[..bytes.len()].copy_from_slice(&bytes);
        println!("done");
        stdout().flush().expect("nobody listens");
    }
}
