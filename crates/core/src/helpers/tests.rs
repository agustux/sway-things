// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::*;
use crate::capture::tools;
use crate::packages;
use crate::paths::Paths;
use crate::registry::Group;

/// Programs the code looks for by name that aren't helpers, each with the reason.
const NOT_HELPERS: [(&str, &str); 2] = [
    ("fc-list", "fontconfig is part of GTK"),
    ("swaybar", "a part of sway"),
];

/// Nothing is missing.
const NOTHING: [(&str, &str); 0] = [];

/// The state with `text` as settings.toml.
fn state(text: &str) -> (tempfile::TempDir, State) {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config");
    std::fs::create_dir_all(config.join("settings.d")).unwrap();
    std::fs::write(config.join("settings.toml"), text).unwrap();
    let paths = Paths::new(&config, &dir.path().join("state"), "laptop").unwrap();
    let state = State::load(Registry::builtin(), paths);
    (dir, state)
}

/// What is missing for `text` as settings.toml where only `installed` are there.
fn missing(text: &str, installed: &[&str]) -> Vec<(&'static str, &'static str)> {
    let (_dir, state) = state(text);
    let look = Look::with(|program| installed.contains(&program), Installer::default());
    missing_for(&state, &look)
        .into_iter()
        .map(|unmet| (unmet.key, unmet.helper.name))
        .collect()
}

/// The Rust files below `dir`, without those of tests.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" {
                sources(&path, found);
            }
        } else if path.extension().is_some_and(|it| it == "rs") && name != "tests.rs" {
            found.push(path);
        }
    }
}

/// The string literals right after `before` in `text`.
fn literals_after(text: &str, before: &str) -> Vec<String> {
    text.split(before)
        .skip(1)
        .filter_map(|rest| rest.trim_start().strip_prefix('"')?.split('"').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_program_is_there_once() {
    let mut names = BTreeSet::new();
    let mut programs = BTreeSet::new();
    for helper in all() {
        assert!(names.insert(helper.name), "{} twice", helper.name);
        assert!(!helper.pages.is_empty(), "{}", helper.name);
        assert!(!helper.programs.is_empty(), "{}", helper.name);
        for program in helper.programs {
            assert!(programs.insert(program), "{program} twice");
            assert!(
                helper.package.programs.contains(program),
                "{program} isn't in the package {}",
                helper.package.name
            );
        }
        if let Kind::Started(key) = helper.kind {
            let setting = Registry::builtin().get(key).unwrap();
            assert!(helper.pages.contains(&setting.page()), "{}", helper.name);
        }
    }
    for entry in ENTRIES {
        if let Entry::OneOf(job) = entry {
            assert!(job.helpers.len() > 1, "{:?}", job.title);
        }
        // They share a row, which links to the pages of the first.
        for helper in entry.helpers() {
            assert_eq!(helper.pages, entry.pages(), "{}", helper.name);
        }
    }
}

#[test]
fn the_entries_follow_the_sidebar() {
    let positions: Vec<usize> = ENTRIES
        .iter()
        .map(|entry| {
            let group = entry.pages()[0].group();
            Group::ALL.iter().position(|it| *it == group).unwrap()
        })
        .collect();
    assert!(positions.is_sorted(), "{positions:?}");
}

#[test]
fn what_a_setting_or_a_page_needs_is_in_the_catalog() {
    let mut wanted: BTreeSet<String> = Registry::builtin()
        .iter()
        .map(Setting::requirements)
        .flat_map(|needed| needed.tools.iter().chain(needed.one_of))
        .map(|program| (*program).to_owned())
        .collect();
    let capture = tools::ALL
        .into_iter()
        .chain(tools::LAUNCHERS.map(|launcher| launcher.program));
    wanted.extend(capture.map(|program| program.name.to_owned()));
    wanted.extend(crate::delegate::SCAN_APPS.map(|app| app.tool.program.to_owned()));
    wanted.extend(crate::night_light::Tool::ALL.map(|tool| tool.name().to_owned()));
    let mut files = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    sources(&root.join("src"), &mut files);
    sources(&root.join("../gui/src"), &mut files);
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        // What a module tests with isn't looked up by the app.
        let text = text.split("#[cfg(test)]\nmod tests {").next().unwrap();
        for before in ["find_program(", "program: ", "tool: "] {
            wanted.extend(literals_after(text, before));
        }
    }
    assert!(wanted.contains("kanshi") && wanted.contains("nm-connection-editor"));
    let exempt = NOT_HELPERS.map(|(name, _)| name);
    for name in exempt {
        assert!(wanted.contains(name), "nothing looks for {name} any more");
    }
    let unknown: Vec<&String> = wanted
        .iter()
        .filter(|program| of_program(program).is_none() && !exempt.contains(&program.as_str()))
        .collect();
    assert_eq!(unknown, [] as [&str; 0], "not in the catalog");
}

#[test]
fn a_helper_needs_all_of_its_programs() {
    let look = |installed: &'static [&'static str]| {
        Look::with(|program| installed.contains(&program), Installer::default())
    };
    let clipboard = of_program("wl-paste").unwrap();
    assert_eq!(clipboard.package, &packages::WL_CLIPBOARD);
    assert!(!look(&["wl-copy"]).has(clipboard));
    assert!(look(&["wl-copy", "wl-paste"]).has(clipboard));
}

