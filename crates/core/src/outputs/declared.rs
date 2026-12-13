// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What sway was told about the displays of the workspaces since it last read its config.
//!
//! sway adds the displays of each `workspace N output …` to the end of a list it only clears when
//! it reads its config, and opens the workspace on the first display of the whole list that is
//! on. So once the displays connected change, a new declaration can come too late: the old one
//! still leads. Over IPC sway doesn't say what is in its lists, so Sway Things notes them in
//! `$XDG_RUNTIME_DIR` ([`Declared`]). Where they lead elsewhere than the rule wants
//! ([`Declared::misleads`]), only a reload of sway helps, which the hook of the workspaces does
//! then ([`super::hooks`]).

use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The file's name in `$XDG_RUNTIME_DIR`.
const NOTE: &str = "sway-things-workspace-displays";
/// How long a hook waits for another one that places the workspaces: longer than placing takes.
const TURN: Duration = Duration::from_secs(2);
/// How often sway is reloaded for the workspaces within [`WHILE`] at most. Where the displays
/// don't come to rest, or something else moves them after each reload, it would never end.
const AT_MOST: usize = 3;
/// See [`AT_MOST`].
const WHILE: Duration = Duration::from_secs(60);

/// The displays sway has for each workspace, by its full name, in the order it was told: the
/// names of the outputs, as sway's command takes them.
pub(crate) type Lists = BTreeMap<String, Vec<String>>;

/// The note, for one session of sway.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Declared {
    lists: Lists,
    /// When sway was reloaded for the workspaces lately, in seconds since 1970.
    reloads: Vec<u64>,
}

impl Declared {
    /// Where the note is, which a new login empties.
    pub(crate) fn path() -> Option<PathBuf> {
        std::env::var_os("XDG_RUNTIME_DIR")
            .filter(|dir| !dir.is_empty())
            .map(|dir| PathBuf::from(dir).join(NOTE))
    }

    /// [`Declared::path`] if `session` is the socket of the sway this process runs in; `None` for
    /// another one, such as a test's stand-in, whose note would take the place of the session's.
    pub(crate) fn path_in(session: &str) -> Option<PathBuf> {
        Self::path().filter(|_| std::env::var_os("SWAYSOCK").is_some_and(|own| own == session))
    }

    /// The note at `path` of the sway with the socket `session`; an empty one if it is of
    /// another sway or isn't there. The first line is the socket, the second the times of the
    /// reloads, and each other a workspace and its displays, with tabs between them.
    pub(crate) fn load(path: &Path, session: &str) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut lines = text.lines();
        if lines.next() != Some(session) {
            return Self::default();
        }
        let reloads = lines
            .next()
            .unwrap_or_default()
            .split(' ')
            .filter_map(|time| time.parse().ok())
            .collect();
        let lists = lines
            .filter_map(|line| {
                let mut parts = line.split('\t').map(str::to_owned);
                Some((parts.next()?, parts.collect()))
            })
            .collect();
        Self { lists, reloads }
    }

    /// Writes the note. Without it, a placement that comes too late isn't noticed.
    pub(crate) fn store(&self, path: &Path, session: &str) {
        let reloads: Vec<String> = self.reloads.iter().map(u64::to_string).collect();
        let mut text = format!("{session}\n{}\n", reloads.join(" "));
        for (workspace, displays) in &self.lists {
            // Neither sway's output names nor its workspaces have a tab or a line break, but a
            // name of the user's might.
            if workspace.contains(['\t', '\n']) {
                continue;
            }
            text.push_str(workspace);
            for display in displays {
                text.push('\t');
                text.push_str(display);
            }
            text.push('\n');
        }
        #[allow(
            clippy::let_underscore_must_use,
            reason = "without the note the workspaces are placed as before, and a display that leads wrongly is seen at the next reload"
        )]
        let _ = std::fs::write(path, text);
    }

    /// Adds `lists` as sway does: at the end, what it has already isn't moved.
    pub(crate) fn add(&mut self, lists: &Lists) {
        for (workspace, displays) in lists {
            let known = self.lists.entry(workspace.clone()).or_default();
            for display in displays {
                if !known.contains(display) {
                    known.push(display.clone());
                }
            }
        }
    }

    /// sway read its config: its lists are empty again.
    pub(crate) fn clear(&mut self) {
        self.lists.clear();
    }

    /// Whether sway would open a workspace of `wanted` on another display than the first one
    /// there, with the displays `on`.
    pub(crate) fn misleads(&self, wanted: &Lists, on: &[&str]) -> bool {
        wanted.iter().any(|(workspace, displays)| {
            let leads = self
                .lists
                .get(workspace)
                .and_then(|known| known.iter().find(|display| on.contains(&display.as_str())));
            leads.is_some() && leads != displays.first()
        })
    }

    /// Whether sway may be reloaded for the workspaces at `now`; notes that it is.
    pub(crate) fn may_reload(&mut self, now: SystemTime) -> bool {
        let now = now
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        self.reloads
            .retain(|time| now.abs_diff(*time) < WHILE.as_secs());
        let may = self.reloads.len() < AT_MOST;
        if may {
            self.reloads.push(now);
        }
        may
    }
}

