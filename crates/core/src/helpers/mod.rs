// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The helper programs: every program Sway Things works with, what it is for, the pages that use
//! it and its package ([`ENTRIES`]). The Helper Programs page, the system details and the checkup
//! read this one catalog.
//!
//! Where one of several programs is enough, such as a notification daemon, they are one [`Job`].
//! [`Lack`] is what a setting needs that isn't installed, which locks its row, and [`missing_for`]
//! finds the settings that are on while the program they need isn't installed.

mod catalog;
#[cfg(test)]
mod tests;

use std::ffi::OsStr;

use crate::bindings::ours::{GROUPS, Group};
use crate::delegate::find_program;
use crate::i18n::{Msg, Text};
use crate::msg;
use crate::packages::{Installer, Package};
use crate::registry::{self, Page, Registry, Setting, Value};
use crate::state::State;

pub use catalog::ENTRIES;

/// A program Sway Things works with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Helper {
    /// Its name, to show: what it is called on the command line.
    pub name: &'static str,
    /// Its executables that Sway Things needs, all of them.
    pub programs: &'static [&'static str],
    /// What installs it.
    pub package: &'static Package,
    /// What it is for.
    pub purpose: Msg,
    /// The pages that use it, the main one first.
    pub pages: &'static [Page],
    /// How it runs.
    pub kind: Kind,
}

/// How a helper runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// It keeps running with settings of its own, and the user or their sway config starts it.
    Server,
    /// Sway Things starts it while the setting with this key is on.
    Started(&'static str),
    /// A page or a key runs it when it is needed.
    Command,
}

/// Something one of several helpers is enough for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    /// What it is called, such as “Notification daemon”.
    pub title: Msg,
    /// The helpers that do it, the one suggested first.
    pub helpers: &'static [Helper],
}

/// An entry of the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// A helper nothing else stands in for.
    One(Helper),
    /// Helpers of which one is enough.
    OneOf(Job),
}

impl Entry {
    /// Its helpers.
    pub fn helpers(&self) -> &[Helper] {
        match self {
            Self::One(helper) => std::slice::from_ref(helper),
            Self::OneOf(job) => job.helpers,
        }
    }

    /// The pages that use it, the main one first.
    pub fn pages(&self) -> &'static [Page] {
        self.helpers().first().map_or(&[], |helper| helper.pages)
    }
}

/// Every helper of the catalog.
pub fn all() -> impl Iterator<Item = &'static Helper> {
    ENTRIES.iter().flat_map(Entry::helpers)
}

/// The helper with the executable `program`.
pub fn of_program(program: &str) -> Option<&'static Helper> {
    all().find(|helper| helper.programs.contains(&program))
}

/// Which helpers are installed, and what installs the others.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Look {
    installed: Vec<&'static str>,
    /// What installs a missing one.
    pub installer: Installer,
}

impl Look {
    /// Looks for every helper in the directories of `path`, a `$PATH` value. That reads each
    /// directory for each program, so an app does it off its main context.
    pub fn read(path: Option<&OsStr>) -> Self {
        Self::with(
            |program| find_program(program, path).is_some(),
            Installer::detect(),
        )
    }

    /// The look where `there` says which programs are installed.
    pub fn with(there: impl Fn(&str) -> bool, installer: Installer) -> Self {
        Self {
            installed: all()
                .filter(|helper| helper.programs.iter().all(|program| there(program)))
                .map(|helper| helper.name)
                .collect(),
            installer,
        }
    }

    /// Whether `helper` is installed.
    pub fn has(&self, helper: &Helper) -> bool {
        self.installed.contains(&helper.name)
    }
}

/// The programs a setting needs that aren't installed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Lack {
    /// Each of these is needed.
    pub all: Vec<&'static Helper>,
    /// One of these is needed, and none is installed.
    pub one_of: Vec<&'static Helper>,
}

impl Lack {
    /// What `setting` lacks with the settings in `state`, as `look` tells.
    pub fn of(state: &State, setting: &Setting, look: &Look) -> Self {
        let requirements = setting.requirements();
        // With the on-screen display, swayosd-client does what the group's program does.
        let tools = match Group::of(setting.key()) {
            Some(group) if group.osd_on(state) => &[],
            _ => requirements.tools,
        };
        let mut all: Vec<&'static Helper> = Vec::new();
        for helper in tools.iter().filter_map(|program| of_program(program)) {
            if !look.has(helper) && !all.contains(&helper) {
                all.push(helper);
            }
        }
        let mut one_of: Vec<&'static Helper> = requirements
            .one_of
            .iter()
            .filter_map(|program| of_program(program))
            .collect();
        if one_of.iter().any(|helper| look.has(helper)) {
            one_of.clear();
        }
        Self { all, one_of }
    }

