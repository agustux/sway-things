// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The checks of Screenshots & Clipboard: a part that is on while a program it runs is missing,
//! and a clipboard history the user's config starts besides ours.

use super::{Checkup, Code, Finding, Severity, place};
use crate::capture::tools::{self, Program};
use crate::generate::Validate;
use crate::i18n::Text;
use crate::msg;
use crate::packages::Installer;

impl<V: Validate> Checkup<'_, V> {
    /// The parts of Screenshots & Clipboard that are on while a program they run is missing
    /// ([`tools::missing_for`]): their keys do nothing but say so. The hint says
    /// how `installer` installs them.
    pub(super) fn tools(
        missing: Vec<(&'static str, Vec<Program>)>,
        installer: Installer,
        findings: &mut Vec<Finding>,
    ) {
        for (key, programs) in missing {
            let names: Vec<&str> = programs.iter().map(|program| program.name).collect();
            let finding = Finding::new(
                Code::ToolMissing,
                Severity::Problem,
                Text::new(msg!("{key} is on, but {programs} isn't installed."))
                    .arg("key", key)
                    .arg("programs", names.join(", ")),
            )
            .with_install(&installer.install(&tools::packages(&programs)))
            .for_setting(key, None);
            findings.push(finding);
        }
    }

    /// The clipboard history is on while a line of the user's config starts one of its own:
    /// Sway Things then starts none, and the page's settings don't apply to it.
    pub(super) fn history_twice(&self, findings: &mut Vec<Finding>) {
        let key = crate::capture::HISTORY;
        if !crate::capture::is_on(self.state, key) {
            return;
        }
        let Some(line) = crate::capture::clipboard::own_history(&self.status.config().directives)
        else {
            return;
        };
        findings.push(
            Finding::new(
                Code::HistoryTwice,
                Severity::Warning,
                Text::new(msg!(
                    "{key} is on, but your config starts a clipboard history of its own at \
                     {place}, so Sway Things starts none."
                ))
                .arg("key", key)
                .arg("place", place(&line.file, line.line)),
            )
            .with_hint(msg!(
                "Remove that line to have Sway Things keep the history, or turn the history off."
            ))
            .at(&line.file, line.line)
            .for_setting(key, None),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::Checkup;
    use crate::capture::tools;
    use crate::generate::SwayValidator;
    use crate::i18n::Text;
    use crate::packages::{Installer, Manager};

    /// The hint, and the text to copy after it.
    fn hint(installer: Installer, programs: Vec<tools::Program>) -> String {
        let mut findings = Vec::new();
        Checkup::<SwayValidator>::tools(
            vec![("capture.screenshot", programs)],
            installer,
            &mut findings,
        );
        let hint = findings[0].hint.as_ref().map(Text::english);
        let texts = findings[0].snippets.iter().map(|it| it.text().to_owned());
        hint.into_iter().chain(texts).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_missing_tool_names_the_command_that_installs_it() {
        assert_eq!(
            hint(
                Installer::with(Manager::Apt),
                vec![tools::GRIM, tools::WL_COPY, tools::WL_PASTE]
            ),
            "Install it with this command: sudo apt install grim wl-clipboard"
        );
        assert_eq!(
            hint(Installer::with(Manager::Apt), vec![tools::SATTY]),
            "This distribution has no package of satty. Get it from https://github.com/gabm/Satty."
        );
        assert_eq!(
            hint(Installer::default(), vec![tools::GRIM]),
            "Install grim with your package manager, or get it from \
             https://gitlab.freedesktop.org/emersion/grim."
        );
    }
}
