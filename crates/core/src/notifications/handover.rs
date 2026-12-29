// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a swaync that runs with its own config is handed over to our files: what the user runs and
//! writes themselves. Sway Things ends nothing it didn't start, and writes neither the user's
//! config nor a unit.
//!
//! swaync's package comes with the user unit `swaync.service` and D-Bus service files that name it.
//! So whatever ends swaync, the next call on the bus (`swaync-client` in a bar, a notification) has
//! systemd start it again as the unit says. Where the unit is there, only a drop-in for it makes the
//! change last, also when a line of the user's config starts swaync at login.

use std::path::{Path, PathBuf};

use super::files::Files;
use super::starts::{Origin, StartLine};
use super::{Daemon, starts};

/// The name of swaync's unit.
pub const SERVICE: &str = "swaync.service";

/// What the user does so that swaync runs with our files, now and after the next login.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handover {
    /// The drop-in for swaync's unit, where systemd has the unit.
    pub unit: Option<DropIn>,
    /// The lines of the user's sway config that start swaync, each with the line to write in its
    /// place.
    pub lines: Vec<(StartLine, String)>,
    /// The command that has swaync run with our files now, after the drop-in where there is one.
    /// It works while swaync runs.
    pub restart: String,
}

/// The drop-in for swaync's unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropIn {
    /// The command that opens it in an editor.
    pub edit: String,
    /// What to write into it.
    pub lines: String,
}

/// Whether the systemd user manager has swaync's unit, asked for at most two seconds.
pub async fn has_unit() -> bool {
    crate::systemd::is_loaded(SERVICE).await
}

impl Handover {
    /// The way for the swaync with the process `pid`, which `lines` may start, with its unit there
    /// or not (`has_unit`, see [`has_unit`]).
    pub fn of(files: &Files, pid: Option<u32>, lines: &[StartLine], has_unit: bool) -> Self {
        let program = crate::delegate::find_program(
            Daemon::Swaync.program(),
            std::env::var_os("PATH").as_deref(),
        )
        .unwrap_or_else(|| PathBuf::from("/usr/bin/swaync"));
        let in_unit =
            starts::origin(Daemon::Swaync, pid, lines) == Origin::Unit(SERVICE.to_owned());
        Self::new(files, &program, lines, has_unit, in_unit)
    }

    fn new(
        files: &Files,
        program: &Path,
        lines: &[StartLine],
        has_unit: bool,
        in_unit: bool,
    ) -> Self {
        let command = format!(
            "swaync -c {} -s {}",
            files.shown(&files.swaync_config),
            files.shown(&files.swaync_style)
        );
        let restart = if !has_unit {
            // The name on the bus is free only once the old one has ended.
            format!("pkill -x swaync; sleep 1; swaymsg exec '{command}'")
        } else if in_unit {
            format!("systemctl --user restart {SERVICE}")
        } else {
            format!("pkill -x swaync; systemctl --user restart {SERVICE}")
        };
        Self {
            unit: has_unit.then(|| DropIn {
                edit: format!("systemctl --user edit {SERVICE}"),
                lines: crate::systemd::starting(
                    program,
                    &[("-c", &files.swaync_config), ("-s", &files.swaync_style)],
                ),
            }),
            lines: lines
                .iter()
                .filter(|line| line.daemon == Daemon::Swaync && !line.ours)
                .map(|line| {
                    let exec = if line.text.trim_start().starts_with("exec_always") {
                        "exec_always"
                    } else {
                        "exec"
                    };
                    (line.clone(), format!("{exec} {command}"))
                })
                .collect(),
            restart,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Files {
        Files::new(Some("/h".into()), Path::new("/h/.config"))
    }

    fn line(text: &str, ours: bool) -> StartLine {
        StartLine {
            daemon: Daemon::Swaync,
            file: "/h/.config/sway/config".into(),
            line: 7,
            text: text.to_owned(),
            ours,
        }
    }

    fn handover(lines: &[StartLine], has_unit: bool, in_unit: bool) -> Handover {
        Handover::new(
            &files(),
            Path::new("/usr/bin/swaync"),
            lines,
            has_unit,
            in_unit,
        )
    }

    #[test]
    fn a_unit_gets_a_drop_in_whoever_started_swaync() {
        let by_unit = handover(&[], true, true);
        let drop_in = by_unit.unit.unwrap();
        assert_eq!(drop_in.edit, "systemctl --user edit swaync.service");
        assert_eq!(
            drop_in.lines,
            "[Service]\nExecStart=\nExecStart=/usr/bin/swaync \
             -c /h/.config/sway-things/swaync/config.json \
             -s /h/.config/sway-things/swaync/style.css"
        );
        assert_eq!(by_unit.restart, "systemctl --user restart swaync.service");
        assert_eq!(by_unit.lines, []);
        // The one a line started has to end first: the unit can't take the name from it.
        let by_line = handover(&[line("exec swaync", false)], true, false);
        assert!(by_line.unit.is_some());
        assert_eq!(
            by_line.restart,
            "pkill -x swaync; systemctl --user restart swaync.service"
        );
    }

    #[test]
    fn a_line_of_the_users_keeps_when_it_runs() {
        let command = "swaync -c ~/.config/sway-things/swaync/config.json \
                       -s ~/.config/sway-things/swaync/style.css";
        let wrapped = line(
            "exec --no-startup-id sh -c 'pkill -x mako; exec swaync'",
            false,
        );
        let always = line("exec_always swaync", false);
        let ours = line("exec sway-things", true);
        let handover = handover(&[wrapped.clone(), always.clone(), ours], false, false);
        assert_eq!(handover.unit, None);
        assert_eq!(
            handover.lines,
            [
                (wrapped, format!("exec {command}")),
                (always, format!("exec_always {command}")),
            ]
        );
        assert_eq!(
            handover.restart,
            format!("pkill -x swaync; sleep 1; swaymsg exec '{command}'")
        );
    }
}
