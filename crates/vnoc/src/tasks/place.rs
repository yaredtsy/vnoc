//! Where the store is, and where this worktree's `here.toml` is (`docs/29-tasks/storage/01-where-it-lives.md` §2, `build/03` TK2).
//!
//! The store is a plain folder inside git's **common folder**, so that every worktree of a clone reaches the same one. It is found by **reading
//! files only**: no git process, here or for it (`build/01` §2). The five rules, in order:
//!
//! 0. the opened folder itself holds `HEAD`, `objects/` and `refs/` (a bare repository): the common folder is the opened folder;
//! 1. the nearest folder at or above it with a `.git` entry is the project's root ([`Project::git_root`]);
//! 2. `.git` is a folder: the common folder is that folder;
//! 3. `.git` is a file `gitdir: <path>`: when `<path>/commondir` exists (a linked worktree) the common folder is `<path>/<its text>`; with none (a
//!    submodule) it is `<path>`. A `<path>` or a `commondir` that points at nothing is **refused**, with the reason (`PlaceError`);
//! 4. no `.git` anywhere: [`Place::NoGit`], the store is `<opened folder>/.vnoc/local/tasks/`.
//!
//! This is the only file that knows where the store is (`build/01` §3).

use std::fs;
use std::path::{Path, PathBuf};

use crate::project::Project;

/// Where tasks are kept, for one opened folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// Inside a git repository, a worktree of one, or a bare one.
    Git {
        /// git's common folder: the store is `<common>/vnoc/tasks/`
        common: PathBuf,
        /// this worktree's own git folder: `.git` of the main checkout, `.git/worktrees/<name>` of a linked one. The bare folder when opened on itself
        own: PathBuf,
        /// the working folder of the main checkout, by reading (`None` for a bare repository)
        main: Option<PathBuf>,
        /// the opened folder is a bare repository (rule 0)
        bare: bool,
    },
    /// No `.git` anywhere: one checkout, one folder is enough.
    NoGit {
        /// the opened folder
        root: PathBuf,
    },
}

/// Why a place could not be found.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlaceError {
    /// the git folder a `.git` file (or a worktree's `commondir`) names is not there: the main repository was moved or deleted
    #[error(
        "{what} points at {}, which is not there. The tasks of this repository are kept in its git folder: restore it, or fix {}",
        points_at.display(), dot_git.display()
    )]
    Nothing {
        dot_git: PathBuf,
        points_at: PathBuf,
        what: &'static str,
    },
    /// a `.git` file with no `gitdir:` line in it
    #[error("{} is a file with no `gitdir:` line in it: it does not say where the git folder is", dot_git.display())]
    NoGitdir { dot_git: PathBuf },
    #[error("{} cannot be read: {why}", dot_git.display())]
    Unreadable { dot_git: PathBuf, why: String },
}

