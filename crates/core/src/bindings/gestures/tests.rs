// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use super::*;
use crate::command::Target;
use crate::generate::Locations;
use crate::paths::Paths;
use crate::registry::Registry;
use crate::sway_config::MemoryFiles;

const USER: &str = "bindgesture swipe:3:left workspace next\n\
    bindgesture swipe:4:up fullscreen\n\
    bindgesture pinch:inward+up move up\n\
    mode resize bindgesture hold:2 mode default\n\
    include ~/.config/sway/sway-things/*.conf\n\
    bindgesture swipe:3:down kill\n";

fn state(dir: &tempfile::TempDir) -> State {
    let paths = Paths::new(
        &dir.path().join("config"),
        &dir.path().join("state"),
        "host",
    )
    .unwrap();
    State::load(Registry::builtin(), paths)
}

fn set_items(state: &mut State, items: &[String]) {
    state
        .set(GESTURES, None, Value::List(items.to_vec()), None)
        .unwrap();
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn status() -> IncludeStatus {
    let files = MemoryFiles::new()
        .var("HOME", "/home/me")
        .file("/home/me/.config/sway/config", USER);
    let locations = Locations::new(
        Path::new("/home/me/.config/sway/sway-things"),
        Path::new("/home/me/.local/state/sway-things"),
    );
    IncludeStatus::detect(
        Some(Path::new("/home/me/.config/sway/config")),
        &files,
        &locations,
    )
}

fn listing(state: &State) -> GestureListing {
    GestureListing::new(&status(), state, Path::new("/g/50-bindings.conf"))
}

fn shown(listing: &GestureListing) -> Vec<(String, String, bool)> {
    listing
        .rows()
        .iter()
        .map(|row| {
            let kind = match row.kind {
                GestureRowKind::Hand => "hand",
                GestureRowKind::Added { .. } => "added",
                GestureRowKind::Changed { .. } => "changed",
                GestureRowKind::Removed { .. } => "removed",
            };
            (
                row.line.gesture.text(),
                format!("{kind}: {}", row.line.command.clone().unwrap_or_default()),
                row.in_effect,
            )
        })
        .collect()
}

#[test]
fn the_generated_file_unbinds_safely_then_binds() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = state(&dir);
    set_items(
        &mut state,
        &strings(&[
            "bindgesture swipe:3:right workspace prev",
            "unbindgesture swipe:4:up",
            "unbindgesture swipe:3:left => bindgesture swipe:3:left workspace next_on_output",
            "bindgesture hold:5 frobnicate",
        ]),
    );
    let mut lines: Vec<String> = file_lines(&state)
        .iter()
        .map(|line| match line.command() {
            Ok(command) => command.render(Target::Config).unwrap(),
            Err(error) => format!("# {error}"),
        })
        .collect();
    // A command sway doesn't know passes the check, but isn't written.
    assert!(lines[4].starts_with("# "), "{}", lines[4]);
    lines.remove(4);
    assert_eq!(
        lines,
        [
            "bindgesture --no-warn swipe:4:up nop",
            "unbindgesture swipe:4:up",
            "bindgesture --no-warn swipe:3:left nop",
            "unbindgesture swipe:3:left",
            "bindgesture swipe:3:right workspace prev",
            "bindgesture swipe:3:left workspace next_on_output",
        ]
    );
    assert!(crate::registry::shortcuts::check_gesture("bindgesture swipe:3:left kill").is_ok());
    assert!(crate::registry::shortcuts::check_gesture("bindsym a kill").is_err());
    assert!(crate::registry::shortcuts::check_gesture("bindgesture tap kill").is_err());
}

