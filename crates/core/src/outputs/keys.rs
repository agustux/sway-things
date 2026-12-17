// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The keys of the Workspaces page's switches, as lines of `50-bindings.conf`: fixed keys, so
//! their rows on Keyboard Shortcuts are read only ([`Origin::Fixed`]).
//!
//! - [`MORE_KEYS`]: `$mod+Ctrl+1` to `$mod+Ctrl+0` go to workspaces 11 to 20, and with Shift move
//!   the window there, beside sway's default keys of 1 to 10. A named workspace is reached by its
//!   full name, as its default keys are ([`super::names`]), so it keeps its name.
//! - [`DISPLAY_KEYS`]: `$mod+Ctrl+Shift` with an arrow key or `h`, `j`, `k`, `l` moves the focused
//!   workspace to the display in that direction (`move workspace to output left`). While a rule
//!   places the workspaces, the next placement puts it back on its display.
//!
//! Like the other pages' keys, they are written with `--no-warn`: switching them on means taking
//! their keys.

use super::names::{self, KEYED};
use crate::registry::Value;
use crate::state::State;
use crate::sway_config::bindings::keys::Modifiers;
use crate::sway_config::bindings::{FileLine, Origin};

pub use crate::registry::workspaces::{DISPLAY_KEYS, MORE_KEYS};

/// The keys of the settings that change `50-bindings.conf`.
pub const KEYS: [&str; 2] = [MORE_KEYS, DISPLAY_KEYS];

/// The highest workspace number [`MORE_KEYS`] reaches.
pub const MORE: u32 = 20;

/// The keys of [`DISPLAY_KEYS`] and the direction each moves the workspace to: the arrow keys,
/// then the keys of sway's default config for the same directions.
pub const DIRECTIONS: [(&str, &str); 8] = [
    ("Left", "left"),
    ("Down", "down"),
    ("Up", "up"),
    ("Right", "right"),
    ("h", "left"),
    ("j", "down"),
    ("k", "up"),
    ("l", "right"),
];

/// The XKB options that switch the layout with Ctrl and Shift, which then also take the keys of
/// [`DISPLAY_KEYS`] and the Shift keys of [`MORE_KEYS`].
pub const CTRL_SHIFT_SWITCHES: [&str; 4] = [
    "grp:ctrl_shift_toggle",
    "grp:ctrl_shift_toggle_bidir",
    "grp:lctrl_lshift_toggle",
    "grp:rctrl_rshift_toggle",
];

/// The first of the XKB `options` that switches the layout with Ctrl and Shift
/// ([`CTRL_SHIFT_SWITCHES`]).
pub fn ctrl_shift_switch<'a>(options: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    options
        .into_iter()
        .find(|option| CTRL_SHIFT_SWITCHES.contains(&option.trim()))
}

/// Whether the switch `key` is on in `state`.
pub fn is_on(state: &State, key: &str) -> bool {
    state.get(key, None) == Some(&Value::Bool(true))
}

/// The bindings of the switches that are on in `state`, as lines of `50-bindings.conf`.
pub fn file_lines(state: &State) -> Vec<FileLine> {
    let modifier =
        crate::registry::shortcuts::modifier(state.get(crate::registry::shortcuts::MODIFIER, None));
    let mut lines = Vec::new();
    if is_on(state, MORE_KEYS) {
        let named = names::names(state);
        for number in KEYED + 1..=MORE {
            let key = number % 10;
            let (go, move_window) = match named.get(&number) {
                Some(name) => {
                    let full = names::full_name(number, name);
                    (names::go_to(&full), names::move_to(&full))
                }
                None => (
                    Ok(format!("workspace number {number}")),
                    Ok(format!("move container to workspace number {number}")),
                ),
            };
            lines.extend(fixed(
                MORE_KEYS,
                [
                    (format!("$mod+Ctrl+{key}"), go),
                    (format!("$mod+Ctrl+Shift+{key}"), move_window),
                ],
                modifier,
            ));
        }
    }
    if is_on(state, DISPLAY_KEYS) {
        lines.extend(fixed(
            DISPLAY_KEYS,
            DIRECTIONS.map(|(key, direction)| {
                (
                    format!("$mod+Ctrl+Shift+{key}"),
                    Ok::<_, crate::command::TextError>(format!(
                        "move workspace to output {direction}"
                    )),
                )
            }),
            modifier,
        ));
    }
    lines
}