/// One hook at a time reads the note, tells sway and writes the note: kanshi may apply two
/// profiles in a row, each with a hook of its own. Over once this value is dropped, or its
/// process is gone.
#[derive(Debug)]
pub(crate) struct Turn {
    _file: File,
}

impl Turn {
    /// Waits for the turn at the note at `path`; `None` if it doesn't come in [`TURN`] or the
    /// file for it can't be made. Then the hook goes on without: workspaces placed with a note
    /// that may miss something are better than none placed.
    pub(crate) async fn wait(path: &Path) -> Option<Self> {
        let file = File::create(path.with_extension("lock")).ok()?;
        let until = Instant::now() + TURN;
        while rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive)
            .is_err()
        {
            if Instant::now() >= until {
                return None;
            }
            async_io::Timer::after(Duration::from_millis(20)).await;
        }
        Some(Self { _file: file })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lists(entries: &[(&str, &[&str])]) -> Lists {
        entries
            .iter()
            .map(|(workspace, displays)| {
                let displays = displays.iter().map(|&display| display.to_owned());
                ((*workspace).to_owned(), displays.collect())
            })
            .collect()
    }

    #[test]
    fn the_first_display_told_leads_until_sway_reads_its_config() {
        let mut declared = Declared::default();
        let two = lists(&[("2", &["DP-2", "DP-1"])]);
        assert!(!declared.misleads(&two, &["DP-1", "DP-2"]));
        declared.add(&two);
        assert!(!declared.misleads(&two, &["DP-1", "DP-2"]));
        // Another display between them: 2 belongs there now, but sway has it after DP-2.
        let three = lists(&[("2", &["DP-3", "DP-1", "DP-2"])]);
        let on = ["DP-1", "DP-2", "DP-3"];
        assert!(declared.misleads(&three, &on));
        declared.add(&three);
        assert!(declared.misleads(&three, &on));
        // Back to two, or with the one that led gone, nothing is wrong.
        assert!(!declared.misleads(&two, &["DP-1", "DP-2"]));
        assert!(declared.misleads(&three, &["DP-1", "DP-3"]));
        declared.clear();
        declared.add(&three);
        assert!(!declared.misleads(&three, &on));
    }

    #[test]
    fn the_note_is_of_one_sway_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(NOTE);
        assert_eq!(Declared::load(&path, "/run/a"), Declared::default());
        let mut declared = Declared::default();
        declared.add(&lists(&[("1:web", &["DP-1", "eDP-1"]), ("2", &["eDP-1"])]));
        declared.store(&path, "/run/a");
        assert_eq!(Declared::load(&path, "/run/a"), declared);
        assert!(declared.may_reload(SystemTime::now()));
        declared.store(&path, "/run/a");
        assert_eq!(Declared::load(&path, "/run/a"), declared);
        assert_eq!(Declared::load(&path, "/run/b"), Declared::default());
    }

    #[test]
    fn one_hook_waits_for_the_other() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(NOTE);
        let first = async_io::block_on(Turn::wait(&path)).unwrap();
        let other = std::thread::spawn({
            let path = path.clone();
            move || async_io::block_on(Turn::wait(&path)).is_some()
        });
        std::thread::sleep(Duration::from_millis(200));
        assert!(!other.is_finished());
        drop(first);
        assert!(other.join().unwrap());
        let missing = dir.path().join("missing").join(NOTE);
        assert!(async_io::block_on(Turn::wait(&missing)).is_none());
    }

    #[test]
    fn sway_isnt_reloaded_again_and_again() {
        let mut declared = Declared::default();
        let now = SystemTime::now();
        for after in 0..3 {
            assert!(declared.may_reload(now + Duration::from_secs(after)));
        }
        assert!(!declared.may_reload(now + Duration::from_secs(5)));
        // What sway forgets at a reload isn't when that was.
        declared.clear();
        assert!(!declared.may_reload(now + Duration::from_secs(5)));
        assert!(declared.may_reload(now + WHILE));
    }
}
