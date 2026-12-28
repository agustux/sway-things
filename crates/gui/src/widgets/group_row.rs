// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The row of a group of settings that render one sway directive together, like the five colors
//! of `client.focused`: the library's [`Group`] with the group's title, the values of the members
//! (a sample per color), and the shared line of the sway config while `app.show_directives` is on.
//! It unfolds to the members' rows, which don't repeat the line.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use sway_things_core::command::Color;
use sway_things_core::registry::{Kind, SettingGroup, Unit, Value};
use sway_things_core::view::Locked;
use sway_things_ui::Group;

use super::SettingRow;
use super::list::list_row;
use super::setting_row::shows_directives;
use crate::i18n::{msg, tr, trf};
use crate::model::Model;

/// The style class of a member's row.
pub const MEMBER: &str = "st-member";

mod imp {
    use std::cell::OnceCell;

    use gtk::glib;
    use gtk::subclass::prelude::*;
    use sway_things_core::registry::SettingGroup;
    use sway_things_ui::Group;

    use crate::model::Model;

    #[derive(Debug, Default)]
    pub struct GroupRow {
        pub(super) group: OnceCell<SettingGroup>,
        pub(super) model: OnceCell<Model>,
        pub(super) members: OnceCell<Vec<super::SettingRow>>,
        pub(super) shown: OnceCell<Group>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GroupRow {
        const NAME: &'static str = "StGroupRow";
        type Type = super::GroupRow;
    }

    impl ObjectImpl for GroupRow {}
}

glib::wrapper! {
    /// The row of a group of settings.
    pub struct GroupRow(ObjectSubclass<imp::GroupRow>);
}

impl GroupRow {
    /// The row of `group`, with the rows of its `members`, folded. The members don't show the
    /// line of the sway config; the group shows it once.
    pub fn new(model: &Model, group: SettingGroup, members: Vec<SettingRow>) -> Self {
        let row: Self = glib::Object::new();
        let imp = row.imp();
        for member in &members {
            member.set_grouped(true);
        }
        let rows: Vec<gtk::Widget> = members.iter().map(|row| row.clone().upcast()).collect();
        crate::cell::init(&imp.shown, Group::new(tr(group.title()), &rows));
        crate::cell::init(&imp.group, group);
        crate::cell::init(&imp.model, model.clone());
        crate::cell::init(&imp.members, members);
        let reads = row
            .members()
            .iter()
            .filter_map(SettingRow::setting)
            .flat_map(super::setting_row::reads)
            .collect();
        model.connect_changed_reading(
            reads,
            glib::clone!(
                #[weak]
                row,
                move |_| row.refresh()
            ),
        );
        row.refresh();
        row
    }

    fn shown(&self) -> &Group {
        self.imp().shown.get_or_init(|| Group::new("", &[]))
    }

    /// The button of the row, which takes the focus.
    pub fn button(&self) -> &gtk::Button {
        self.shown().button()
    }

    /// The row to put into a section list, with the members below the button.
    pub fn item(&self) -> gtk::ListBoxRow {
        let item = list_row(self.shown());
        item.add_css_class("st-group-item");
        item
    }

    /// The group of the row.
    pub fn group(&self) -> Option<SettingGroup> {
        self.imp().group.get().copied()
    }

    /// The rows of the members.
    pub fn members(&self) -> &[SettingRow] {
        self.imp().members.get().map_or(&[], Vec::as_slice)
    }

    /// Whether the members are shown.
    pub fn is_expanded(&self) -> bool {
        self.shown().is_open()
    }

    /// Unfolds the members at once, for one of them that is shown next.
    pub fn expand_at_once(&self) {
        self.shown().open_at_once();
    }

    /// Unfolds the members or folds them away.
    pub fn set_expanded(&self, expanded: bool) {
        self.shown().set_open(expanded);
    }

    /// The line of the sway config, if the row shows it.
    pub fn line(&self) -> Option<String> {
        self.shown().directive()
    }

    /// The colors of the samples, in the order of the members.
    pub fn swatches(&self) -> Vec<Color> {
        self.shown().colors()
    }

