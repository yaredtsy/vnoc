//! A task's id (`docs/29-tasks/storage/02-the-files.md` §1): four characters of `0-9a-z` without `l`, `o`, `i`, `u`, so that it is no word and no
//! look-alike. Five or six only after a clash. It is the name of the task's folder, and what an agent is given.

use std::collections::HashSet;
use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// The thirty-two characters an id is made of: `0-9` and `a-z` without `i`, `l`, `o`, `u`.
const ALPHABET: &[u8] = b"0123456789abcdefghjkmnpqrstvwxyz";
const MIN_LEN: usize = 4;
const MAX_LEN: usize = 6;
/// How many draws of one length before the next length is tried: a clash is rare, and a longer id is the answer to it.
const DRAWS_PER_LENGTH: usize = 32;

/// What is not an id.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a task id: four to six characters of 0-9 and a-z, without i, l, o and u")]
pub struct IdError(String);

/// A task's id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaskId(String);

impl TaskId {
    pub fn parse(text: &str) -> Result<TaskId, IdError> {
        let ok = (MIN_LEN..=MAX_LEN).contains(&text.len())
            && text.bytes().all(|b| ALPHABET.contains(&b));
        if ok {
            Ok(TaskId(text.to_string()))
        } else {
            Err(IdError(text.to_string()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A new id that is not in `taken`: four characters, and five or six only after a clash. Random: from the operating system's seed.
    pub fn new(taken: &HashSet<TaskId>) -> TaskId {
        TaskId::new_with(taken, random)
    }

    /// [`TaskId::new`] with the source of randomness given, so that a test can make a clash.
    pub fn new_with(taken: &HashSet<TaskId>, mut random: impl FnMut() -> u64) -> TaskId {
        for len in MIN_LEN..=MAX_LEN {
            for _ in 0..DRAWS_PER_LENGTH {
                let id = draw(len, &mut random);
                if !taken.contains(&id) {
                    return id;
                }
            }
        }
        // six characters are a billion ids: this is never reached by a plan that fits in a folder, and it ends all the same
        loop {
            let id = draw(MAX_LEN, &mut random);
            if !taken.contains(&id) {
                return id;
            }
        }
    }
}

fn draw(len: usize, random: &mut impl FnMut() -> u64) -> TaskId {
    let mut bits = random();
    let text: String = (0..len)
        .map(|_| {
            let c = ALPHABET[(bits & 31) as usize] as char;
            bits >>= 5;
            c
        })
        .collect();
    TaskId(text)
}

/// 64 random bits: `RandomState` is seeded by the operating system, differently for every one made.
fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for TaskId {
    type Err = IdError;
    fn from_str(text: &str) -> Result<TaskId, IdError> {
        TaskId::parse(text)
    }
}

impl Serialize for TaskId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for TaskId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        TaskId::parse(&text).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_forms_that_parse_and_those_that_do_not() {
        for ok in ["k7f3", "0000", "zzzz", "k7f3a", "k7f3ab", "2b0k"] {
            assert_eq!(TaskId::parse(ok).unwrap().as_str(), ok, "{ok}");
        }
        let bad = [
            ("", "empty"),
            ("k7f", "three characters"),
            ("k7f3abc", "seven characters"),
            ("k7fl", "an l"),
            ("k7fo", "an o"),
            ("k7fi", "an i"),
            ("k7fu", "a u"),
            ("K7F3", "capitals"),
            ("k7-3", "a dash"),
            ("k7 3", "a space"),
            ("k7f3\n", "a line end"),
            ("../a", "a path"),
            ("k7f\u{e9}", "a letter with an accent"),
        ];
        for (text, what) in bad {
            assert!(TaskId::parse(text).is_err(), "{what}: {text:?}");
        }
    }

    #[test]
    fn a_new_id_is_never_a_taken_one() {
        let mut taken = HashSet::new();
        while taken.len() < 1000 {
            let id = TaskId::new(&taken);
            assert!(taken.insert(id));
        }
        for _ in 0..10_000 {
            let id = TaskId::new(&taken);
            assert!(!taken.contains(&id));
            assert_eq!(
                id.as_str().len(),
                4,
                "a clash is rare: four characters are enough"
            );
            assert_eq!(TaskId::parse(id.as_str()).unwrap(), id);
        }
    }

    #[test]
    fn the_id_grows_after_a_clash_and_only_then() {
        // a source that gives the same bits every time: every draw of four characters is the one that is taken
        let same = || 0x0123_4567_89ab_cdef_u64;
        let first = TaskId::new_with(&HashSet::new(), same);
        assert_eq!(first.as_str().len(), 4);
        let taken: HashSet<TaskId> = [first.clone()].into();
        let second = TaskId::new_with(&taken, same);
        assert_eq!(second.as_str().len(), 5);
        assert!(
            second.as_str().starts_with(first.as_str()),
            "the same bits, one more character"
        );
        let taken: HashSet<TaskId> = [first, second.clone()].into();
        let third = TaskId::new_with(&taken, same);
        assert_eq!(third.as_str().len(), 6);
        assert!(third.as_str().starts_with(second.as_str()));
    }

    #[test]
    fn an_id_is_a_json_string_and_a_bad_one_is_refused() {
        let id = TaskId::parse("k7f3").unwrap();
        assert_eq!(serde_json::to_string(&id).unwrap(), r#""k7f3""#);
        assert_eq!(serde_json::from_str::<TaskId>(r#""k7f3""#).unwrap(), id);
        assert!(serde_json::from_str::<TaskId>(r#""nope!""#).is_err());
        assert!(serde_json::from_str::<TaskId>("7").is_err());
    }
}
