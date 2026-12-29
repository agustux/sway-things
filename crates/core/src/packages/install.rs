// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The answer to how something is installed, and how it is worded on every page.

use super::{Installer, Manager, Name, Nix, Package};
use crate::i18n::Text;
use crate::msg;
use crate::shell::Snippet;

/// Where a package is said to be when it is only in the AUR.
const AUR: &str = "https://aur.archlinux.org/packages/";

/// How the user installs something: what to run or to write, and where to get what the
/// distribution doesn't package.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Install {
    snippet: Option<Snippet>,
    note: Option<Text>,
    elsewhere: Vec<Text>,
}

impl Install {
    /// The command to run, or on NixOS the lines to add, if a package has any of it.
    pub fn snippet(&self) -> Option<&Snippet> {
        self.snippet.as_ref()
    }

    /// What to know about [`Install::snippet`]: that it builds from the AUR, or where the line
    /// goes. `None` for a plain command.
    pub fn note(&self) -> Option<&Text> {
        self.note.as_ref()
    }

    /// A sentence for each part no package has: where to get it.
    pub fn elsewhere(&self) -> &[Text] {
        &self.elsewhere
    }

    /// All of it in words, for a text without its own: [`Install::elsewhere`], then what to do
    /// with [`Install::snippet`], which is shown after it.
    pub fn hint(&self) -> Text {
        let lead = self.snippet.is_some().then(|| {
            self.note
                .clone()
                .unwrap_or_else(|| msg!("Install it with this command:").into())
        });
        self.elsewhere
            .iter()
            .cloned()
            .chain(lead)
            .reduce(after)
            .unwrap_or_else(|| Text::data(""))
    }

    /// `text`, then [`Install::hint`].
    pub fn hint_after(&self, text: impl Into<Text>) -> Text {
        after(text.into(), self.hint())
    }
}

/// `second` after `first`.
fn after(first: Text, second: Text) -> Text {
    // TRANSLATORS: Two sentences after each other.
    Text::new(msg!("{first} {second}"))
        .text("first", first)
        .text("second", second)
}

impl Installer {
    /// How to install `packages` here, each once.
    pub fn install(self, packages: &[&Package]) -> Install {
        let mut wanted: Vec<&Package> = Vec::new();
        for package in packages {
            if !wanted.contains(package) {
                wanted.push(package);
            }
        }
        match self.manager {
            None => Install {
                elsewhere: wanted.iter().map(|package| unknown(package)).collect(),
                ..Install::default()
            },
            Some(Manager::Nix) => nix(&wanted),
            Some(manager) => self.command(manager, &wanted),
        }
    }

    /// The names of the packages of `package` here; empty where there are none.
    pub fn names(self, package: &Package) -> Vec<&'static str> {
        let Some(manager) = self.manager else {
            return Vec::new();
        };
        let name = match manager {
            Manager::Zypper => package.zypper,
            Manager::Dnf => package.dnf,
            Manager::Apt => package.apt,
            Manager::Pacman => package.pacman,
            Manager::Xbps => package.xbps,
            Manager::Apk => package.apk,
            Manager::Emerge => package.emerge,
            Manager::Nix => {
                return match package.nix {
                    Nix::Same | Nix::Option(_) => vec![package.name],
                    Nix::Attribute(name) | Nix::Font(name) => vec![name],
                };
            }
        };
        match name {
            Name::Same | Name::Aur => vec![package.name],
            Name::As(name) => vec![name],
            Name::Several(names) => names.to_vec(),
            Name::Missing => Vec::new(),
        }
    }

    /// The answer for a distribution whose `manager` takes a command.
    fn command(self, manager: Manager, packages: &[&Package]) -> Install {
        let mut names: Vec<&'static str> = Vec::new();
        let mut elsewhere = Vec::new();
        let mut from_aur = false;
        for package in packages {
            let is_aur = manager == Manager::Pacman && package.pacman == Name::Aur;
            let found = self.names(package);
            if is_aur && self.aur.is_none() {
                elsewhere.push(in_the_aur(package));
            } else if found.is_empty() {
                elsewhere.push(unpackaged(package));
            } else {
                from_aur |= is_aur;
                for name in found {
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
            }
        }
        let command = match self.aur {
            Some(helper) if from_aur => Some(helper.command()),
            _ => manager.command(),
        };
        let snippet = command
            .filter(|_| !names.is_empty())
            .map(|command| Snippet::Command(format!("{command} {}", names.join(" "))));
        Install {
            snippet,
            note: from_aur.then(|| msg!("This command builds it from the AUR:").into()),
            elsewhere,
        }
    }
}

/// The answer for NixOS: attributes for one list of the configuration, or whole lines.
fn nix(packages: &[&Package]) -> Install {
    let list = |package: &Package| match package.nix {
        Nix::Same => Some(("environment.systemPackages", package.name)),
        Nix::Attribute(name) => Some(("environment.systemPackages", name)),
        Nix::Font(name) => Some(("fonts.packages", name)),
        Nix::Option(_) => None,
    };
    let lists: Vec<_> = packages
        .iter()
        .filter_map(|package| list(package))
        .collect();
    let same = lists.first().map(|(first, _)| *first).filter(|first| {
        lists.len() == packages.len() && lists.iter().all(|(option, _)| option == first)
    });
    let (note, lines): (Text, Vec<String>) = match same {
        Some(option) => (
            Text::new(msg!("Add this to {option} in your NixOS configuration:"))
                .arg("option", option),
            lists
                .iter()
                .map(|(_, name)| format!("pkgs.{name}"))
                .collect(),
        ),
        None => (
            msg!("Add this to your NixOS configuration:").into(),
            packages
                .iter()
                .map(|package| match (package.nix, list(package)) {
                    (Nix::Option(line), _) => line.to_owned(),
                    (_, Some((option, name))) => format!("{option} = [ pkgs.{name} ];"),
                    (_, None) => String::new(),
                })
                .collect(),
        ),
    };
    Install {
        snippet: (!lines.is_empty()).then(|| Snippet::Line(lines.join("\n"))),
        note: (!packages.is_empty()).then_some(note),
        elsewhere: Vec::new(),
    }
}

/// Where to get `package`, which this distribution doesn't have.
fn unpackaged(package: &Package) -> Text {
    Text::new(msg!(
        "This distribution has no package of {name}. Get it from {home}."
    ))
    .arg("name", package.name)
    .arg("home", package.home)
}

/// Where the AUR has `package`, without a helper that would build it.
fn in_the_aur(package: &Package) -> Text {
    Text::new(msg!("{name} is in the AUR, at {home}."))
        .arg("name", package.name)
        .arg("home", format!("{AUR}{}", package.name))
}

/// How to get `package` on a distribution Sway Things doesn't know.
fn unknown(package: &Package) -> Text {
    Text::new(msg!(
        "Install {name} with your package manager, or get it from {home}."
    ))
    .arg("name", package.name)
    .arg("home", package.home)
}