#[test]
fn the_listing_shows_changes_removals_and_locks() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = state(&dir);
    assert_eq!(
        shown(&listing(&state)),
        [
            ("swipe:3:left".into(), "hand: workspace next".into(), true),
            ("swipe:4:up".into(), "hand: fullscreen".into(), true),
            ("pinch:up+inward".into(), "hand: move up".into(), true),
            ("hold:2".into(), "hand: mode default".into(), true),
            ("swipe:3:down".into(), "hand: kill".into(), true),
        ]
    );
    let rows = listing(&state).rows().to_vec();
    let locks: Vec<Option<Lock>> = rows.iter().map(GestureRow::lock).collect();
    assert_eq!(
        locks,
        [
            None,
            None,
            Some(Lock::Directions),
            Some(Lock::Mode),
            Some(Lock::AfterOurs)
        ]
    );
    assert!(rows[0].matches(&["swipe".into(), "left".into(), "3".into()]));
    assert!(rows[0].matches(&["workspace".into()]));
    assert!(!rows[0].matches(&["pinch".into()]));

    // Change the first, remove the second, add one.
    let items = save(
        &listing(&state),
        &[],
        Some(0),
        &GestureLine::bind(rows[0].line.gesture, "workspace next_on_output"),
    );
    set_items(&mut state, &items);
    let items = remove(&items, &listing(&state).rows()[1]);
    set_items(&mut state, &items);
    let items = save(
        &listing(&state),
        &items,
        None,
        &GestureLine::bind(Gesture::parse("pinch:2:outward").unwrap(), "fullscreen"),
    );
    set_items(&mut state, &items);
    assert_eq!(
        items,
        [
            "unbindgesture swipe:3:left => bindgesture swipe:3:left workspace next_on_output",
            "unbindgesture swipe:4:up",
            "bindgesture pinch:2:outward fullscreen",
        ]
    );
    let now = listing(&state);
    assert_eq!(
        shown(&now)[..3],
        [
            (
                "swipe:3:left".into(),
                "changed: workspace next_on_output".into(),
                true
            ),
            ("swipe:4:up".into(), "removed: fullscreen".into(), false),
            ("pinch:up+inward".into(), "hand: move up".into(), true),
        ]
    );
    assert!(shown(&now).contains(&("pinch:2:outward".into(), "added: fullscreen".into(), true)));

    // Putting both back leaves the added one.
    let items = restore(&items, &now.rows()[1]);
    set_items(&mut state, &items);
    let items = restore(&items, &listing(&state).rows()[0]);
    assert_eq!(items, ["bindgesture pinch:2:outward fullscreen"]);
}

#[test]
fn a_changed_or_removed_gesture_is_one_row_that_can_be_put_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = state(&dir);
    set_items(
        &mut state,
        &strings(&[
            "unbindgesture swipe:3:left => bindgesture swipe:3:left workspace prev",
            "mode \"resize\" unbindgesture hold:2",
        ]),
    );
    let now = listing(&state);
    // The changed gesture is no row of its own as well.
    assert_eq!(
        shown(&now),
        [
            (
                "swipe:3:left".into(),
                "changed: workspace prev".into(),
                true
            ),
            ("swipe:4:up".into(), "hand: fullscreen".into(), true),
            ("pinch:up+inward".into(), "hand: move up".into(), true),
            ("hold:2".into(), "removed: mode default".into(), false),
            ("swipe:3:down".into(), "hand: kill".into(), true),
        ]
    );
    // The changed row is the user's line.
    assert_eq!(now.rows()[0].source.line, 1);
    // The placeholder that removes it replaces it in sway, but the row shows it as removed.
    // It can be put back, even if a gesture of a mode can't be changed here.
    let removed = &now.rows()[3];
    assert_eq!(removed.replaced_by, None);
    assert_eq!(removed.lock(), None);
}

