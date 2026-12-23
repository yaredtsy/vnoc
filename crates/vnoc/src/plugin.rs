//! The plugin for Claude Code (`plugins/vnoc-tasks`; `docs/29-tasks/loop/5-build/2-l1.md`, commit 9): the files the binary carries, the one folder
//! on the machine they are written to, and Claude Code's own commands that turn the plugin on for a project and off again. **What Claude Code
//! keeps about its plugins is written by `claude`, never by V-NOC**, with one exception: after an uninstall V-NOC takes its own marketplace out of
//! the project's `.claude/settings.local.json`, since no command of Claude Code takes it from one project alone.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;

use crate::agents::{self, Action, Change, Removal, VERSION};
use crate::userdata::atomic::write_atomic;

pub const NAME: &str = "vnoc-tasks";
pub const MARKETPLACE: &str = "vnoc";
pub const ID: &str = "vnoc-tasks@vnoc";
/// The rule that lets Claude Code open the plugin's skill without asking.
pub const SKILL_RULE: &str = "Skill(vnoc-tasks:work)";
/// Where Claude Code keeps what one user turned on for one project.
pub const SETTINGS: &str = ".claude/settings.local.json";

const MARKETPLACE_JSON: &str = ".claude-plugin/marketplace.json";
const PLUGIN_JSON: &str = "vnoc-tasks/.claude-plugin/plugin.json";

/// Every file of the folder, as it is written: the path inside it, and the text.
pub const FILES: [(&str, &str); 4] = [
    (
        MARKETPLACE_JSON,
        include_str!("../../../plugins/.claude-plugin/marketplace.json"),
    ),
    (
        PLUGIN_JSON,
        include_str!("../../../plugins/vnoc-tasks/.claude-plugin/plugin.json"),
    ),
    (
        "vnoc-tasks/hooks/hooks.json",
        include_str!("../../../plugins/vnoc-tasks/hooks/hooks.json"),
    ),
    (
        "vnoc-tasks/skills/work/SKILL.md",
        include_str!("../../../plugins/vnoc-tasks/skills/work/SKILL.md"),
    ),
];

// ------------------------------------------------------------------------------------------------------------------- the folder

/// Claude Code's configuration folder: `CLAUDE_CONFIG_DIR`, else `~/.claude`.
fn config_dir(home: Option<&Path>) -> Option<PathBuf> {
    match std::env::var_os("CLAUDE_CONFIG_DIR").filter(|v| !v.is_empty()) {
        // a relative one is from the folder the command runs in, as Claude Code reads it
        Some(dir) => std::path::absolute(PathBuf::from(dir)).ok(),
        None => home.map(|h| h.join(".claude")),
    }
}

/// The one folder of the machine the plugin is read from: `vnoc/` in Claude Code's configuration folder.
pub fn folder(home: Option<&Path>) -> Option<PathBuf> {
    config_dir(home).map(|d| d.join(MARKETPLACE))
}

/// A path as the user reads it: `~/…` in the home folder, else as the system writes it.
fn shown(home: Option<&Path>, path: &Path) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rel) => format!("~/{}", rel.to_string_lossy().replace('\\', "/")),
        None => path.to_string_lossy().into_owned(),
    }
}

/// What the folder holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Folder {
    Missing,
    /// this binary's files
    Current,
    Older(String),
    Newer(String),
    /// this version, or none that can be read, and other words
    Changed,
    /// a marketplace that V-NOC did not write
    Foreign,
}

