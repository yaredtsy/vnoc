//! Every thread that calls `rust_syntax` is spawned here, with a stack of 64 MiB.
//!
//! A stack overflow is not a panic: it aborts the process, so one deeply nested file would take the driver down for every file. The analyzer
//! measured 14 MiB at 10,000 nested levels and asks a driver for 64 MiB (docs/43 §4.6): the size is address space, not memory, until the stack
//! grows.
//!
//! This is one of the two settings. The engine also makes a thread by itself (it frees parse trees there, and freeing recurses over the tree's
//! depth), which only `RUST_MIN_STACK` reaches: `main` sets it first thing. `tests/stack.rs` outlines the chains that need each.

use std::io;
use std::thread::{Builder, JoinHandle};

/// The stack of every analyzer thread, in bytes. `main` says the same number to `RUST_MIN_STACK`.
pub const ANALYZER_STACK: usize = 64 << 20;

/// `std::thread::spawn`, with the analyzer's stack. The one way this driver starts a thread that may call the analyzer; an `Err` is a thread the
/// system would not give (the caller answers the request with an error).
pub fn spawn<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> io::Result<JoinHandle<T>> {
    Builder::new()
        .name(name.to_string())
        .stack_size(ANALYZER_STACK)
        .spawn(work)
}