    /// Shows the members' values and the line, for the device the members are for.
    pub fn refresh(&self) {
        let Some(model) = self.imp().model.get() else {
            return;
        };
        let views: Vec<_> = self
            .members()
            .iter()
            .filter_map(|member| {
                let setting = member.setting()?;
                let view = model.view(setting, member.device().as_deref())?;
                Some((setting, view))
            })
            .collect();
        let line = views.first().and_then(|(_, view)| view.line.as_deref());
        self.shown()
            .set_directive(line.filter(|_| shows_directives(model)));

        let values: Vec<MemberValue> = views
            .iter()
            .map(|(setting, view)| MemberValue {
                title: tr(setting.title()),
                short: setting.short().map(tr),
                text: super::values::value_text(setting, &view.value),
                unit: setting.unit(),
                matters: !matches!(view.locked, Some(Locked::Needs(_))),
            })
            .collect();
        let named: Vec<String> = values.iter().map(MemberValue::named).collect();
        self.button()
            .update_property(&[gtk::accessible::Property::Description(&named.join(", "))]);
        if views
            .iter()
            .all(|(setting, _)| matches!(setting.kind(), Kind::Color { .. }))
        {
            let colors: Vec<(Color, String)> = views
                .iter()
                .filter_map(|(_, view)| match &view.value {
                    Value::Color(color) => Some((*color, color.to_string())),
                    _ => None,
                })
                .collect();
            self.shown().set_colors(&colors);
        } else {
            self.shown().set_values(&summary(&values));
        }
    }
}

/// What the row of a group says of a member.
struct MemberValue {
    title: &'static str,
    /// Its name beside the title of the group, where it always needs one.
    short: Option<&'static str>,
    /// Its value in words.
    text: String,
    unit: Option<Unit>,
    /// Whether it changes anything, as the others are set.
    matters: bool,
}

impl MemberValue {
    /// "Width: 2 px".
    fn named(&self) -> String {
        // TRANSLATORS: A setting and its value, such as "Width: 2 px".
        trf(
            msg!("{setting}: {value}"),
            &[
                ("setting", &self.short.unwrap_or(self.title)),
                ("value", &self.text),
            ],
        )
    }
}

/// The values of a group in a line: "Default · 24 px". Several in the same unit have their names,
/// "Above: 0 px · Below: 4 px", since nothing else tells them apart, and so has one with a short name. One that changes nothing now is
/// left out, unless that is true of all.
fn summary(values: &[MemberValue]) -> String {
    let matter = values.iter().any(|value| value.matters);
    let shown: Vec<&MemberValue> = values
        .iter()
        .filter(|value| value.matters || !matter)
        .collect();
    let texts: Vec<String> = shown
        .iter()
        .map(|value| {
            let alike = shown.iter().filter(|other| other.unit == value.unit);
            if value.short.is_some() || (value.unit.is_some() && alike.count() > 1) {
                value.named()
            } else {
                value.text.clone()
            }
        })
        .collect();
    texts.join(" · ")
}

#[cfg(test)]
mod tests {
    use sway_things_core::registry::{Registry, Unit, Value};

    use super::{MemberValue, summary};
    use crate::widgets::values::value_text;

    #[test]
    fn a_summary_says_which_value_is_which() {
        let value = |title, text: &str, unit, matters| MemberValue {
            title,
            short: None,
            text: text.to_owned(),
            unit,
            matters,
        };
        let px = Some(Unit::Pixels);
        let margins = |matters| {
            [
                value("Top", "0 px", px, matters),
                value("Bottom", "4 px", px, matters),
            ]
        };
        assert_eq!(summary(&margins(true)), "Top: 0 px · Bottom: 4 px");
        // Without a bar none of them counts, but the row still says what is set.
        assert_eq!(summary(&margins(false)), "Top: 0 px · Bottom: 4 px");
        let theme = [
            value("Theme", "Default", None, true),
            value("Size", "24 px", px, true),
        ];
        assert_eq!(summary(&theme), "Default · 24 px");
        // A choice and a switch say nothing without a name.
        let mut edges = [
            value("Hide borders at the display edge", "Never", None, true),
            value("Hide the title bar of a lone tab", "Off", None, true),
        ];
        edges[0].short = Some("Hide borders");
        edges[1].short = Some("Hide lone tabs");
        assert_eq!(summary(&edges), "Hide borders: Never · Hide lone tabs: Off");
        // The size counts only for “Custom”.
        let size = |matters| {
            [
                value("Smallest size", "Sway decides", None, true),
                value("Width", "75 px", px, matters),
                value("Height", "50 px", px, matters),
            ]
        };
        assert_eq!(summary(&size(false)), "Sway decides");
        assert_eq!(
            summary(&size(true)),
            "Sway decides · Width: 75 px · Height: 50 px"
        );
    }

    #[test]
    fn a_number_shows_its_unit_after_a_space() {
        let setting = |key| Registry::builtin().get(key).unwrap();
        assert_eq!(
            value_text(setting("cursor.hide_after"), &Value::Decimal(3.0)),
            "3 s"
        );
        assert_eq!(
            value_text(setting("cursor.size"), &Value::Integer(48)),
            "48 px"
        );
        assert_eq!(value_text(setting("cursor.hide"), &Value::Bool(true)), "On");
        assert_eq!(
            value_text(setting("cursor.theme"), &Value::Text("default".to_owned())),
            "Default"
        );
    }
}