    /// Whether nothing is missing.
    pub fn is_empty(&self) -> bool {
        self.all.is_empty() && self.one_of.is_empty()
    }

    /// What is left of it without the programs of `said`, which are told elsewhere.
    #[must_use]
    pub fn without(&self, said: &[&'static Helper]) -> Self {
        Self {
            all: self
                .all
                .iter()
                .filter(|helper| !said.contains(helper))
                .copied()
                .collect(),
            one_of: self.one_of.clone(),
        }
    }

    /// The names of the programs: “grim and slurp”, “wlsunset or gammastep”.
    pub fn names(&self) -> Text {
        let name = |helper: &&'static Helper| Text::data(helper.name);
        let one_of = self.one_of.iter().map(name).reduce(|first, second| {
            // TRANSLATORS: Two programs of which one is enough, or a list of them and one more.
            Text::new(msg!("{first} or {second}"))
                .text("first", first)
                .text("second", second)
        });
        self.all
            .iter()
            .map(name)
            .chain(one_of)
            .reduce(|first, second| {
                // TRANSLATORS: Two programs that are both needed, or a list of them and one more.
                Text::new(msg!("{first} and {second}"))
                    .text("first", first)
                    .text("second", second)
            })
            .unwrap_or_else(|| Text::data(""))
    }

    /// What it means for the setting: “Requires swaylock”.
    pub fn text(&self) -> Text {
        // TRANSLATORS: {programs} is a program or several: “swaylock”, “grim and slurp”.
        Text::new(msg!("Requires {programs}")).text("programs", self.names())
    }

    /// What to install: each program that is needed, and of those of which one is enough the first
    /// that `installer` has a package of.
    pub fn to_install(&self, installer: Installer) -> Vec<&'static Helper> {
        let packaged =
            |helper: &&&'static Helper| installer.install(&[helper.package]).snippet().is_some();
        let one = self
            .one_of
            .iter()
            .find(packaged)
            .or_else(|| self.one_of.first());
        self.all.iter().chain(one).copied().collect()
    }
}

/// A setting that is on while a program it needs isn't installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unmet {
    /// The key of the setting.
    pub key: &'static str,
    /// The missing program.
    pub helper: &'static Helper,
}

/// The settings in effect in `state` whose program is missing as `look` tells, each program
/// once, with the first setting that needs it. The settings of Screenshots & Clipboard aren't
/// among them: [`crate::capture::tools::missing_for`] knows which of their programs stand in for each
/// other.
pub fn missing_for(state: &State, look: &Look) -> Vec<Unmet> {
    let mut unmet: Vec<Unmet> = Vec::new();
    for entry in state.entries() {
        let setting = entry.setting;
        if setting.page() == Page::ScreenshotsClipboard || !in_effect(state, setting) {
            continue;
        }
        for program in needs(state, setting, entry.value) {
            let Some(helper) = of_program(program) else {
                continue;
            };
            if !look.has(helper) && !unmet.iter().any(|seen| seen.helper == helper) {
                unmet.push(Unmet {
                    key: setting.key(),
                    helper,
                });
            }
        }
    }
    unmet
}

/// The programs `setting` needs with `value`: those it requires while it is a switch that is on,
/// and the one a choice names. A look or a size stored for a program needs none by itself, since
/// it is kept for when the program is there.
fn needs(state: &State, setting: &Setting, value: &Value) -> Vec<&'static str> {
    match (setting.key(), value) {
        (registry::night_light::TOOL | registry::notifications::START, Value::Choice(id)) => {
            of_program(id)
                .map(|helper| helper.name)
                .into_iter()
                .collect()
        }
        // It is the default, so without a stored one the switch needs it.
        (registry::night_light::ENABLED, Value::Bool(true))
            if state.get(registry::night_light::TOOL, None).is_none() =>
        {
            vec!["wlsunset"]
        }
        // With the on-screen display, swayosd-client does what the group's program does.
        (key, Value::Bool(true))
            if GROUPS
                .iter()
                .any(|group| group.key == key && group.osd_on(state)) =>
        {
            Vec::new()
        }
        (_, Value::Bool(true)) => setting.requirements().tools.to_vec(),
        _ => Vec::new(),
    }
}

/// Whether what `setting` depends on is as it needs it in `state`, so that it does something.
fn in_effect(state: &State, setting: &Setting) -> bool {
    let Some(dependency) = setting.dependency() else {
        return true;
    };
    let Some(on) = Registry::builtin().get(dependency.key) else {
        return true;
    };
    let value = state
        .get(dependency.key, None)
        .cloned()
        .unwrap_or_else(|| on.default_value());
    dependency.when.holds(&value) && in_effect(state, on)
}