/// A path as the system says it is (`C:\…` and not `\\?\C:\…` on Windows); the path itself when it cannot be resolved.
fn real(path: &Path) -> PathBuf {
    dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// A bare repository's own folder holds `HEAD`, `objects/` and `refs/`; a working folder does not.
fn is_bare_folder(dir: &Path) -> bool {
    dir.join("HEAD").is_file() && dir.join("objects").is_dir() && dir.join("refs").is_dir()
}

impl Place {
    /// The place of the project that was opened. Reads files only. A `.git` that is there and points at nothing is **refused** with the reason
    /// ([`PlaceError`]), and nothing is made: a store put elsewhere would be a second store, and one made in a git folder that is not there would
    /// make that folder.
    pub fn find(project: &Project) -> Result<Place, PlaceError> {
        let opened = project.open_dir();
        if is_bare_folder(opened) {
            let common = real(opened);
            return Ok(Place::Git {
                own: common.clone(),
                common,
                main: None,
                bare: true,
            });
        }
        let root = project.git_root();
        match Place::from_dot_git(root)? {
            Some(place) => Ok(place),
            None => Ok(Place::NoGit {
                root: opened.to_path_buf(),
            }),
        }
    }

    /// `None`: no `.git` entry (rule 4).
    fn from_dot_git(root: &Path) -> Result<Option<Place>, PlaceError> {
        let dot_git = root.join(".git");
        let (own, common) = if dot_git.is_dir() {
            (real(&dot_git), real(&dot_git))
        } else {
            let text = match fs::read_to_string(&dot_git) {
                Ok(text) => text,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(e) => {
                    return Err(PlaceError::Unreadable {
                        dot_git,
                        why: e.to_string(),
                    });
                }
            };
            let Some(target) = text
                .lines()
                .find_map(|l| l.trim().strip_prefix("gitdir:"))
                .map(str::trim)
            else {
                return Err(PlaceError::NoGitdir { dot_git });
            };
            let own = real(&root.join(target));
            if !own.is_dir() {
                return Err(PlaceError::Nothing {
                    dot_git,
                    points_at: root.join(target),
                    what: "`.git`",
                });
            }
            match fs::read_to_string(own.join("commondir")) {
                Ok(text) => {
                    let pointer = own.join(text.trim());
                    let common = real(&pointer);
                    if !common.is_dir() {
                        return Err(PlaceError::Nothing {
                            dot_git: own.join("commondir"),
                            points_at: pointer,
                            what: "`commondir`",
                        });
                    }
                    (own, common)
                }
                // a submodule: no commondir, its own git folder is the common one
                Err(_) => (own.clone(), own),
            }
        };
        let main = main_checkout(&common);
        Ok(Some(Place::Git {
            common,
            own,
            main,
            bare: false,
        }))
    }

    /// The store: the folder of `store.toml`, `rev`, `lock` and `tasks/`.
    pub fn store_dir(&self) -> PathBuf {
        match self {
            Place::Git { common, .. } => common.join("vnoc").join("tasks"),
            Place::NoGit { root } => root.join(".vnoc").join("local").join("tasks"),
        }
    }

    /// This worktree's `here.toml`: in its own git folder, which git removes with the worktree. With no git: `.vnoc/local/tasks-here.toml`.
    pub fn here_file(&self) -> PathBuf {
        match self {
            Place::Git { own, .. } => own.join("vnoc").join("here.toml"),
            Place::NoGit { root } => root.join(".vnoc").join("local").join("tasks-here.toml"),
        }
    }

    /// The working folder of the main checkout, by reading files. `None` for a bare repository, and where no git is.
    pub fn main_checkout(&self) -> Option<&Path> {
        match self {
            Place::Git { main, .. } => main.as_deref(),
            Place::NoGit { .. } => None,
        }
    }

    /// The opened folder is a bare repository: it has the store its worktrees have, and no files of its own.
    pub fn is_bare(&self) -> bool {
        matches!(self, Place::Git { bare: true, .. })
    }

    /// Git's common folder; `None` where no git is.
    pub fn common_dir(&self) -> Option<&Path> {
        match self {
            Place::Git { common, .. } => Some(common),
            Place::NoGit { .. } => None,
        }
    }

    /// The folder the project's `.vnoc/` is in, when the place has no git (`vnoc init` makes it there).
    pub fn no_git_root(&self) -> Option<&Path> {
        match self {
            Place::NoGit { root } => Some(root),
            Place::Git { .. } => None,
        }
    }
}

/// The main checkout from the common folder, by reading: its parent when the common folder is named `.git`. A submodule's git folder says where
/// its working folder is (`worktree = …` in its `config`). A bare repository's says nothing: no main checkout.
fn main_checkout(common: &Path) -> Option<PathBuf> {
    if common.file_name().is_some_and(|n| n == ".git") {
        return common.parent().map(Path::to_path_buf);
    }
    let config = fs::read_to_string(common.join("config")).ok()?;
    // `worktree = …`, and not `worktreeConfig = …`
    let target = config.lines().find_map(|l| {
        let rest = l.trim().strip_prefix("worktree")?;
        Some(rest.trim_start().strip_prefix('=')?.trim())
    })?;
    Some(real(&common.join(target)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::testgit::{commit_file, fresh, git, real, repo, try_git};

    fn place_of(dir: &Path) -> Place {
        Place::find(&Project::open(dir).unwrap()).unwrap()
    }

    /// **[check]** `Project::open` opens a bare folder (`storage/01` §2, rule 0): it asks for a folder and walks up for a `.git`, and a bare folder has
    /// none, so it is its own root. No change outside `tasks/` is needed.
    #[test]
    fn project_open_opens_a_bare_folder() {
        let root = fresh("bare-open");
        let bare = root.join("only.git");
        std::fs::create_dir_all(&bare).unwrap();
        git(&root, &bare, &["init", "-q", "--bare"]);
        let project = Project::open(&bare).unwrap();
        assert_eq!(project.git_root(), bare.as_path());
        assert_eq!(project.prefix(), "");
        let place = Place::find(&project).unwrap();
        assert!(place.is_bare());
        assert_eq!(place.main_checkout(), None);
        assert_eq!(place.store_dir(), bare.join("vnoc").join("tasks"));
        assert_eq!(place.here_file(), bare.join("vnoc").join("here.toml"));
    }

    /// A bare folder inside a repository (a `.git` further up): rule 0 comes first, and the store is the bare folder's, not the outer repository's.
    #[test]
    fn a_bare_folder_inside_a_repository_is_still_bare() {
        let root = fresh("bare-inside");
        let outer = root.join("outer");
        repo(&root, &outer);
        let bare = outer.join("vendor.git");
        std::fs::create_dir_all(&bare).unwrap();
        git(&root, &bare, &["init", "-q", "--bare"]);
        let project = Project::open(&bare).unwrap();
        assert_eq!(
            project.git_root(),
            outer.as_path(),
            "Project::open walks up"
        );
        let place = Place::find(&project).unwrap();
        assert!(place.is_bare());
        assert_eq!(place.store_dir(), bare.join("vnoc").join("tasks"));
    }

    struct Kinds {
        root: PathBuf,
        main: PathBuf,
        linked: PathBuf,
        linked2: PathBuf,
        submodule: PathBuf,
        bare: PathBuf,
        bare_wt: PathBuf,
        nogit: PathBuf,
        nocommit: PathBuf,
    }

    fn kinds(label: &str) -> Kinds {
        let root = fresh(label);
        let main = root.join("main");
        repo(&root, &main);
        let linked = root.join("linked");
        git(
            &root,
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "wt1",
                linked.to_str().unwrap(),
            ],
        );
        let linked2 = root.join("linked2");
        git(
            &root,
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "wt2",
                linked2.to_str().unwrap(),
            ],
        );
        let subsrc = root.join("subsrc");
        repo(&root, &subsrc);
        let parent = root.join("parent");
        repo(&root, &parent);
        git(
            &root,
            &parent,
            &[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                "-q",
                subsrc.to_str().unwrap(),
                "sub",
            ],
        );
        let bare = root.join("bare.git");
        git(
            &root,
            &root,
            &[
                "clone",
                "-q",
                "--bare",
                main.to_str().unwrap(),
                bare.to_str().unwrap(),
            ],
        );
        let bare_wt = root.join("bare-wt");
        git(
            &root,
            &bare,
            &["worktree", "add", "-q", bare_wt.to_str().unwrap()],
        );
        let nogit = root.join("nogit");
        std::fs::create_dir_all(&nogit).unwrap();
        let nocommit = root.join("nocommit");
        std::fs::create_dir_all(&nocommit).unwrap();
        git(&root, &nocommit, &["init", "-q", "-b", "main"]);
        Kinds {
            submodule: parent.join("sub"),
            root,
            main,
            linked,
            linked2,
            bare,
            bare_wt,
            nogit,
            nocommit,
        }
    }

    fn git_path(root: &Path, dir: &Path, arg: &str) -> PathBuf {
        let out = git(root, dir, &["rev-parse", "--path-format=absolute", arg]);
        real(Path::new(out.trim()))
    }

    /// The six cases of TK0 check 1: the folder read from files is the one git says, for each kind that has a git folder.
    #[test]
    fn the_six_cases_give_the_folder_git_gives() {
        let k = kinds("six");
        for (label, dir) in [
            ("main checkout", &k.main),
            ("linked worktree", &k.linked),
            ("second linked worktree", &k.linked2),
            ("submodule", &k.submodule),
            ("worktree of a bare repository", &k.bare_wt),
            ("repository with no commit", &k.nocommit),
        ] {
            let place = place_of(dir);
            let Place::Git {
                common,
                own,
                main,
                bare,
            } = &place
            else {
                panic!("{label}: no git found");
            };
            assert!(!bare, "{label}");
            assert_eq!(
                *common,
                git_path(&k.root, dir, "--git-common-dir"),
                "{label}: common"
            );
            assert_eq!(*own, git_path(&k.root, dir, "--git-dir"), "{label}: own");
            assert_eq!(
                place.store_dir(),
                common.join("vnoc").join("tasks"),
                "{label}"
            );
            assert_eq!(
                place.here_file(),
                own.join("vnoc").join("here.toml"),
                "{label}"
            );
            // the main checkout: git's first worktree (a submodule lists its git folder: the toplevel answers there; a bare repository has none)
            let listed = git(&k.root, dir, &["worktree", "list", "--porcelain"]);
            let first = listed
                .lines()
                .next()
                .unwrap()
                .strip_prefix("worktree ")
                .unwrap();
            let is_bare = listed.lines().nth(1) == Some("bare");
            let expected = if is_bare {
                None
            } else if real(Path::new(first)) == *common {
                Some(real(Path::new(
                    git(&k.root, dir, &["rev-parse", "--show-toplevel"]).trim(),
                )))
            } else {
                Some(real(Path::new(first)))
            };
            assert_eq!(*main, expected, "{label}: main checkout");
        }
        // the three that share one clone share one store
        let store = place_of(&k.main).store_dir();
        assert_eq!(place_of(&k.linked).store_dir(), store);
        assert_eq!(place_of(&k.linked2).store_dir(), store);
        // the worktree of a bare repository has the bare folder's store, and the bare folder opened on its own has it too (rule 0)
        let bare_store = place_of(&k.bare_wt).store_dir();
        assert_eq!(bare_store, real(&k.bare).join("vnoc").join("tasks"));
        let bare = place_of(&k.bare);
        assert!(bare.is_bare());
        assert_eq!(bare.store_dir(), bare_store);
        assert_eq!(place_of(&k.bare_wt).main_checkout(), None);
        // the submodule is its own project, with its own folder
        assert_ne!(place_of(&k.submodule).store_dir(), store);
    }

    #[test]
    fn with_no_git_the_store_is_under_vnoc_local() {
        let k = kinds("nogit");
        let place = place_of(&k.nogit);
        assert_eq!(
            place,
            Place::NoGit {
                root: k.nogit.clone()
            }
        );
        assert_eq!(place.store_dir(), k.nogit.join(".vnoc/local/tasks"));
        assert_eq!(
            place.here_file(),
            k.nogit.join(".vnoc/local/tasks-here.toml")
        );
        assert_eq!(place.main_checkout(), None);
        assert!(!place.is_bare());
        // git agrees there is nothing here
        assert!(try_git(&k.root, &k.nogit, &["rev-parse", "--git-common-dir"]).is_err());
    }

    #[test]
    fn here_toml_is_in_the_worktrees_own_git_folder_and_goes_with_it() {
        let k = kinds("here");
        let place = place_of(&k.linked);
        let Place::Git { own, common, .. } = &place else {
            panic!()
        };
        assert_ne!(own, common, "a linked worktree has a git folder of its own");
        assert!(own.starts_with(common.join("worktrees")));
        let here = place.here_file();
        std::fs::create_dir_all(here.parent().unwrap()).unwrap();
        std::fs::write(&here, "who = \"claude-A\"\n").unwrap();
        let store = place.store_dir();
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join("x"), "x").unwrap();
        // the main checkout's is another file
        assert_ne!(place_of(&k.main).here_file(), here);
        git(
            &k.root,
            &k.main,
            &["worktree", "remove", "--force", k.linked.to_str().unwrap()],
        );
        assert!(
            !here.exists(),
            "git removed the worktree's git folder, and here.toml with it"
        );
        assert!(store.join("x").is_file(), "the store is untouched");
        // the other worktree is untouched, and its place is as before
        assert_eq!(place_of(&k.linked2).store_dir(), store);
    }

    /// TK2a: TK2 read these as no git, which put the store in `.vnoc/local/tasks/` of a repository whose tasks were in its git folder. They are refused
    /// with the reason, and nothing is made.
    #[test]
    fn a_dot_git_that_points_nowhere_is_refused_with_the_reason_and_nothing_is_made() {
        let root = fresh("broken");
        let refused = |dir: &Path| Place::find(&Project::open(dir).unwrap()).unwrap_err();
        let nothing_made = |dir: &Path| {
            let names: Vec<_> = std::fs::read_dir(dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert_eq!(names, [".git"], "nothing was made in {}", dir.display());
        };
        // a `gitdir:` at nothing
        let a = root.join("a");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::write(
            a.join(".git"),
            "gitdir: ../nowhere/.git/worktrees/a
",
        )
        .unwrap();
        let error = refused(&a);
        assert!(
            matches!(error, PlaceError::Nothing { what: "`.git`", .. }),
            "{error:?}"
        );
        let text = error.to_string();
        assert!(
            text.contains("points at")
                && text.contains("nowhere")
                && text.contains("which is not there"),
            "{text}"
        );
        nothing_made(&a);
        // a file with no `gitdir:` line
        let b = root.join("b");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join(".git"), "not a pointer at all\n").unwrap();
        assert!(matches!(refused(&b), PlaceError::NoGitdir { .. }));
        nothing_made(&b);
    }

    /// A linked worktree whose main repository was moved away: its `.git` file points at a git folder that is not there. A worktree whose `commondir`
    /// points nowhere is the other half of the same rule.
    #[test]
    fn a_worktree_whose_main_repository_is_gone_is_refused() {
        let root = fresh("gone");
        let main = root.join("main");
        repo(&root, &main);
        let linked = root.join("linked");
        git(
            &root,
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "wt",
                linked.to_str().unwrap(),
            ],
        );
        let place = place_of(&linked);
        let Place::Git { own, .. } = &place else {
            panic!()
        };
        // the common folder is not where the worktree says
        let commondir = own.join("commondir");
        std::fs::write(&commondir, "../../../elsewhere/.git\n").unwrap();
        let error = Place::find(&Project::open(&linked).unwrap()).unwrap_err();
        assert!(
            matches!(
                error,
                PlaceError::Nothing {
                    what: "`commondir`",
                    ..
                }
            ),
            "{error:?}"
        );
        assert!(error.to_string().contains("elsewhere"), "{error}");
        // the whole main repository moved: the worktree's `.git` file points at nothing
        std::fs::write(&commondir, "../..\n").unwrap();
        std::fs::rename(&main, root.join("moved")).unwrap();
        let error = Place::find(&Project::open(&linked).unwrap()).unwrap_err();
        assert!(
            matches!(error, PlaceError::Nothing { what: "`.git`", .. }),
            "{error:?}"
        );
        assert!(!linked.join(".vnoc").exists());
    }

    #[test]
    fn a_subfolder_of_the_repository_has_the_repositorys_store() {
        let root = fresh("subfolder");
        let main = root.join("main");
        repo(&root, &main);
        std::fs::create_dir_all(main.join("services/api")).unwrap();
        commit_file(&root, &main, "b.txt");
        assert_eq!(
            place_of(&main.join("services/api")).store_dir(),
            place_of(&main).store_dir()
        );
    }

    /// No process is started by the code that finds the place, keeps the store, or reads `here.toml` (`build/01` §2).
    #[test]
    fn the_code_starts_no_process() {
        let needle = concat!("std::pro", "cess");
        let needle_command = concat!("Comm", "and::new");
        for (name, source) in [
            ("place.rs", include_str!("place.rs")),
            ("store.rs", include_str!("store.rs")),
            ("here.rs", include_str!("here.rs")),
        ] {
            let code = source.split("#[cfg(test)]").next().unwrap();
            assert!(!code.contains(needle), "{name}");
            assert!(!code.contains(needle_command), "{name}");
        }
    }
}
