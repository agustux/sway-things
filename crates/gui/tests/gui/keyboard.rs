// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Keyboard page: layouts, XKB options, the model and the active layout.

use sway_things_ui::key_picture::KeyText;
use sway_things_ui::{KeyPicture, Segments};

use super::*;

/// The checks of the Keyboard page's own widgets.
pub(crate) fn check_keyboard() -> Vec<(String, Outcome)> {
    vec![
        (
            "keyboard page: layouts move with their variants".to_owned(),
            check_layout_move(),
        ),
        (
            "keyboard page: layouts are added and the last one stays".to_owned(),
            check_layout_add_remove(),
        ),
        (
            "keyboard page: a leftover variant is dropped".to_owned(),
            check_leftover_variant(),
        ),
        (
            "keyboard page: the search for a layout".to_owned(),
            check_layout_search(),
        ),
        (
            "keyboard page: the picture follows the layouts".to_owned(),
            check_layout_picture(),
        ),
        ("keyboard page: XKB options".to_owned(), check_xkb_options()),
        (
            "keyboard page: model and active layout".to_owned(),
            check_model_and_active_layout(),
        ),
    ]
}

pub(crate) const LAYOUTS: &str = "input.keyboard.xkb_layout";
pub(crate) const VARIANTS: &str = "input.keyboard.xkb_variant";
pub(crate) const XKB_OPTIONS: &str = "input.keyboard.xkb_options";

/// A keyboard with two layouts, the first one in use.
pub(crate) const KEYBOARD_WITH_LAYOUTS: &str = r#"{"identifier": "1:1:AT_Translated_Set_2_keyboard",
    "name": "AT Translated Set 2 keyboard", "type": "keyboard",
    "xkb_layout_names": ["English (US)", "German (no dead keys)"],
    "xkb_active_layout_index": 0, "libinput": {"send_events": "enabled"}}"#;

