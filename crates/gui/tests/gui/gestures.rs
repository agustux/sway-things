// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Touchpad gestures on Keyboard Shortcuts: the gestures of the config are listed with a lock
//! on one that can't be changed here, the suggested swipes are offered while none is bound and
//! added with one click, the dialog adds, changes and removes gestures through the items of
//! `shortcuts.gestures`, says when a gesture takes the place of another, and a row puts back the
//! user's gesture.

use super::*;

/// A config with a gesture the page changes and one with two directions, which it can't.
const GESTURES_CONFIG: &str = "bindgesture swipe:4:up fullscreen\n\
    bindgesture pinch:inward+up move up\n";

pub(crate) fn check_gestures() -> Vec<(String, Outcome)> {
    vec![
        (
            "gestures: the suggested swipes are offered and added".to_owned(),
            check_gesture_suggestion(),
        ),
        (
            "gestures: the dialog adds, changes, removes and puts back gestures".to_owned(),
            check_gesture_dialog(),
        ),
    ]
}

/// The list of gestures on the open page.
fn gesture_list(window: &Window) -> Result<gtk::ListBox, String> {
    window
        .content()
        .map(|content| all::<gtk::ListBox>(&content))
        .unwrap_or_default()
        .into_iter()
        .find(|list| {
            list.first_child().is_some_and(|row| has_gesture_row(&row)) || is_gestures(list)
        })
        .ok_or_else(|| "  no list of gestures".to_owned())
}

fn has_gesture_row(row: &gtk::Widget) -> bool {
    row.first_child()
        .is_some_and(|content| content.has_css_class("st-gesture-row"))
}

fn is_gestures(list: &gtk::ListBox) -> bool {
    list.parent()
        .is_some_and(|parent| parent.has_css_class("st-gestures"))
}

/// The titles of the rows of gestures, with whether each has a lock.
fn gesture_titles(window: &Window) -> Result<Vec<(String, bool)>, String> {
    let list = gesture_list(window)?;
    Ok(all::<gtk::Box>(list.upcast_ref())
        .into_iter()
        .filter(|row| row.has_css_class("st-gesture-row"))
        .map(|row| {
            let title = row
                .first_child()
                .and_downcast::<gtk::Label>()
                .map(|label| label.text().to_string())
                .unwrap_or_default();
            let locked = all::<gtk::Image>(row.upcast_ref())
                .iter()
                .any(|image| image.has_css_class("st-shortcut-lock"));
            (title, locked)
        })
        .collect())
}

/// The button whose label says `text`.
fn button(window: &Window, text: &str) -> Result<gtk::Button, String> {
    all::<gtk::Button>(window.upcast_ref())
        .into_iter()
        .find(|button| {
            button.label().is_some_and(|label| label == text)
                || button.child().is_some_and(|child| {
                    all::<gtk::Label>(&child)
                        .iter()
                        .any(|label| label.text() == text)
                })
        })
        .ok_or_else(|| format!("  no button {text:?}"))
}

/// The dialog a click opened, once it is shown.
fn opened_dialog(before: Option<&GestureDialog>) -> Result<GestureDialog, String> {
    let mut dialog = None;
    run_until(Duration::from_secs(2), || {
        dialog = GestureDialog::last_opened()
            .filter(|opened| before.is_none_or(|before| before.window() != opened.window()));
        dialog.is_some()
    });
    dialog.ok_or_else(|| "  no dialog opened".to_owned())
}