fn json_at(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

pub fn folder_state(folder: &Path) -> Folder {
    let marketplace = folder.join(MARKETPLACE_JSON);
    if marketplace.exists() && json_at(&marketplace).is_none_or(|m| m["owner"]["name"] != "V-NOC") {
        return Folder::Foreign;
    }
    if FILES.iter().all(|(name, _)| !folder.join(name).exists()) {
        return Folder::Missing;
    }
    let version =
        json_at(&folder.join(PLUGIN_JSON)).and_then(|p| p["version"].as_str().map(str::to_string));
    if let Some(version) = version {
        match agents::compare_versions(&version, VERSION) {
            std::cmp::Ordering::Less => return Folder::Older(version),
            std::cmp::Ordering::Greater => return Folder::Newer(version),
            std::cmp::Ordering::Equal => {}
        }
    }
    let same = FILES.iter().all(|(name, text)| {
        std::fs::read_to_string(folder.join(name)).is_ok_and(|t| agents::same_text(&t, text))
    });
    if same {
        Folder::Current
    } else {
        Folder::Changed
    }
}

fn write_folder(folder: &Path) -> io::Result<()> {
    for (name, text) in FILES {
        write_atomic(&folder.join(name), text.as_bytes())?;
    }
    Ok(())
}

/// Takes away the files V-NOC wrote, and each folder that is empty then. Anything else in it stays.
fn delete_folder(folder: &Path) -> io::Result<()> {
    for (name, _) in FILES {
        let path = folder.join(name);
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let mut dir = path.parent();
        while let Some(d) = dir.filter(|d| d.starts_with(folder)) {
            if std::fs::remove_dir(d).is_err() {
                break;
            }
            dir = d.parent();
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------------------------ the programs

/// The program `name` on the `PATH`, as a shell would find it. A relative entry is not looked in: it would run a file of whatever folder this is.
pub fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let names: Vec<String> = if cfg!(windows) {
        ["exe", "cmd", "bat"]
            .iter()
            .map(|e| format!("{name}.{e}"))
            .collect()
    } else {
        vec![name.to_string()]
    };
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
        .find(|p| is_program(p))
}

fn is_program(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

/// One command of `claude`, as it is typed.
fn typed(args: &[OsString]) -> String {
    let mut line = "claude".to_string();
    for arg in args {
        let arg = arg.to_string_lossy();
        if arg.contains([' ', '\'', '"']) {
            line.push_str(&format!(" \"{}\"", arg.replace('"', "\\\"")));
        } else {
            line.push_str(&format!(" {arg}"));
        }
    }
    line
}

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// Runs `claude <args>` in `root` with nothing to read, so that it can ask nothing. Gives what it printed; else why not, in a line.
fn claude(root: &Path, args: &[OsString]) -> Result<String, String> {
    let program = on_path("claude").ok_or("`claude` is not on the PATH")?;
    let out = Command::new(program)
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("`claude` could not be run: {e}"))?;
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(printed);
    }
    let said = String::from_utf8_lossy(&out.stderr);
    let first = said
        .lines()
        .chain(printed.lines())
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map_or_else(|| out.status.to_string(), str::to_string);
    Err(format!("`{}` failed: {first}", typed(args)))
}

/// What is wrong with the `vnoc` the plugin's hooks would run, in a line: there is none on the `PATH`, or it has no `vnoc task`.
fn hooks_warning(run_it: bool) -> Option<String> {
    let Some(found) = on_path("vnoc") else {
        return Some("the plugin's hooks run `vnoc`, and there is none on the PATH: put it there, or they do nothing".to_string());
    };
    let this = std::env::current_exe()
        .ok()
        .and_then(|p| dunce::canonicalize(p).ok());
    if !run_it || dunce::canonicalize(&found).ok() == this {
        return None;
    }
    let has_tasks = Command::new(&found)
        .args(["task", "--help"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    (!has_tasks).then(|| {
        format!(
            "the plugin's hooks run `vnoc` from the PATH, and {} has no `vnoc task`: update it, or they do nothing",
            found.display()
        )
    })
}

// -------------------------------------------------------------------------------------------------------- on and off, and status

/// What is said about the plugin beside the files (`plugin` in `--json`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// Claude Code's commands that are still to run: by hand when `problem` says why V-NOC could not, by V-NOC when this is a dry run
    pub commands: Vec<String>,
    /// why a command of `claude` did not run
    pub problem: Option<String>,
    /// why there is no plugin
    pub note: Option<String>,
    /// the hooks would not find a `vnoc` that can answer them
    pub warning: Option<String>,
}

#[derive(Debug, Default)]
pub struct Done {
    pub actions: Vec<Action>,
    pub report: Report,
}

/// Whether the project's own settings turn the plugin on, and whether they name `folder` as where it is from.
fn settings_of(root: &Path, folder: &Path) -> (bool, bool, bool) {
    let Ok(text) = std::fs::read_to_string(root.join(SETTINGS)) else {
        return (false, false, false);
    };
    let json: serde_json::Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or_default();
    let listed = json["enabledPlugins"].get(ID);
    let ours = json["extraKnownMarketplaces"][MARKETPLACE]["source"]["path"]
        .as_str()
        .is_some_and(|p| Path::new(p) == folder);
    (
        listed.is_some(),
        listed.and_then(serde_json::Value::as_bool) == Some(true),
        ours,
    )
}

fn folder_action(
    home: Option<&Path>,
    folder: &Path,
    change: Change,
    why: Option<String>,
) -> Action {
    Action::plugin(shown(home, folder), folder.to_path_buf(), change, why)
}

fn settings_action(root: &Path, change: Change) -> Action {
    Action::plugin(SETTINGS.to_string(), root.join(SETTINGS), change, None)
}

/// `agent install`: the folder is written, then Claude Code's two commands turn the plugin on for the project at `root`, on this machine alone. A
/// dry run writes nothing, runs nothing, and says what would be run. `claude` missing or failing is said, with the commands: it fails nothing.
pub fn install(root: &Path, home: Option<&Path>, force: bool, dry_run: bool) -> io::Result<Done> {
    let mut done = Done::default();
    let Some(folder) = folder(home) else {
        done.report.problem = Some(
            "Claude Code's configuration folder is not known (neither CLAUDE_CONFIG_DIR nor HOME is set)"
                .to_string(),
        );
        return Ok(done);
    };
    let (change, why, write) = match folder_state(&folder) {
        Folder::Missing => (Change::Create, None, true),
        Folder::Current => (Change::Same, None, false),
        Folder::Older(_) | Folder::Changed => (Change::Replace, None, true),
        Folder::Newer(version) => (
            Change::Leave,
            Some(format!(
                "a newer V-NOC wrote it ({version}; this vnoc is {VERSION})"
            )),
            false,
        ),
        Folder::Foreign if force => (
            Change::Replace,
            Some("it was not written by V-NOC: replaced because of --force".to_string()),
            true,
        ),
        Folder::Foreign => {
            let mut action = folder_action(
                home,
                &folder,
                Change::Leave,
                Some("it was not written by V-NOC; --force replaces it".to_string()),
            );
            action.kept = false;
            done.actions.push(action);
            return Ok(done);
        }
    };
    if write && !dry_run {
        write_folder(&folder)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", folder.display())))?;
    }
    done.actions.push(folder_action(home, &folder, change, why));

    let commands = [
        {
            let mut add = words(&["plugin", "marketplace", "add"]);
            add.push(folder.as_os_str().to_owned());
            add.extend(words(&["--scope", "local"]));
            add
        },
        words(&["plugin", "install", ID, "--scope", "local"]),
    ];
    let (_, on, ours) = settings_of(root, &folder);
    let change = if on && ours {
        Change::Same
    } else {
        Change::AddEntries
    };
    if dry_run {
        done.report.commands = commands.iter().map(|c| typed(c)).collect();
        if on_path("claude").is_none() {
            done.report.problem = Some("`claude` is not on the PATH".to_string());
        } else {
            done.actions.push(settings_action(root, change));
        }
    } else {
        match commands.iter().try_for_each(|c| claude(root, c).map(drop)) {
            Ok(()) => done.actions.push(settings_action(root, change)),
            Err(why) => {
                done.report.problem = Some(why);
                done.report.commands = commands.iter().map(|c| typed(c)).collect();
            }
        }
    }
    done.report.warning = hooks_warning(!dry_run);
    Ok(done)
}

/// `agent remove` in a project: `claude` uninstalls the plugin for this project alone, then V-NOC takes its marketplace out of the project's
/// settings. **Never `marketplace remove`**: it takes the plugin from every project of the machine. The folder stays.
pub fn remove_from_project(root: &Path, home: Option<&Path>) -> io::Result<Done> {
    let mut done = Done::default();
    let Some(folder) = folder(home) else {
        return Ok(done);
    };
    let (listed, _, ours) = settings_of(root, &folder);
    if !listed && !ours {
        return Ok(done);
    }
    if listed {
        let uninstall = words(&["plugin", "uninstall", ID, "--scope", "local"]);
        if let Err(why) = claude(root, &uninstall) {
            done.report.problem = Some(why);
            done.report.commands = vec![typed(&uninstall)];
            return Ok(done);
        }
    }
    let existed = root.join(SETTINGS).exists();
    take_our_keys(root, &folder)?;
    let gone = existed && !root.join(SETTINGS).exists();
    done.actions.push(settings_action(
        root,
        if gone {
            Change::Delete
        } else {
            Change::RemoveEntries
        },
    ));
    Ok(done)
}

/// Takes V-NOC's marketplace, and what Claude Code left empty, out of the project's own settings.
fn take_our_keys(root: &Path, folder: &Path) -> io::Result<()> {
    let path = root.join(SETTINGS);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(());
    };
    let ours = settings_of(root, folder).2;
    // a file that is not JSON is the user's to mend: it is left as it is
    match agents::remove_plugin_keys(&text, ours) {
        Ok(Removal::Rewrite(new)) => write_atomic(&path, new.as_bytes()),
        Ok(Removal::Delete) => std::fs::remove_file(&path),
        Ok(Removal::Nothing) | Err(_) => Ok(()),
    }
}

/// `agent remove --global`: the plugin goes from the machine. `claude` forgets the marketplace, which uninstalls it everywhere, then the folder
/// goes. While `claude` cannot be asked, the folder stays: Claude Code's records would point at nothing.
pub fn remove_from_machine(root: &Path, home: Option<&Path>) -> io::Result<Done> {
    let mut done = Done::default();
    let Some(folder) = folder(home) else {
        return Ok(done);
    };
    if matches!(folder_state(&folder), Folder::Missing | Folder::Foreign) {
        return Ok(done);
    }
    let forget = words(&["plugin", "marketplace", "remove", MARKETPLACE]);
    let forgotten =
        claude(root, &words(&["plugin", "marketplace", "list", "--json"])).and_then(|list| {
            let list: serde_json::Value = serde_json::from_str(&list)
                .map_err(|_| "`claude plugin marketplace list --json` did not print JSON")?;
            let known = list
                .as_array()
                .is_some_and(|all| all.iter().any(|m| m["name"] == MARKETPLACE));
            if known {
                claude(root, &forget)?;
            }
            Ok(())
        });
    if let Err(why) = forgotten {
        done.report.problem = Some(why);
        done.report.commands = vec![typed(&forget)];
        return Ok(done);
    }
    take_our_keys(root, &folder)?;
    delete_folder(&folder)?;
    done.actions
        .push(folder_action(home, &folder, Change::Delete, None));
    Ok(done)
}

/// Whether the plugin is there for a project (`agent status`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum State {
    Current,
    Older {
        version: String,
    },
    Newer {
        version: String,
    },
    Changed,
    /// it is not turned on for this project, or its folder is gone
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// the folder it is read from
    pub path: String,
    #[serde(flatten)]
    pub state: State,
}

/// The plugin of the project at `root`: `None` when nothing is known of where it would be.
pub fn status(root: &Path, home: Option<&Path>) -> Option<Status> {
    let folder = folder(home)?;
    let on = settings_of(root, &folder).1;
    let state = match folder_state(&folder) {
        _ if !on => State::Missing,
        Folder::Missing | Folder::Foreign => State::Missing,
        Folder::Current => State::Current,
        Folder::Older(version) => State::Older { version },
        Folder::Newer(version) => State::Newer { version },
        Folder::Changed => State::Changed,
    };
    Some(Status {
        path: shown(home, &folder),
        state,
    })
}
