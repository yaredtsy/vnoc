//! For the tests of `tasks/`: a temp folder, and git run to make a repository and a worktree. **Only the tests run git**: the code under test never
//! does (`build/01` §2).

use std::path::{Path, PathBuf};
use std::process::Command;

/// A folder of its own, with its real path (`/private/var/…` on macOS, `C:\…` on Windows), removed when the test ends.
pub fn fresh(label: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vnoc-tasks-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    crate::testdir::remove_at_end(&d);
    std::fs::create_dir_all(&d).unwrap();
    real(&d)
}

pub fn real(path: &Path) -> PathBuf {
    dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Runs git in `repo`, with no configuration of the machine read and the search for a repository stopped at `ceiling`. The output, or what went wrong.
pub fn try_git(ceiling: &Path, repo: &Path, args: &[&str]) -> Result<String, String> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", null)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .env("GIT_CEILING_DIRECTORIES", ceiling)
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

pub fn git(ceiling: &Path, repo: &Path, args: &[&str]) -> String {
    try_git(ceiling, repo, args)
        .unwrap_or_else(|e| panic!("git {args:?} in {}: {e}", repo.display()))
}

/// A repository with one commit.
pub fn repo(ceiling: &Path, dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    git(ceiling, dir, &["init", "-q", "-b", "main"]);
    commit_file(ceiling, dir, "a.txt");
}

pub fn commit_file(ceiling: &Path, repo: &Path, name: &str) {
    std::fs::write(repo.join(name), format!("{name}\n")).unwrap();
    git(ceiling, repo, &["add", name]);
    git(ceiling, repo, &["commit", "-q", "-m", name]);
}
