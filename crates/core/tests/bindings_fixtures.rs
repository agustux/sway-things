// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Generates the key binding and gesture fixtures in `ci/integration/` from the builders and checks that the
//! committed files are up to date. `scripts/check-integration.sh` feeds them to a real sway:
//! `bindings.conf` must pass `sway --validate` on its own, and every command in
//! `bindings-ipc.txt` must succeed, in order: the unbinds follow their placeholders.
//!
//! After changing the builders, regenerate the files with
//! `SWAY_THINGS_UPDATE_FIXTURES=1 cargo test -p sway-things-core`.

mod common;

use common::{Result, push_line};
use sway_things_core::bindings::gestures::{self, GestureItem};
use sway_things_core::bindings::ours::{self, GROUPS};
use sway_things_core::command::{SwayCmd, Target};
use sway_things_core::sway_config::bindings::{Action, GestureLine, Line, Modifiers};

/// Items as `shortcuts.bindings` stores them: every option, quotes, `;`, `$` and criteria in
/// commands, keycodes, mouse buttons, a device and a layout group, and lines of modes: an unbind
/// (after its placeholder), names with a space and with letters beyond ASCII, and the bindings
/// that enter and leave a mode.
const ITEMS: &[&str] = &[
    "unbindsym --to-code Mod4+d",
    "unbindcode --locked 121",
    "bindsym $mod+Shift+Return exec 'notify-send \"a b; c\" $HOME'",
    "bindsym --locked --no-repeat --release Mod1+Ctrl+x [app_id=\"foot\"] focus; kill",
    "bindsym --inhibited $mod+Shift+e exec \"swaynag -m 'Exit sway?' -B 'Yes' 'swaymsg exit'\"",
    "bindcode --release Mod4+38 focus left, move left",
    "bindsym --whole-window $mod+button3 floating toggle",
    "bindsym --border --exclude-titlebar button2 kill",
    "bindsym --input-device=1:1:AT_Translated_Set_2_keyboard $mod+F1 workspace number 1",
    "bindsym $mod+Group2+a exec 'echo $$$x'",
    "bindsym --to-code $mod+Prior move container to workspace number 11",
    "mode \"resize\" unbindsym --to-code x",
    "mode \"two words\" bindsym --locked h resize shrink width 10px",
    "mode \"two words\" bindsym Escape mode \"default\"",
    "mode \"ünï cödé ✓\" bindsym Return mode \"default\"",
    "bindsym $mod+r mode \"two words\"",
];

/// Items as `shortcuts.gestures` stores them: an unbind (after its placeholder), every type,
/// fingers, combined directions, `--exact`, a device, a command with quotes, and a mode.
const GESTURES: &[&str] = &[
    "unbindgesture swipe:4:up",
    "bindgesture swipe:3:left workspace next",
    "bindgesture swipe:3:right workspace prev",
    "bindgesture --exact pinch:2:inward+up move up",
    "bindgesture --input-device=1267:12345:Elan_Touchpad hold:3 exec 'notify-send \"held; long\"'",
    "bindgesture pinch:outward fullscreen",
    "mode \"two words\" bindgesture swipe:right mode \"default\"",
];

fn lines() -> Result<Vec<SwayCmd>> {
    let mut commands = Vec::new();
    for item in ITEMS {
        let line = ours::parse_item(item)?;
        if line.unbind {
            let placeholder = Line {
                unbind: false,
                command: Some("nop".to_owned()),
                ..line.clone()
            };
            commands.push(placeholder.sway_cmd(Modifiers::SUPER, true)?);
        }
        commands.push(line.sway_cmd(Modifiers::SUPER, false)?);
    }
    // What the editor makes of a program to run.
    let run = Action::Run("printf '%s' \"$1\" | wl-copy".to_owned()).command()?;
    let line = ours::parse_item(&format!("bindsym $mod+c {run}"))?;
    commands.push(line.sway_cmd(Modifiers::ALT, false)?);
    for group in GROUPS {
        for osd in [false, true] {
            for line in group.lines(osd) {
                commands.push(line.sway_cmd(Modifiers::SUPER, true)?);
            }
        }
    }
    for item in GESTURES {
        let GestureItem::Line(line) = gestures::parse_gesture_strict(item)? else {
            return Err("a change in GESTURES".into());
        };
        if line.unbind {
            let placeholder = GestureLine {
                unbind: false,
                command: Some("nop".to_owned()),
                ..line.clone()
            };
            commands.push(placeholder.sway_cmd(true)?);
        }
        commands.push(line.sway_cmd(false)?);
    }
    Ok(commands)
}

fn fixture(commands: &[SwayCmd], target: Target) -> Result<String> {
    let mut out = common::header("bindings_fixtures.rs", false);
    for command in commands {
        push_line(&mut out, &command.render(target)?);
    }
    Ok(out)
}

#[test]
fn fixtures_are_up_to_date() -> Result<()> {
    let commands = lines()?;
    common::check(
        "bindings_fixtures.rs",
        &[
            ("bindings.conf", fixture(&commands, Target::Config)?),
            ("bindings-ipc.txt", fixture(&commands, Target::Ipc)?),
        ],
    )
}
