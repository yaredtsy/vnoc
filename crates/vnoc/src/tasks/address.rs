//! The address of a node a touch names, planned or real (`docs/29-tasks/model/01-task-and-touch.md` §3, `model/02` §6): `path::name`, or a path for
//! a file or a folder. It is read with [`node_ref`](crate::node_ref), as a person pastes it; what a task adds is the rules of an address that may
//! not exist yet: the path is a [`RepoPath`], the name is one a driver could give, and the kind and the address agree.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use vnoc_domain::{RepoPath, RepoPathError};

use crate::node_ref::{self, NodeRef};

/// What a node is: `kind` in a touch.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Kind {
    Function,
    Class,
    File,
    Folder,
    /// a word a newer V-NOC wrote, kept as it is
    Other(String),
}

impl Kind {
    pub fn parse(word: &str) -> Kind {
        match word {
            "function" => Kind::Function,
            "class" => Kind::Class,
            "file" => Kind::File,
            "folder" => Kind::Folder,
            other => Kind::Other(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Kind::Function => "function",
            Kind::Class => "class",
            Kind::File => "file",
            Kind::Folder => "folder",
            Kind::Other(word) => word,
        }
    }
}

impl Serialize for Kind {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Kind {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Kind::parse(&String::deserialize(d)?))
    }
}

/// Why a text is not an address.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AddressError {
    #[error("`{0}` is a file and a line, or an ID: an address is `path::name`, or a path")]
    NotAnAddress(String),
    #[error("`{0}` has `::` and no name after it: a file is its path alone")]
    EmptyName(String),
    #[error("the name in `{0}` has a line break, a second `::`, or ends in `#`")]
    BadName(String),
    #[error("`{text}`: {why}")]
    Path { text: String, why: RepoPathError },
}

/// A node's address: a path in the project, and for a function or a class the name in that file. `app/discounts.py::find_discount`; `app/models.py::OrderRequest.total`;
/// `app/discounts.py` and `app/discounts` have no name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Address {
    pub path: RepoPath,
    pub name: Option<String>,
}

impl Address {
    /// Reads `app/a.py::C.m`, `app/a.py`, `app/` (a folder: the last `/` is not kept). A `\` in the path is read as `/` and never written. Refused: a
    /// name that is empty (`a.py::`), a path with `..`, an absolute path, a file and a line, an ID.
    pub fn parse(text: &str) -> Result<Address, AddressError> {
        let (path, name) = match node_ref::parse(text) {
            Some(NodeRef::Location { path, rest }) => {
                if rest.is_empty() {
                    return Err(AddressError::EmptyName(text.trim().to_string()));
                }
                if rest.contains(['\n', '\r']) || rest.contains("::") || rest.ends_with('#') {
                    return Err(AddressError::BadName(text.trim().to_string()));
                }
                (path, Some(rest))
            }
            Some(NodeRef::Path(path)) => (path, None),
            _ => return Err(AddressError::NotAnAddress(text.to_string())),
        };
        let slashed = path.replace('\\', "/");
        let folder = slashed.strip_suffix('/').unwrap_or(&slashed);
        let path = RepoPath::new(folder).map_err(|why| AddressError::Path {
            text: text.trim().to_string(),
            why,
        })?;
        Ok(Address { path, name })
    }

    /// The address as a shell takes it back, in a line that is offered to be run: bare when nothing in it means anything to a shell, else in single quotes
    /// (`web/api.ts::routes."/posts"` keeps its quotes).
    pub fn typed(&self) -> String {
        let text = self.to_string();
        if text
            .chars()
            .all(|c| c.is_alphanumeric() || "_./:#-@+,=".contains(c))
        {
            text
        } else {
            format!("'{}'", text.replace('\'', "'\\''"))
        }
    }

    /// A function or a class has a name; a file and a folder have none; a kind this version does not know agrees with either.
    pub fn agrees(&self, kind: &Kind) -> bool {
        match kind {
            Kind::Function | Kind::Class => self.name.is_some(),
            Kind::File | Kind::Folder => self.name.is_none(),
            Kind::Other(_) => true,
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.name {
            Some(name) => write!(f, "{}::{name}", self.path),
            None => write!(f, "{}", self.path),
        }
    }
}

impl Serialize for Address {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Address::parse(&String::deserialize(d)?).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> (String, Option<String>) {
        let a = Address::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        (a.path.to_string(), a.name)
    }

