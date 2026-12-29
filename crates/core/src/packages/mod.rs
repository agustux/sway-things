// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! How the user installs a program or a font on this system: the one place that knows the
//! distributions and their packages.
//!
//! [`Installer::detect`] reads the package manager from os-release(5) and looks for a helper of the
//! AUR. [`Installer::install`] answers for one or more entries of the [table](mod@table): a command
//! or a line of the NixOS configuration to copy, and where to get what the distribution doesn't
//! package. All of it is only shown, never run.

mod install;
mod noto;
mod table;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::OnceLock;

use crate::delegate::find_program;
use crate::os_release::{OS_RELEASE, field as os_release_field};

pub use install::Install;
pub use noto::fonts_with;
pub use table::*;

/// Something Sway Things may ask the user to install, and its package on each distribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Package {
    /// Its name, to show, and the name of the package where the distribution uses the same.
    pub name: &'static str,
    /// The programs it brings that Sway Things looks for.
    pub programs: &'static [&'static str],
    /// Its home, where to get it where no package has it.
    pub home: &'static str,
    zypper: Name,
    dnf: Name,
    apt: Name,
    pacman: Name,
    xbps: Name,
    apk: Name,
    emerge: Name,
    nix: Nix,
}

/// What a distribution calls a package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Name {
    /// By the entry's own name.
    Same,
    /// By another name.
    As(&'static str),
    /// Several packages that belong together.
    Several(&'static [&'static str]),
    /// By the entry's own name, but only in the AUR.
    Aur,
    /// It doesn't package it.
    Missing,
}

/// What the NixOS configuration needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Nix {
    /// The attribute of nixpkgs with the entry's own name, among the system's packages.
    Same,
    /// Another attribute of nixpkgs, among the system's packages.
    Attribute(&'static str),
    /// An attribute of nixpkgs, among the fonts.
    Font(&'static str),
    /// An option of its own, as the whole line.
    Option(&'static str),
}

/// The entry with `program`, if Sway Things asks for it.
pub fn of_program(program: &str) -> Option<&'static Package> {
    ALL.iter()
        .find(|package| package.programs.contains(&program))
}

/// A package manager of the distributions sway runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manager {
    /// openSUSE.
    Zypper,
    /// Fedora.
    Dnf,
    /// Debian and Ubuntu.
    Apt,
    /// Arch Linux.
    Pacman,
    /// Void Linux.
    Xbps,
    /// Alpine Linux.
    Apk,
    /// Gentoo.
    Emerge,
    /// NixOS, whose packages are declared in the system's configuration.
    Nix,
}

impl Manager {
    /// Every package manager.
    pub const ALL: [Self; 8] = [
        Self::Zypper,
        Self::Dnf,
        Self::Apt,
        Self::Pacman,
        Self::Xbps,
        Self::Apk,
        Self::Emerge,
        Self::Nix,
    ];

    /// The manager of the system installed below `root`, from its os-release file; `None` for a
    /// distribution Sway Things doesn't know.
    pub fn read_at(root: &Path) -> Option<Self> {
        let text = OS_RELEASE.iter().find_map(|file| {
            std::fs::read_to_string(root.join(file.trim_start_matches('/'))).ok()
        })?;
        Self::of(&text)
    }

    /// The manager of the distribution the os-release text `text` describes: by its `ID`, else
    /// the first of `ID_LIKE` that is known.
    pub fn of(text: &str) -> Option<Self> {
        let id = os_release_field(text, "ID").unwrap_or_default();
        let like = os_release_field(text, "ID_LIKE").unwrap_or_default();
        std::iter::once(id.as_str())
            .chain(like.split_whitespace())
            .find_map(|id| match id {
                "suse" | "sles" => Some(Self::Zypper),
                id if id.starts_with("opensuse") => Some(Self::Zypper),
                "fedora" | "rhel" | "centos" => Some(Self::Dnf),
                "debian" | "ubuntu" => Some(Self::Apt),
                "arch" | "archlinux" | "manjaro" | "endeavouros" => Some(Self::Pacman),
                "void" => Some(Self::Xbps),
                "alpine" => Some(Self::Apk),
                "gentoo" => Some(Self::Emerge),
                "nixos" => Some(Self::Nix),
                _ => None,
            })
    }

    /// The command that adds locales, to show beside the list of languages; `None` where Sway
    /// Things doesn't know it.
    pub const fn add_locales(self) -> Option<&'static str> {
        match self {
            Self::Zypper => Some("sudo zypper install glibc-locale"),
            Self::Dnf => Some("sudo dnf install glibc-all-langpacks"),
            Self::Apt => Some("sudo dpkg-reconfigure locales"),
            Self::Pacman => Some("sudoedit /etc/locale.gen && sudo locale-gen"),
            Self::Xbps => {
                Some("sudoedit /etc/default/libc-locales && sudo xbps-reconfigure -f glibc-locales")
            }
            Self::Apk | Self::Emerge | Self::Nix => None,
        }
    }

    /// The command that installs what follows it; `None` for NixOS, which has none.
    const fn command(self) -> Option<&'static str> {
        match self {
            Self::Zypper => Some("sudo zypper install"),
            Self::Dnf => Some("sudo dnf install"),
            Self::Apt => Some("sudo apt install"),
            Self::Pacman => Some("sudo pacman -S"),
            Self::Xbps => Some("sudo xbps-install -S"),
            // Alpine sets up doas and has no sudo of its own accord.
            Self::Apk => Some("doas apk add"),
            Self::Emerge => Some("sudo emerge --ask"),
            Self::Nix => None,
        }
    }
}

/// A program that builds packages of the AUR and installs them like pacman's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AurHelper {
    /// paru.
    Paru,
    /// yay.
    Yay,
}

impl AurHelper {
    /// Every helper, in the order they are preferred.
    pub const ALL: [Self; 2] = [Self::Paru, Self::Yay];

    /// Its program.
    pub const fn program(self) -> &'static str {
        match self {
            Self::Paru => "paru",
            Self::Yay => "yay",
        }
    }

    /// The command that installs what follows it, from Arch and the AUR alike.
    const fn command(self) -> &'static str {
        match self {
            Self::Paru => "paru -S",
            Self::Yay => "yay -S",
        }
    }
}

/// What installs packages on a system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Installer {
    /// The package manager; `None` for a distribution Sway Things doesn't know.
    pub manager: Option<Manager>,
    /// The helper for the AUR, on Arch Linux.
    pub aur: Option<AurHelper>,
}

impl Installer {
    /// What installs packages on this system. Looked up once, by the first call; the later ones
    /// get the same answer without reading, so a caller that must not wait for the disk makes the
    /// first call elsewhere.
    pub fn detect() -> Self {
        static DETECTED: OnceLock<Installer> = OnceLock::new();
        *DETECTED.get_or_init(|| {
            let manager = Manager::read_at(Path::new("/"));
            let path = std::env::var_os("PATH");
            let aur = AurHelper::ALL
                .into_iter()
                .filter(|_| manager == Some(Manager::Pacman))
                .find(|helper| find_program(helper.program(), path.as_deref()).is_some());
            Self { manager, aur }
        })
    }

    /// The installer with `manager` and no helper for the AUR.
    pub const fn with(manager: Manager) -> Self {
        Self {
            manager: Some(manager),
            aur: None,
        }
    }
}
