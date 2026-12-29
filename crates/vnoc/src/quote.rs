//! A location as a shell takes it (docs/43 §4.1). The CLI's text output prints keys, and a person or an agent pastes them into a shell, where the `<`
//! and `>` of `<S as Display>::fmt` redirect and can create or empty a file.
//!
//! For text a person or an agent reads, and for a command wherever it is, `--json` included: it is there to be run. A location by itself in `--json`,
//! `--format` or a file V-NOC writes is as it is.

use std::borrow::Cow;

/// `text` as one argument of a command line: unchanged when no shell reads any of it; else in double quotes, which `cmd`, PowerShell and the Unix
/// shells all take; in single quotes when it holds what a shell still reads between double quotes.
pub fn shell(text: &str) -> Cow<'_, str> {
    // at the start only: a comment, a home folder, zsh's `=command`, PowerShell's splat
    let read = text.starts_with(['#', '~', '=', '@'])
        || text.contains(|c: char| c.is_whitespace() || "<>|&;()$`\\\"'*?[]{}!^,".contains(c));
    if !read {
        Cow::Borrowed(text)
    } else if text.contains(['$', '`', '"', '\\', '!']) {
        // a `'` cannot stand between single quotes: close them, write it, open them again
        Cow::Owned(format!("'{}'", text.replace('\'', "'\\''")))
    } else {
        Cow::Owned(format!("\"{text}\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_location_no_shell_reads_is_printed_as_it_is() {
        for text in [
            "src/a.py::Order.place",
            "src/a.py::retry#2",
            "src/a.ts::Cart.#total",
            "src/a.rs::LocationKey::new",
            "src/my-dir/a_b.v2.ts::f",
            "src/a.py:12",
            "node_modules/x@1.0/a.ts::f=",
        ] {
            assert_eq!(shell(text), text);
        }
    }

    #[test]
    fn a_location_a_shell_reads_is_quoted() {
        assert_eq!(
            shell("src/a.rs::<S as Display>::fmt"),
            "\"src/a.rs::<S as Display>::fmt\""
        );
        assert_eq!(shell("app/[id]/page.tsx"), "\"app/[id]/page.tsx\"");
        assert_eq!(
            shell("a.py::retry.<locals>.one"),
            "\"a.py::retry.<locals>.one\""
        );
        assert_eq!(shell("#notes/a.py"), "\"#notes/a.py\"");
        assert_eq!(shell("a.rs::impl !Send for S"), "'a.rs::impl !Send for S'");
        assert_eq!(shell("a.ts::C.\"a b\""), "'a.ts::C.\"a b\"'");
        assert_eq!(shell("it's $1.py"), "'it'\\''s $1.py'");
    }

    /// What a real shell makes of the printed form: the text again, and no file beside it (`<S as Display>` unquoted reads `S` and writes a file).
    #[cfg(unix)]
    #[test]
    fn a_shell_reads_a_printed_key_back_and_creates_nothing() {
        let dir = std::env::temp_dir().join(format!("vnoc-quote-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        crate::testdir::remove_at_end(&dir);
        for key in [
            "src/a.rs::<S as Display>::fmt",
            "src/a.rs::impl !Send for S",
            "src/a.rs::<&[T] as T>::m",
            "src/a.rs::S<{N > 1}>::m",
            "src/it's.rs::<fn(u8) -> u8 as T>::m",
            "a.ts::C.\"$x `y` \\z\"",
        ] {
            let out = std::process::Command::new("sh")
                .arg("-c")
                .arg(format!("printf %s {}", shell(key)))
                .current_dir(&dir)
                .output()
                .unwrap();
            assert!(out.status.success(), "{key}: {out:?}");
            assert_eq!(String::from_utf8_lossy(&out.stdout), key);
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    }
}
