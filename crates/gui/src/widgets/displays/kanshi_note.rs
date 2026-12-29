// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The note about kanshi above the canvas: what kanshi does with the arrangement, the line its
//! config needs, and the warnings when the user's profiles come first.
use gtk::prelude::*;
use sway_things_core::outputs::kanshi;
use sway_things_core::packages::{self, Installer};
use sway_things_core::shell::Snippet;
use sway_things_core::sway_outputs::{Output, Outputs};

use crate::i18n::{msg, tr, trf};
use crate::model::Model;
use crate::widgets::CopyBlock;
use crate::widgets::message;
use sway_things_ui::Message;

/// What the note gives to copy, which puts the line of Sway Things at the top of the kanshi
/// config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Way {
    /// The command that does it, to run in a terminal.
    Command(String),
    /// The line, where no command is safe.
    Line(String),
}

/// The note about kanshi above the canvas, a [framed message](crate::widgets::message::framed).
#[derive(Debug, Clone)]
pub(super) struct Note {
    /// The note, hidden without a text.
    pub(super) root: Message,
    text: gtk::Label,
    command: CopyBlock,
    line: CopyBlock,
}

impl Note {
    /// A hidden note: an icon, and what is said with the command or the line under it, to copy.
    pub(super) fn new() -> Self {
        let text = gtk::Label::new(None);
        crate::widgets::text::wrap(&text);
        text.set_selectable(true);
        let command = CopyBlock::command("");
        let line = CopyBlock::line("");
        let said = gtk::Box::new(gtk::Orientation::Vertical, 8);
        said.append(&text);
        said.append(command.widget());
        said.append(line.widget());
        let root = message::framed(message::Kind::Info, &said, &[]);
        let note = Self {
            root,
            text,
            command,
            line,
        };
        note.show(None, None, false);
        note
    }

    /// Shows `text` and the `way` under it, as a warning if it `warns`; hidden without a text.
    pub(super) fn show(&self, text: Option<&str>, way: Option<&Way>, warns: bool) {
        self.root.set_kind(if warns {
            message::Kind::Warning
        } else {
            message::Kind::Info
        });
        let (command, line) = match way {
            Some(Way::Command(command)) => (Some(command), None),
            Some(Way::Line(line)) => (None, Some(line)),
            None => (None, None),
        };
        for (block, content) in [(&self.command, command), (&self.line, line)] {
            block.set_text(content.map_or("", String::as_str));
            block.widget().set_visible(content.is_some());
        }
        self.text.set_text(text.unwrap_or_default());
        self.root.set_visible(text.is_some());
    }

    /// What it says, if it is shown.
    pub(super) fn said(&self) -> Option<String> {
        self.root.is_visible().then(|| self.text.text().to_string())
    }
}

/// What the note says (`said`, with whether something is to do about it) with how to do it: the
/// command that puts the line at the top of the kanshi config, which the user runs, or the line
/// where no command is safe. Sway Things never edits that file.
pub(super) fn with_the_way(
    said: Option<(String, bool)>,
    look: &crate::model::KanshiLook,
) -> (Option<String>, Option<Way>) {
    let (text, how, way) = match (said, &look.include_command) {
        (Some((text, true)), Some(command)) => (
            text,
            msg!(
                "Run this in a terminal. It puts the line at the top and keeps a copy of your \
                 config next to it."
            ),
            Way::Command(command.clone()),
        ),
        (Some((text, true)), None) => (
            text,
            msg!(
                "Put this line at the top of your kanshi config, above your profiles, and \
                 take a line further down that includes it away:"
            ),
            Way::Line(look.include_line.clone()),
        ),
        (said, _) => return (said.map(|(text, _)| text), None),
    };
    // What is said ends without a period where it is one sentence.
    let stop = if text.ends_with('.') { "" } else { "." };
    (Some(format!("{text}{stop} {}", tr(how))), Some(way))
}

/// The identifier of the display `criteria` names among `outputs`, or `criteria` itself.
fn identified(outputs: &Outputs, criteria: &str) -> String {
    outputs.find(criteria).map_or_else(
        || criteria.to_owned(),
        |output| output.identifier().to_owned(),
    )
}

/// The note while sway sets up the displays: what kanshi would add, if anything, and whether
/// it is a warning.
fn without_kanshi(look: &crate::model::KanshiLook) -> Option<(String, bool)> {
    if look.installed && look.include_missing {
        Some((
            tr(msg!(
                "So that each combination of displays is remembered, your kanshi config needs \
                 the line of Sway Things at its top, above your own profiles."
            ))
            .to_owned(),
            true,
        ))
    } else if !look.installed {
        Some((
            tr(msg!(
                "With kanshi installed, each combination of displays is remembered and comes back \
                 automatically"
            ))
            .to_owned(),
            false,
        ))
    } else {
        None
    }
}

/// What installs kanshi here, where a package has it.
fn install() -> Option<Way> {
    let install = Installer::detect().install(&[&packages::KANSHI]);
    Some(match install.snippet()? {
        Snippet::Command(command) => Way::Command(command.clone()),
        Snippet::Line(line) => Way::Line(line.clone()),
    })
}