/// The lines of the setting `key` for `bindings`, keys (with `$mod`) and commands; a binding
/// whose command can't be made is left out.
fn fixed<E>(
    key: &'static str,
    bindings: impl IntoIterator<Item = (String, Result<String, E>)>,
    modifier: Modifiers,
) -> Vec<FileLine> {
    bindings
        .into_iter()
        .filter_map(|(keys_text, command)| {
            let line = names::line(&keys_text, &command.ok()?, modifier)?;
            Some(FileLine {
                origin: Origin::Fixed(key),
                line: Ok(line),
                no_warn: true,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Target;

    /// The state of a settings file with `text`.
    fn state(dir: &tempfile::TempDir, text: &str) -> State {
        std::fs::write(dir.path().join("settings.toml"), text).unwrap();
        State::load(
            crate::registry::Registry::builtin(),
            crate::paths::Paths::new(dir.path(), dir.path(), "host").unwrap(),
        )
    }

    fn written(state: &State) -> Vec<String> {
        file_lines(state)
            .iter()
            .map(|line| line.command().unwrap().render(Target::Config).unwrap())
            .collect()
    }

    #[test]
    fn a_layout_switch_on_ctrl_and_shift_is_found() {
        assert_eq!(
            ctrl_shift_switch(["ctrl:nocaps", "grp:lctrl_lshift_toggle"]),
            Some("grp:lctrl_lshift_toggle")
        );
        assert_eq!(
            ctrl_shift_switch(["grp:alt_shift_toggle", "grp:win_space_toggle"]),
            None
        );
    }

    #[test]
    fn nothing_is_bound_while_the_switches_are_off() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(written(&state(&dir, "")), Vec::<String>::new());
    }

    #[test]
    fn the_keys_reach_workspaces_11_to_20_by_their_full_names() {
        let dir = tempfile::tempdir().unwrap();
        let state = state(
            &dir,
            "[workspaces]\nmore_keys = true\n[workspace.12]\nname = \"mail\"\n\
             [workspace.2]\nname = \"web\"\n",
        );
        let lines = written(&state);
        assert_eq!(lines.len(), 20);
        assert_eq!(
            lines[..4],
            [
                "bindsym --no-warn Mod4+Ctrl+1 workspace number 11",
                "bindsym --no-warn Mod4+Ctrl+Shift+1 move container to workspace number 11",
                r#"bindsym --no-warn Mod4+Ctrl+2 workspace number "12:mail""#,
                r#"bindsym --no-warn Mod4+Ctrl+Shift+2 move container to workspace number "12:mail""#,
            ]
        );
        assert_eq!(
            lines[18],
            "bindsym --no-warn Mod4+Ctrl+0 workspace number 20"
        );
        assert!(
            file_lines(&state)
                .iter()
                .all(|line| line.origin == Origin::Fixed(MORE_KEYS))
        );
    }

    #[test]
    fn the_display_keys_move_the_workspace_with_the_main_modifier() {
        let dir = tempfile::tempdir().unwrap();
        let state = state(
            &dir,
            "[workspaces]\ndisplay_keys = true\n[shortcuts]\nmodifier = \"alt\"\n",
        );
        assert_eq!(
            written(&state),
            [
                "bindsym --no-warn Mod1+Ctrl+Shift+Left move workspace to output left",
                "bindsym --no-warn Mod1+Ctrl+Shift+Down move workspace to output down",
                "bindsym --no-warn Mod1+Ctrl+Shift+Up move workspace to output up",
                "bindsym --no-warn Mod1+Ctrl+Shift+Right move workspace to output right",
                "bindsym --no-warn Mod1+Ctrl+Shift+h move workspace to output left",
                "bindsym --no-warn Mod1+Ctrl+Shift+j move workspace to output down",
                "bindsym --no-warn Mod1+Ctrl+Shift+k move workspace to output up",
                "bindsym --no-warn Mod1+Ctrl+Shift+l move workspace to output right",
            ]
        );
    }
}