/// Moving a layout moves its variant too, as one change with one banner; Keep stores both.
pub(crate) fn check_layout_move() -> Outcome {
    let sway = laptop();
    let stored = "version = 1\n\n[input.keyboard]\nxkb_layout = [\"us\", \"de\"]\n\
                  xkb_variant = [\"\", \"nodeadkeys\"]\n";
    let fixture = live_fixture(&sway, stored)?;
    let window = open(&fixture, Page::Keyboard)?;
    let list = widget::<LayoutList>(&window)?;
    ensure(
        list.shown() == (strings(&["us", "de"]), strings(&["", "nodeadkeys"])),
        &format!("  the list shows {:?}", list.shown()),
    )?;
    ensure(list.rows().len() == 2, "  the list has no row per layout")?;
    // The keys that move and remove a layout work on its row.
    for row in list.rows() {
        ensure(
            row.grab_focus() && GtkWindowExt::focus(&window).as_ref() == Some(&row),
            "  the row of a layout can't have the focus",
        )?;
    }
    list.move_layout(1, 0);
    wait_for_model(&fixture.model)?;
    let banner = window.safety_banner().unwrap_or_default();
    ensure(
        banner.starts_with("Keep the change to Layouts? Reverting in "),
        &format!("  the banner says {banner:?}"),
    )?;
    ensure(
        list.shown() == (strings(&["de", "us"]), strings(&["nodeadkeys", ""])),
        &format!("  the list shows {:?} while the change waits", list.shown()),
    )?;
    ensure(
        sway.commands()
            .last()
            .is_some_and(|command| command.ends_with(r#"xkb_variant "nodeadkeys,""#)),
        &format!("  sway got {:?}", sway.commands()),
    )?;
    window.keep_button().emit_clicked();
    wait_for_model(&fixture.model)?;
    ensure(
        shown(&fixture.model, LAYOUTS)? == (Value::List(strings(&["de", "us"])), true)
            && shown(&fixture.model, VARIANTS)? == (Value::List(strings(&["nodeadkeys"])), true),
        "  the kept layouts and variants aren't stored",
    )?;
    window.destroy();
    Ok(())
}

/// A layout added with the safety net is gone after Revert; the last layout can't be removed.
pub(crate) fn check_layout_add_remove() -> Outcome {
    let sway = laptop();
    let fixture = live_fixture(&sway, STORED)?;
    let window = open(&fixture, Page::Keyboard)?;
    let list = widget::<LayoutList>(&window)?;
    ensure(
        list.shown() == (strings(&["us"]), strings(&[""])),
        &format!("  the list shows {:?}", list.shown()),
    )?;
    let removes: Vec<gtk::Button> = list
        .rows()
        .iter()
        .flat_map(all::<gtk::Button>)
        .filter(|button| !button.is::<gtk::ToggleButton>())
        .collect();
    ensure(
        removes.len() == 1 && removes.iter().all(|button| !button.is_sensitive()),
        "  the last layout can be removed",
    )?;
    list.remove(0);
    wait_for_model(&fixture.model)?;
    ensure(
        window.safety_banner().is_none() && sway.commands().is_empty(),
        "  removing the last layout was tried",
    )?;
    list.add("de", "nodeadkeys");
    wait_for_model(&fixture.model)?;
    ensure(
        list.shown() == (strings(&["us", "de"]), strings(&["", "nodeadkeys"])),
        &format!("  the list shows {:?} after adding", list.shown()),
    )?;
    ensure(
        window.safety_banner().is_none() && shown(&fixture.model, LAYOUTS)?.1,
        "  an added layout isn't stored at once",
    )?;
    // The same is there once, with another variant it isn't the same.
    list.add("de", "nodeadkeys");
    wait_for_model(&fixture.model)?;
    ensure(list.rows().len() == 2, "  a layout is there twice")?;
    list.set_variant(1, "");
    wait_for_model(&fixture.model)?;
    ensure(window.safety_banner().is_some(), "  a variant isn't tried")?;
    // Another change keeps the one that waits.
    list.add("de", "nodeadkeys");
    wait_for_model(&fixture.model)?;
    ensure(
        window.safety_banner().is_none()
            && list.shown()
                == (
                    strings(&["us", "de", "de"]),
                    strings(&["", "", "nodeadkeys"]),
                ),
        &format!("  the list shows {:?} after another change", list.shown()),
    )?;
    list.add("fr", "");
    wait_for_model(&fixture.model)?;
    list.add("gb", "");
    wait_for_model(&fixture.model)?;
    ensure(
        list.rows().len() == 4 && !list.add_button().is_sensitive(),
        "  a fifth layout can be added",
    )?;
    window.destroy();
    Ok(())
}

/// A variant that was left over doesn't come back with the next layout.
pub(crate) fn check_leftover_variant() -> Outcome {
    let sway = laptop();
    let stored = "version = 1\n\n[input.keyboard]\nxkb_variant = [\"\", \"dvorak\"]\n";
    let fixture = live_fixture(&sway, stored)?;
    let window = open(&fixture, Page::Keyboard)?;
    let list = widget::<LayoutList>(&window)?;
    list.add("de", "");
    wait_for_model(&fixture.model)?;
    ensure(
        list.shown() == (strings(&["us", "de"]), strings(&["", ""])),
        &format!("  the list shows {:?}", list.shown()),
    )?;
    window.destroy();
    Ok(())
}

/// The search has the best layout first, and one that is in the list can't be picked.
pub(crate) fn check_layout_search() -> Outcome {
    let sway = laptop();
    let fixture = live_fixture(&sway, STORED)?;
    let window = open(&fixture, Page::Keyboard)?;
    let list = widget::<LayoutList>(&window)?;
    let popover = list.add_button().popover().ok_or("  no popover")?;
    list.add_button().popup();
    let entry = all::<gtk::SearchEntry>(popover.upcast_ref())
        .into_iter()
        .next()
        .ok_or("  no search")?;
    entry.set_text("english us");
    let is_us = |row: &gtk::ListBoxRow| {
        let labels = all::<gtk::Label>(row.upcast_ref());
        labels.iter().any(|label| label.text() == "English (US)")
    };
    ensure(
        run_until(Duration::from_secs(5), || {
            list.results().first().is_some_and(is_us)
        }),
        "  English (US) isn't the first result",
    )?;
    ensure(
        list.results()
            .first()
            .is_some_and(|row| !row.is_sensitive()),
        "  a layout that is in the list can be added",
    )?;
    entry.set_text("gb");
    entry.emit_activate();
    wait_for_model(&fixture.model)?;
    ensure(
        list.shown().0 == strings(&["us", "gb"]),
        &format!("  Enter adds {:?}", list.shown()),
    )?;
    window.destroy();
    Ok(())
}

/// The picture shows the first layout, and one that was added by itself. With several, they can be
/// picked.
pub(crate) fn check_layout_picture() -> Outcome {
    let sway = laptop();
    let fixture = live_fixture(&sway, STORED)?;
    let window = open(&fixture, Page::Keyboard)?;
    let list = widget::<LayoutList>(&window)?;
    let whole = widget::<LayoutPicture>(&window)?;
    let picture = all::<KeyPicture>(whole.upcast_ref())
        .into_iter()
        .next()
        .ok_or("  no picture")?;
    let layouts = all::<Segments>(whole.upcast_ref())
        .into_iter()
        .next()
        .ok_or("  nothing to pick a layout with")?;
    let types = |text: &str| {
        let text = Some(KeyText::Types(text.to_owned()));
        run_until(Duration::from_secs(10), || {
            picture.keys().iter().any(|key| key.texts[0] == text)
        })
    };
    ensure(types("q") && !layouts.is_visible(), "  no US layout alone")?;
    ensure(
        picture.keys().iter().all(|key| key.texts[2].is_none()),
        "  the US layout has an AltGr",
    )?;
    list.add("de", "nodeadkeys");
    wait_for_model(&fixture.model)?;
    ensure(types("ü"), "  the added layout doesn't show")?;
    ensure(
        layouts.is_visible() && layouts.picked() == Some(1),
        "  the layouts can't be picked",
    )?;
    layouts.pick(0);
    ensure(types("["), "  the picked layout doesn't show")?;
    list.remove(1);
    wait_for_model(&fixture.model)?;
    ensure(
        !layouts.is_visible(),
        "  the layout that is gone can be picked",
    )?;
    window.destroy();
    Ok(())
}

/// The swap switch and an option of the browser try the options through the safety net.
pub(crate) fn check_xkb_options() -> Outcome {
    let sway = laptop();
    let fixture = live_fixture(&sway, STORED)?;
    let window = open(&fixture, Page::Keyboard)?;
    let content = window
        .content()
        .ok_or_else(|| "  no content pane".to_owned())?;
    let swap_switch = all::<Switch>(&content)
        .into_iter()
        .find(|switch| {
            switch.accessible_role() == gtk::AccessibleRole::Switch
                && switch.tooltip_text().is_none()
                && switch.ancestor(SettingRow::static_type()).is_none()
        })
        .ok_or_else(|| "  no swap switch".to_owned())?;
    swap_switch.set_active(true);
    wait_for_model(&fixture.model)?;
    ensure(
        shown(&fixture.model, XKB_OPTIONS)?
            == (Value::List(strings(&["ctrl:swap_lalt_lctl"])), false),
        "  the swap switch doesn't try its option",
    )?;
    window.revert_button().emit_clicked();
    wait_for_model(&fixture.model)?;
    ensure(
        !swap_switch.active(),
        "  the switch doesn't show the old value",
    )?;

    let browser = widget::<OptionBrowser>(&window)?;
    browser
        .folding()
        .ok_or("  the browser has nothing to unfold")?
        .set_open(true);
    if let Some(check) = browser.check("compose:ralt") {
        check.set_active(true);
        wait_for_model(&fixture.model)?;
        ensure(
            shown(&fixture.model, XKB_OPTIONS)? == (Value::List(strings(&["compose:ralt"])), false),
            "  the browser doesn't try its option",
        )?;
        window.keep_button().emit_clicked();
        wait_for_model(&fixture.model)?;
        ensure(
            shown(&fixture.model, XKB_OPTIONS)? == (Value::List(strings(&["compose:ralt"])), true),
            "  the kept option isn't stored",
        )?;
    }
    window.destroy();
    Ok(())
}

/// The model is a drop-down, and _Active layout_ lists sway's layouts and switches them.
pub(crate) fn check_model_and_active_layout() -> Outcome {
    let sway = obedient_with_inputs(
        SWAY_1_10,
        format!("[{KEYBOARD_WITH_LAYOUTS}, {MOUSE}, {TOUCHPAD}]"),
    );
    let fixture = live_fixture(&sway, STORED)?;
    let window = open(&fixture, Page::Keyboard)?;
    let model_row = row(&window, "input.keyboard.xkb_model")?;
    ensure(
        model_row
            .controls()
            .iter()
            .any(ObjectExt::is::<gtk::DropDown>),
        "  the keyboard model isn't a drop-down",
    )?;
    let content = window
        .content()
        .ok_or_else(|| "  no content pane".to_owned())?;
    let active = all::<gtk::DropDown>(&content)
        .into_iter()
        .find(|dropdown| {
            dropdown
                .model()
                .and_downcast::<gtk::StringList>()
                .and_then(|labels| labels.string(1))
                .is_some_and(|label| label == "German (no dead keys)")
        })
        .ok_or_else(|| "  no drop-down with the layouts sway reports".to_owned())?;
    ensure(
        active.is_sensitive(),
        "  the active layout can't be switched",
    )?;
    active.set_selected(1);
    wait_for_model(&fixture.model)?;
    ensure(
        sway.commands()
            .last()
            .is_some_and(|command| command == "input type:keyboard xkb_switch_layout 1"),
        &format!("  sway got {:?}", sway.commands()),
    )?;
    window.destroy();
    Ok(())
}