#[test]
fn a_gesture_row_points_to_its_line_in_the_generated_file() {
    use crate::generate::generate;
    use crate::generate::tests::SWAY_1_10;
    let dir = tempfile::tempdir().unwrap();
    let mut state = state(&dir);
    // The gestures come after the keys' lines.
    state
        .set(
            crate::registry::shortcuts::BINDINGS,
            None,
            Value::List(strings(&[
                "bindsym Mod4+x kill",
                "bindsym Mod4+y kill",
                "bindsym Mod4+z kill",
            ])),
            None,
        )
        .unwrap();
    set_items(
        &mut state,
        &strings(&[
            "unbindgesture swipe:4:up",
            "bindgesture hold:3 kill",
            "bindgesture hold:4 fullscreen",
        ]),
    );
    let files = generate(Registry::builtin(), &state, SWAY_1_10);
    let text = files
        .iter()
        .find(|file| file.file() == ConfigFile::Bindings)
        .unwrap()
        .text();
    let file: Vec<&str> = text.lines().collect();
    let listing = listing(&state);
    let added: Vec<&GestureRow> = listing
        .rows()
        .iter()
        .filter(|row| matches!(row.kind, GestureRowKind::Added { .. }))
        .collect();
    assert_eq!(added.len(), 2);
    for row in added {
        assert_eq!(file[row.source.line - 1], row.source.text);
    }
}

#[test]
fn a_gesture_that_can_t_be_changed_here_isn_t_unbound_for_a_new_one() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(&dir);
    // The user's down swipe comes after the generated files.
    let items = save(
        &listing(&state),
        &[],
        None,
        &GestureLine::bind(Gesture::parse("swipe:3:down").unwrap(), "workspace prev"),
    );
    assert_eq!(items, ["bindgesture swipe:3:down workspace prev"]);
}

#[test]
fn a_new_gesture_takes_the_place_of_one_with_the_same_gesture() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = state(&dir);
    // The suggestion's left swipe is the user's first gesture: it is changed, not bound twice.
    let items = add_suggested(&listing(&state), &[]);
    assert_eq!(
        items,
        [
            "unbindgesture swipe:3:left",
            "bindgesture swipe:3:left workspace next",
            "bindgesture swipe:3:right workspace prev",
        ]
    );
    set_items(&mut state, &items);
    let rows = listing(&state);
    // An added gesture saved on the same gesture as another added one replaces it.
    let items = save(
        &rows,
        &items,
        None,
        &GestureLine::bind(Gesture::parse("swipe:3:right").unwrap(), "kill"),
    );
    assert_eq!(
        items,
        [
            "unbindgesture swipe:3:left",
            "bindgesture swipe:3:left workspace next",
            "bindgesture swipe:3:right kill",
        ]
    );
}

#[test]
fn live_changes_send_only_the_difference() {
    let dir = tempfile::tempdir().unwrap();
    let before = state(&dir);
    let status = status();
    let directives = &status.config().directives;
    let position = status.position(ConfigFile::Bindings);
    let sent = |from: &State, to: &State| -> Vec<String> {
        live_commands(directives, position, from, to)
            .unwrap()
            .iter()
            .map(|command| command.render(Target::Ipc).unwrap())
            .collect()
    };
    let mut changed = before.clone();
    set_items(
        &mut changed,
        &strings(&[
            "unbindgesture swipe:3:left => bindgesture swipe:3:left workspace prev",
            "unbindgesture swipe:4:up",
            "bindgesture hold:3 kill",
        ]),
    );
    assert_eq!(
        sent(&before, &changed),
        [
            "bindgesture --no-warn swipe:4:up \"nop\"",
            "unbindgesture swipe:4:up",
            "bindgesture --no-warn swipe:3:left \"workspace prev\"",
            "bindgesture --no-warn hold:3 \"kill\"",
        ]
    );
    // Undoing it binds the user's again, with their command.
    assert_eq!(
        sent(&changed, &before),
        [
            "bindgesture --no-warn hold:3 \"nop\"",
            "unbindgesture hold:3",
            "bindgesture --no-warn swipe:3:left \"workspace next\"",
            "bindgesture --no-warn swipe:4:up \"fullscreen\"",
        ]
    );
    assert_eq!(sent(&before, &before), Vec::<String>::new());
}
