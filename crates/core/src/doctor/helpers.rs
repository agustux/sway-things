// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The check of the helper programs: a setting that is on, switched on earlier or on the command
//! line, while the program it needs isn't installed.

use super::{Checkup, Code, Finding, Severity};
use crate::generate::Validate;
use crate::helpers::{self, Helper, Look};
use crate::i18n::Text;
use crate::msg;
use crate::registry::wallpaper::{COLOR, IMAGE};
use crate::wallpaper;

impl<V: Validate> Checkup<'_, V> {
    /// The settings that do nothing because their program is missing ([`helpers::missing_for`]),
    /// and a stored wallpaper without swaybg, unless the user's config names another program for
    /// it. The programs of Screenshots & Clipboard have a check of their own
    /// ([`Checkup::tools`]).
    pub(super) fn helpers(&self, look: &Look, findings: &mut Vec<Finding>) {
        for unmet in helpers::missing_for(self.state, look) {
            findings.push(finding(unmet.key, unmet.helper, look));
        }
        let wallpaper = [IMAGE, COLOR]
            .into_iter()
            .find(|key| self.state.get(key, None).is_some());
        if let Some(key) = wallpaper
            && let Some(swaybg) = helpers::of_program("swaybg")
            && !look.has(swaybg)
            && wallpaper::swaybg_command(self.status.config()).is_none()
        {
            findings.push(finding(key, swaybg, look));
        }
    }
}

/// The finding that the setting `key` needs `helper`, with what installs it.
fn finding(key: &'static str, helper: &Helper, look: &Look) -> Finding {
    Finding::new(
        Code::ToolMissing,
        Severity::Problem,
        Text::new(msg!("{key} needs {program}, but it isn't installed."))
            .arg("key", key)
            .arg("program", helper.name),
    )
    .with_install(&look.installer.install(&[helper.package]))
    .for_setting(key, None)
}