#[test]
fn a_setting_that_is_on_needs_its_program() {
    let idle = "version = 1\n\n[idle]\nenabled = true\n";
    assert_eq!(missing(idle, &[]), [("idle.enabled", "swayidle")]);
    assert_eq!(missing(idle, &["swayidle"]), NOTHING);
    assert_eq!(
        missing("version = 1\n\n[idle]\nenabled = false\n", &[]),
        NOTHING
    );
    // A setting whose switch is off does nothing, so it needs nothing.
    assert_eq!(
        missing("version = 1\n\n[idle]\nsuspend_ac = true\n", &[]),
        NOTHING
    );
}

#[test]
fn the_media_keys_need_swayosd_only_with_the_display() {
    let keys = "version = 1\n\n[shortcuts.media]\nvolume = true\n";
    let osd = "version = 1\n\n[shortcuts.media]\nvolume = true\nvolume_osd = true\n";
    let only_osd = "version = 1\n\n[shortcuts.media]\nvolume_osd = true\n";
    assert_eq!(missing(keys, &[]), [("shortcuts.media.volume", "wpctl")]);
    assert_eq!(
        missing(osd, &[]),
        [("shortcuts.media.volume_osd", "swayosd")]
    );
    assert_eq!(missing(only_osd, &[]), NOTHING);
}

#[test]
fn a_choice_needs_the_program_it_names() {
    let on = "version = 1\n\n[night_light]\nenabled = true\n";
    let gammastep = "version = 1\n\n[night_light]\nenabled = true\ntool = \"gammastep\"\n";
    assert_eq!(missing(on, &[]), [("night_light.enabled", "wlsunset")]);
    assert_eq!(
        missing(gammastep, &["wlsunset"]),
        [("night_light.tool", "gammastep")]
    );
    assert_eq!(
        missing("version = 1\n\n[night_light]\ntool = \"gammastep\"\n", &[]),
        NOTHING
    );
    assert_eq!(
        missing("version = 1\n\n[notifications]\nstart = \"mako\"\n", &[]),
        [("notifications.start", "mako")]
    );
    assert_eq!(
        missing("version = 1\n\n[notifications]\nstart = \"none\"\n", &[]),
        NOTHING
    );
}

/// The setting with `key`.
fn setting(key: &str) -> &'static Setting {
    Registry::builtin().get(key).unwrap()
}

/// What `key` lacks for `text` as settings.toml where only `installed` are there.
fn lack(text: &str, key: &str, installed: &[&str]) -> Lack {
    let (_dir, state) = state(text);
    let look = Look::with(|program| installed.contains(&program), Installer::default());
    Lack::of(&state, setting(key), &look)
}

#[test]
fn a_setting_lacks_each_program_it_needs_once() {
    let clipboard = lack("", "clipboard.enabled", &[]);
    // wl-paste and wl-copy are one package.
    assert_eq!(
        clipboard.text().english(),
        "Requires cliphist and wl-clipboard"
    );
    assert_eq!(
        lack("", "clipboard.enabled", &["wl-copy", "wl-paste"])
            .names()
            .english(),
        "cliphist"
    );
    assert!(lack("", "lock.look", &["swaylock"]).is_empty());
    assert!(lack("", "windows.gaps.inner", &[]).is_empty());
}

#[test]
fn one_of_several_programs_is_enough() {
    let none = lack("", "night_light.enabled", &[]);
    assert_eq!(none.text().english(), "Requires wlsunset or gammastep");
    let fedora = Installer {
        manager: Some(packages::Manager::Dnf),
        ..Installer::default()
    };
    // Only one of them is to be installed.
    assert_eq!(none.to_install(fedora).len(), 1);
    assert!(lack("", "night_light.enabled", &["gammastep"]).is_empty());
}

#[test]
fn what_is_told_elsewhere_is_left_out() {
    let lock = lack("", "idle.lock", &[]);
    assert_eq!(lock.names().english(), "swayidle and swaylock");
    let swayidle = of_program("swayidle").unwrap();
    assert_eq!(lock.without(&[swayidle]).names().english(), "swaylock");
}

#[test]
fn media_keys_with_the_on_screen_display_need_only_that() {
    let on = "[shortcuts.media]\nvolume = true\nvolume_osd = true\n";
    assert_eq!(
        lack("", "shortcuts.media.volume", &[]).names().english(),
        "wpctl"
    );
    assert!(lack(on, "shortcuts.media.volume", &[]).is_empty());
    assert_eq!(
        lack(on, "shortcuts.media.volume_osd", &[])
            .names()
            .english(),
        "swayosd"
    );
}
