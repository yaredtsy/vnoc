//! What the conformance test reads.

use std::fmt;

/// Adds two numbers.
/// ID: 3RGJ87CMS6TK775XRJV8BW977Y
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

const SMILE: &str = "x 😀";

macro_rules! twice {
    ($e:expr) => {
        $e + $e
    };
}

pub struct S {
    total: u32,
}

impl S {
    #[cfg(unix)]
    pub fn bump(&mut self) {
        self.total += twice!(1);
    }
}

impl S {
    #[cfg(not(unix))]
    pub fn bump(&mut self, by: u32) {
        fn clamp(v: u32) -> u32 {
            v.min(10)
        }
        self.total += clamp(by);
    }
}

impl fmt::Display for S {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.total)
    }
}
