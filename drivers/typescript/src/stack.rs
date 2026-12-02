//! Every thread that calls `typescript_syntax` or `typescript_analysis` is spawned here, with a stack of 32 MiB.
//!
//! A stack overflow is not a panic: it aborts the process, so one deeply nested file would take the driver down for every file. A `+` chain of
//! 10 000 terms needs 4 MiB of stack in the parser and the walks over its tree, a chain of 10 000 method calls 8 MiB; `std::thread::spawn`
//! gives 2 MiB. The analyzer measured both and tells a driver to use 32 MiB (four times the larger): the size is address space, not memory, until the
//! stack grows. `tests/stack.rs` of `typescript-analysis` in `language_driver_rs` (H7) has the measurements, and `tests/stack.rs` here outlines
//! both chains through the binary.

use std::io;
use std::thread::{Builder, JoinHandle};

/// The stack of every analyzer thread, in bytes.
pub const ANALYZER_STACK: usize = 32 << 20;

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