    #[test]
    fn the_forms_that_are_addresses() {
        let some = |s: &str| Some(s.to_string());
        let cases = [
            ("app/a.py::C.m", ("app/a.py", some("C.m"))),
            ("app/a.py", ("app/a.py", None)),
            ("app/", ("app", None)),
            ("app", ("app", None)),
            (
                "app/models.py::OrderRequest.total",
                ("app/models.py", some("OrderRequest.total")),
            ),
            ("a.py::f#2", ("a.py", some("f#2"))),
            ("a.ts::C.#secret", ("a.ts", some("C.#secret"))),
            ("a.ts::api.\"my-key\"", ("a.ts", some("api.\"my-key\""))),
            (
                "a.ts::C.[Symbol.iterator]",
                ("a.ts", some("C.[Symbol.iterator]")),
            ),
            (
                "a.py::outer.<locals>.inner",
                ("a.py", some("outer.<locals>.inner")),
            ),
            // a `\` is read as `/`, and is never written
            ("app\\a.py::f", ("app/a.py", some("f"))),
            ("app\\sub\\", ("app/sub", None)),
        ];
        for (text, (path, name)) in cases {
            assert_eq!(read(text), (path.to_string(), name), "{text}");
        }
    }

    #[test]
    fn the_forms_that_are_refused() {
        let cases = [
            ("a.py::", "an empty name"),
            ("../x.py::f", "a path with .."),
            ("../x.py", "a path with .. and no name"),
            ("a/../x.py", ".. inside"),
            ("/etc/passwd", "an absolute path"),
            ("/etc/passwd::f", "an absolute path with a name"),
            ("C:\\x\\a.py", "a Windows drive"),
            ("C:/x/a.py", "a drive with slashes"),
            ("", "nothing"),
            ("   ", "white space"),
            ("a.py:12", "a file and a line"),
            ("0Q8V5W4T2F7KX9M3B6D1RZ4H7K", "a node's ID"),
            ("a.py::f::g", "a second ::"),
            ("a.py::f#", "a name that ends in #"),
            ("a.py::f\ng", "a line break in the name"),
            ("::f", "no path"),
            ("a//b.py", "an empty segment"),
        ];
        for (text, what) in cases {
            assert!(Address::parse(text).is_err(), "{what}: {text:?}");
        }
    }

    #[test]
    fn an_address_prints_with_a_slash_and_without_the_folders_last_one() {
        for (text, printed) in [
            ("app/a.py::C.m", "app/a.py::C.m"),
            ("app/", "app"),
            ("app\\a.py", "app/a.py"),
            ("app\\a.py::f", "app/a.py::f"),
        ] {
            assert_eq!(Address::parse(text).unwrap().to_string(), printed);
        }
        let a = Address::parse("app/a.py::f").unwrap();
        assert_eq!(serde_json::to_string(&a).unwrap(), r#""app/a.py::f""#);
        assert_eq!(
            serde_json::from_str::<Address>(r#""app\\a.py::f""#).unwrap(),
            a
        );
        assert!(serde_json::from_str::<Address>(r#""../a.py""#).is_err());
    }

    #[test]
    fn a_kind_and_an_address_agree_when_a_function_or_a_class_has_a_name_and_a_file_or_a_folder_has_none()
     {
        let named = Address::parse("a.py::f").unwrap();
        let bare = Address::parse("a.py").unwrap();
        for (kind, with_name, without) in [
            (Kind::Function, true, false),
            (Kind::Class, true, false),
            (Kind::File, false, true),
            (Kind::Folder, false, true),
            (Kind::Other("module".into()), true, true),
        ] {
            assert_eq!(named.agrees(&kind), with_name, "{kind:?} with a name");
            assert_eq!(bare.agrees(&kind), without, "{kind:?} with none");
        }
    }

    #[test]
    fn a_kind_is_a_word_and_a_word_this_version_does_not_know_is_kept() {
        for word in ["function", "class", "file", "folder", "module"] {
            let kind = Kind::parse(word);
            assert_eq!(kind.as_str(), word);
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(serde_json::from_str::<Kind>(&json).unwrap(), kind);
        }
        assert_eq!(Kind::parse("module"), Kind::Other("module".into()));
    }
}