/// The note for displays that the user's own kanshi profile `name` (quoted) sets up.
fn set_up_by_theirs(model: &Model, name: &str) -> String {
    if model.displays().adopts_profiles() {
        trf(
            msg!(
                "These displays are set up by your kanshi profile {name}, and Sway Things places \
                 the workspaces on them. Change something here to arrange them here instead."
            ),
            &[("name", &name)],
        )
    } else {
        trf(
            msg!(
                "These displays are set up by your kanshi profile {name}. Change something here \
                 to arrange them here instead."
            ),
            &[("name", &name)],
        )
    }
}

/// What the note about kanshi says for the displays `outputs` connected now, what it gives to
/// copy, and whether it is a warning. From what the model saw when it last looked:
/// nothing is read from the machine here.
pub(super) fn kanshi_says(model: &Model, outputs: &Outputs) -> (Option<String>, Option<Way>, bool) {
    // What the model saw when it last looked: nothing is read from the machine here.
    let look = model.displays().kanshi();
    let displays = model.displays().setup();
    // A profile of the user's that kanshi applies instead of ours, for these displays.
    let connected: Vec<&str> = outputs
        .iter()
        .filter(|output| output.is_connected())
        .map(Output::identifier)
        .collect();
    let overriding = kanshi::overriding(&look.before_ours, &connected, |criteria| {
        identified(outputs, criteria)
    });
    // Without a combination set up here, the first of the user's profiles after the line that
    // matches sets the displays up.
    let theirs: Option<String> = (model.displays().arranged_here() == Some(false))
        .then(|| {
            kanshi::overriding(&look.after_ours, &connected, |criteria| {
                identified(outputs, criteria)
            })
            .into_iter()
            .next()
        })
        .flatten();
    // The line belongs at the very top: any profile above it wins where it matches.
    let above: Vec<&str> = look
        .before_ours
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    let warns = displays.is_kanshi() && !above.is_empty();
    // Each name in quotes of its own.
    let quoted = |names: &[&str]| {
        names
            .iter()
            .map(|name| format!("\u{201c}{name}\u{201d}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    // Someone else's file in the place of ours: nothing set here reaches kanshi.
    if let Some(file) = &look.foreign {
        let text = trf(
            msg!(
                "Nothing set here is remembered, because {file} wasn\u{2019}t made by Sway Things \
                 and kanshi never sees the arrangement. Move that file away, then change something \
                 here."
            ),
            &[("file", file)],
        );
        return (Some(text), None, true);
    }
    let said = match displays {
        sway_things_core::sway_outputs::Displays::Kanshi { .. }
            if warns && overriding.is_empty() =>
        {
            Some((
                trf(
                    msg!(
                        "The line of Sway Things isn\u{2019}t at the top of your kanshi config. \
                         {name} comes before it and wins over the arrangement made here whenever \
                         its displays are connected."
                    ),
                    &[("name", &quoted(&above))],
                ),
                true,
            ))
        }
        sway_things_core::sway_outputs::Displays::Kanshi { .. } if warns => {
            let names: Vec<&str> = overriding.iter().map(String::as_str).collect();
            Some((
                trf(
                    msg!(
                        "Changes here don\u{2019}t last, because your kanshi profile {name} comes \
                         before the line of Sway Things and sets up these displays"
                    ),
                    &[("name", &quoted(&names))],
                ),
                true,
            ))
        }
        // Nothing set up here for these displays: the user's own profile does it.
        sway_things_core::sway_outputs::Displays::Kanshi { .. } if theirs.is_some() => Some((
            set_up_by_theirs(model, &quoted(&[theirs.as_deref().unwrap_or_default()])),
            false,
        )),
        sway_things_core::sway_outputs::Displays::Kanshi { start } => {
            let text = if start && !look.runs {
                msg!(
                    "Each combination of displays is remembered. kanshi brings this arrangement \
                     back whenever these displays are connected together. It starts with your next \
                     login."
                )
            } else {
                msg!(
                    "Each combination of displays is remembered. kanshi brings this arrangement \
                     back whenever these displays are connected together."
                )
            };
            Some((tr(text).to_owned(), false))
        }
        sway_things_core::sway_outputs::Displays::Sway => without_kanshi(&look),
    };
    let (text, way) = with_the_way(said, &look);
    let way = way.or_else(|| {
        (displays == sway_things_core::sway_outputs::Displays::Sway && !look.installed)
            .then(install)
            .flatten()
    });
    (text, way, warns)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::KanshiLook;

    #[test]
    fn the_note_gives_the_command_or_else_the_line() {
        let mut look = KanshiLook {
            include_line: "include x".to_owned(),
            include_command: Some("sed x".to_owned()),
            ..KanshiLook::default()
        };
        let todo = || Some(("It is late".to_owned(), true));
        let (text, way) = with_the_way(todo(), &look);
        assert!(text.unwrap().starts_with("It is late. Run this"));
        assert_eq!(way, Some(Way::Command("sed x".to_owned())));
        look.include_command = None;
        let (text, way) = with_the_way(todo(), &look);
        assert!(text.unwrap().starts_with("It is late. Put this line"));
        assert_eq!(way, Some(Way::Line("include x".to_owned())));
        // Nothing to do about it: nothing to copy.
        let said = Some(("Fine".to_owned(), false));
        assert_eq!(with_the_way(said, &look), (Some("Fine".to_owned()), None));
    }
}