fn check_gesture_suggestion() -> Outcome {
    let fixture = fixture(SWAY, "version = 1\n", "", true)?;
    let window = open(&fixture, Page::KeyboardShortcuts)?;
    let offer = button(&window, "Add Gestures")?;
    ensure(offer.is_mapped(), "  the suggested swipes aren't offered")?;
    offer.emit_clicked();
    wait_for_model(&fixture.model)?;
    let items = fixture.model.list("shortcuts.gestures");
    ensure(
        items
            == [
                "bindgesture swipe:3:left workspace next",
                "bindgesture swipe:3:right workspace prev",
            ],
        &format!("  stored {items:?}"),
    )?;
    ensure(
        run_until(Duration::from_secs(2), || !offer.is_mapped()),
        "  the offer stays while gestures are bound",
    )?;
    let titles = gesture_titles(&window)?;
    ensure(titles.len() == 2, &format!("  rows {titles:?}"))?;
    window.destroy();
    Ok(())
}

fn check_gesture_dialog() -> Outcome {
    let fixture = fixture(SWAY, "version = 1\n", GESTURES_CONFIG, true)?;
    let window = open(&fixture, Page::KeyboardShortcuts)?;
    let titles = gesture_titles(&window)?;
    ensure(
        titles.len() == 2 && !titles[0].1 && titles[1].1,
        &format!("  rows {titles:?}"),
    )?;
    ensure(
        !button(&window, "Add Gestures")?.is_mapped(),
        "  the suggestion shows while gestures are bound",
    )?;
    // A new pinch out toggles fullscreen.
    button(&window, "Add Gesture…")?.emit_clicked();
    let dialog = opened_dialog(None)?;
    dialog.kind_dropdown().set_selected(1);
    ensure(
        dialog.fingers_dropdown().selected() == 2,
        "  a new pinch doesn't start with 3 fingers",
    )?;
    // After "Any direction": in, out, clockwise, counterclockwise.
    dialog.direction_dropdown().set_selected(2);
    dialog.set_sway("fullscreen toggle");
    dialog.save_button().emit_clicked();
    wait_for_model(&fixture.model)?;
    let mut expected = vec!["bindgesture pinch:3:outward fullscreen toggle".to_owned()];
    let items = fixture.model.list("shortcuts.gestures");
    ensure(items == expected, &format!("  stored {items:?}"))?;
    // The user's swipe up is changed to three fingers, which a hold can't clash with.
    let list = gesture_list(&window)?;
    list.row_at_index(0)
        .ok_or_else(|| "  no first row".to_owned())?
        .activate();
    let change = opened_dialog(Some(&dialog))?;
    ensure(
        change.remove_button().is_visible() && !change.restore_button().is_visible(),
        "  the user's gesture shows the wrong buttons",
    )?;
    change.fingers_dropdown().set_selected(1);
    ensure(
        change.status().is_none(),
        &format!("  says {:?}", change.status()),
    )?;
    change.save_button().emit_clicked();
    wait_for_model(&fixture.model)?;
    expected.push("unbindgesture swipe:4:up => bindgesture swipe:3:up fullscreen".to_owned());
    let items = fixture.model.list("shortcuts.gestures");
    ensure(items == expected, &format!("  stored {items:?}"))?;
    // Its row puts the user's back.
    let changed = gesture_list(&window)?
        .row_at_index(0)
        .ok_or_else(|| "  no changed row".to_owned())?;
    all::<gtk::Button>(changed.upcast_ref())
        .into_iter()
        .next()
        .ok_or_else(|| "  the changed gesture has no button that puts it back".to_owned())?
        .emit_clicked();
    wait_for_model(&fixture.model)?;
    expected.pop();
    let items = fixture.model.list("shortcuts.gestures");
    ensure(items == expected, &format!("  stored {items:?}"))?;
    // Remove takes the user's gesture away with an unbind.
    gesture_list(&window)?
        .row_at_index(0)
        .ok_or_else(|| "  no first row".to_owned())?
        .activate();
    let removing = opened_dialog(Some(&change))?;
    removing.remove_button().emit_clicked();
    wait_for_model(&fixture.model)?;
    expected.push("unbindgesture swipe:4:up".to_owned());
    let items = fixture.model.list("shortcuts.gestures");
    ensure(items == expected, &format!("  stored {items:?}"))?;
    window.destroy();
    Ok(())
}
