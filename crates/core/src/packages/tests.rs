// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use super::*;
use crate::i18n::Text;
use crate::shell::Snippet;

/// What `installer` says about `packages`: the hint in words, then what to copy.
fn said(installer: Installer, packages: &[&Package]) -> (String, Option<Snippet>) {
    let install = installer.install(packages);
    (install.hint().english(), install.snippet().cloned())
}

fn command(text: &str) -> Snippet {
    Snippet::Command(text.to_owned())
}

const WITH: &str = "Install it with this command:";

#[test]
fn the_manager_follows_id_then_id_like() {
    for (text, manager) in [
        (
            "ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n",
            Manager::Zypper,
        ),
        ("ID=\"opensuse-slowroll\"\n", Manager::Zypper),
        ("ID=fedora\n", Manager::Dnf),
        ("ID=debian\n", Manager::Apt),
        ("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n", Manager::Apt),
        ("ID=arch\n", Manager::Pacman),
        ("ID=cachyos\nID_LIKE=arch\n", Manager::Pacman),
        ("ID=\"void\"\n", Manager::Xbps),
        ("ID=alpine\n", Manager::Apk),
        ("ID=postmarketos\nID_LIKE=\"alpine\"\n", Manager::Apk),
        ("ID=gentoo\n", Manager::Emerge),
        ("ID=nixos\n", Manager::Nix),
    ] {
        assert_eq!(Manager::of(text), Some(manager), "{text}");
    }
    assert_eq!(Manager::of("ID=slackware\n"), None);
    assert_eq!(Manager::of(""), None);
}

#[test]
fn every_distribution_has_its_command() {
    let grim = |manager| said(Installer::with(manager), &[&GRIM]);
    for (manager, line) in [
        (Manager::Zypper, "sudo zypper install grim"),
        (Manager::Dnf, "sudo dnf install grim"),
        (Manager::Apt, "sudo apt install grim"),
        (Manager::Pacman, "sudo pacman -S grim"),
        (Manager::Xbps, "sudo xbps-install -S grim"),
        (Manager::Apk, "doas apk add grim"),
        (Manager::Emerge, "sudo emerge --ask gui-apps/grim"),
    ] {
        assert_eq!(grim(manager), (WITH.to_owned(), Some(command(line))));
    }
}

#[test]
fn a_command_names_every_package_once() {
    assert_eq!(
        said(
            Installer::with(Manager::Zypper),
            &[&SWAYIDLE, &KVANTUM, &SWAYIDLE]
        )
        .1,
        Some(command(
            "sudo zypper install swayidle kvantum-qt6 kvantum-manager"
        ))
    );
    // Both looks are in one package there.
    assert_eq!(
        said(Installer::with(Manager::Pacman), &[&QT_PORTAL, &QT_GTK]).1,
        Some(command("sudo pacman -S qt6-base"))
    );
}

#[test]
fn the_aur_needs_its_helper() {
    let arch = Installer::with(Manager::Pacman);
    assert_eq!(
        said(arch, &[&PWVUCONTROL]),
        (
            "pwvucontrol is in the AUR, at https://aur.archlinux.org/packages/pwvucontrol."
                .to_owned(),
            None
        )
    );
    for (helper, line) in [
        (AurHelper::Paru, "paru -S pwvucontrol grim"),
        (AurHelper::Yay, "yay -S pwvucontrol grim"),
    ] {
        let installer = Installer {
            aur: Some(helper),
            ..arch
        };
        assert_eq!(
            said(installer, &[&PWVUCONTROL, &GRIM]),
            (
                "This command builds it from the AUR:".to_owned(),
                Some(command(line))
            )
        );
        // What Arch packages itself needs no helper.
        assert_eq!(
            said(installer, &[&GRIM]),
            (WITH.to_owned(), Some(command("sudo pacman -S grim")))
        );
    }
}

#[test]
fn nixos_gets_a_line_for_its_configuration() {
    let nixos = Installer::with(Manager::Nix);
    let line = |text: &str| Some(Snippet::Line(text.to_owned()));
    assert_eq!(
        said(nixos, &[&PWVUCONTROL, &NM_CONNECTION_EDITOR]),
        (
            "Add this to environment.systemPackages in your NixOS configuration:".to_owned(),
            line("pkgs.pwvucontrol\npkgs.networkmanagerapplet")
        )
    );
    assert_eq!(
        said(nixos, &[&NERD_FONT]),
        (
            "Add this to fonts.packages in your NixOS configuration:".to_owned(),
            line("pkgs.nerd-fonts.symbols-only")
        )
    );
    assert_eq!(
        said(nixos, &[&CUPS, &GRIM]),
        (
            "Add this to your NixOS configuration:".to_owned(),
            line("services.printing.enable = true;\nenvironment.systemPackages = [ pkgs.grim ];")
        )
    );
}

#[test]
fn what_isnt_packaged_names_its_home() {
    // The rest still gets its command.
    assert_eq!(
        said(Installer::with(Manager::Apt), &[&SATTY, &GRIM]),
        (
            format!(
                "This distribution has no package of satty. Get it from {}. {WITH}",
                SATTY.home
            ),
            Some(command("sudo apt install grim"))
        )
    );
    assert_eq!(
        said(Installer::default(), &[&GRIM]),
        (
            format!(
                "Install grim with your package manager, or get it from {}.",
                GRIM.home
            ),
            None
        )
    );
}

#[test]
fn nothing_to_install_says_nothing() {
    for manager in Manager::ALL {
        let install = Installer::with(manager).install(&[]);
        assert_eq!(install.hint(), Text::data(""), "{manager:?}");
        assert_eq!(install.snippet(), None, "{manager:?}");
    }
}

#[test]
fn every_entry_has_an_answer_everywhere() {
    let mut names = BTreeSet::new();
    let mut programs = BTreeSet::new();
    for package in ALL {
        let name = package.name;
        assert!(names.insert(name), "{name} is there twice");
        assert!(package.home.starts_with("http"), "{name}");
        for program in package.programs {
            assert!(programs.insert(program), "{program} is there twice");
            assert_eq!(of_program(program), Some(package));
        }
        for manager in Manager::ALL {
            let installer = Installer::with(manager);
            let install = installer.install(&[package]);
            // Something to copy, or else where to get it.
            assert_eq!(
                install.snippet().is_some(),
                install.elsewhere().is_empty(),
                "{name} on {manager:?}"
            );
            for package in installer.names(package) {
                assert!(
                    !package.contains(char::is_whitespace) || manager == Manager::Nix,
                    "{package:?} on {manager:?}"
                );
            }
        }
        // Portage finds a name in several categories, so it is always given in full.
        for package in Installer::with(Manager::Emerge).names(package) {
            assert_eq!(package.matches('/').count(), 1, "{package}");
        }
    }
    assert_eq!(of_program("unknown-tool"), None);
}
