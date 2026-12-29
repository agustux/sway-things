// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! When and with what the model says `changed`: what changed is gathered until the main loop is
//! idle and said once, so a burst of changes costs one re-read. A row reads again only when one
//! of the settings it shows changed ([`Model::connect_changed_reading`]); everyone else on each
//! `changed`.
//!
//! A page that isn't shown does nothing: what subscribes while the window builds a page
//! ([`Model::building`]), or inside a callback of a page, belongs to that page, and its callbacks
//! skip `changed` while another page is shown. The page is noted as stale then, and when it is
//! shown again ([`Model::showing`]), its callbacks run once, as for a change of anything. With
//! every page built, one change of a setting ran some 130 callbacks, most of them for pages out
//! of sight.

use std::collections::BTreeSet;
use std::panic::Location;

use sway_things_core::registry::Page;

use gtk::glib;
use gtk::glib::closure_local;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::{Model, measure};

/// What changed since the model last said so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Changed {
    /// The stored values of these settings, and nothing else a row reads.
    Keys(BTreeSet<&'static str>),
    /// Anything: the user's config, the devices, the change that waits, a look at kanshi.
    All,
}

impl Changed {
    /// Nothing a row reads: who waited for the queue to be done looks again.
    pub(super) fn nothing() -> Self {
        Self::Keys(BTreeSet::new())
    }

    /// Adds `other` to what changed.
    fn add(&mut self, other: Self) {
        match (&mut *self, other) {
            (Self::All, _) => {}
            (_, Self::All) => *self = Self::All,
            (Self::Keys(keys), Self::Keys(more)) => keys.extend(more),
        }
    }

    /// Whether a view that reads the stored values of `reads` needs building again.
    fn touches(&self, reads: &BTreeSet<&'static str>) -> bool {
        match self {
            Self::All => true,
            Self::Keys(keys) => !keys.is_disjoint(reads),
        }
    }
}

impl Model {
    /// Tells everyone who reads the model to read again, once the main loop is idle: the state,
    /// the include status or what the model knows of the session changed.
    pub fn emit_changed(&self) {
        self.changed(Changed::All);
    }

    /// Notes `change` and says `changed` once the main loop is idle, together with what else
    /// changed until then. Before the next frame is drawn: what is shown follows at once.
    pub(super) fn changed(&self, change: Changed) {
        let imp = self.imp();
        let mut gathered = imp.gathered.borrow_mut();
        if let Some(gathered) = gathered.as_mut() {
            gathered.add(change);
            return;
        }
        *gathered = Some(change);
        glib::idle_add_local_full(
            glib::Priority::HIGH_IDLE,
            glib::clone!(
                #[weak(rename_to = model)]
                self,
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || {
                    model.say_changed();
                    glib::ControlFlow::Break
                }
            ),
        );
    }

    /// Says `changed` with what was gathered.
    fn say_changed(&self) {
        let imp = self.imp();
        let Some(change) = imp.gathered.take() else {
            return;
        };
        imp.saying.replace(Some(change));
        measure::emission(|| self.emit_by_name::<()>("changed", &[]));
        imp.saying.replace(None);
    }

    /// Runs `build`, which builds `page`: what subscribes meanwhile belongs to the page.
    pub fn building<T>(&self, page: Page, build: impl FnOnce() -> T) -> T {
        let before = self.imp().building.replace(Some(page));
        let result = build();
        self.imp().building.set(before);
        result
    }

    /// Notes that `page` is the one shown now, and brings it up to date if it missed a `changed`
    /// while another one was.
    pub fn showing(&self, page: Page) {
        let imp = self.imp();
        imp.showing.set(Some(page));
        self.look_for_helpers();
        let was_stale = {
            let mut stale = imp.stale.borrow_mut();
            let before = stale.len();
            stale.retain(|other| *other != page);
            stale.len() != before
        };
        if !was_stale {
            return;
        }
        imp.replaying.set(Some(page));
        measure::emission(|| self.emit_by_name::<()>("changed", &[]));
        imp.replaying.set(None);
    }

    /// Whether a callback of `owner` runs now; a page's callback skips while another page is
    /// shown, and the page is noted as stale.
    fn runs_for(&self, owner: Option<Page>) -> bool {
        let imp = self.imp();
        match (imp.replaying.get(), owner) {
            (Some(replayed), owner) => owner == Some(replayed),
            (None, None) => true,
            (None, Some(owner)) if imp.showing.get() == Some(owner) => true,
            (None, Some(owner)) => {
                let mut stale = imp.stale.borrow_mut();
                if !stale.contains(&owner) {
                    stale.push(owner);
                }
                false
            }
        }
    }

    /// Runs `callback`, a callback of `owner`, with what it subscribes belonging to `owner` too.
    fn call_as(&self, owner: Option<Page>, callback: impl FnOnce()) {
        let before = self.imp().building.replace(owner);
        callback();
        self.imp().building.set(before);
    }

    /// Calls `callback` each time the model says `changed`.
    #[track_caller]
    pub fn connect_changed<F: Fn(&Self) + 'static>(&self, callback: F) -> glib::SignalHandlerId {
        let subscribed = Location::caller();
        let owner = self.imp().building.get();
        self.connect_closure(
            "changed",
            false,
            closure_local!(move |model: &Self| {
                if model.runs_for(owner) {
                    model.call_as(owner, || {
                        measure::called(subscribed, || callback(model));
                    });
                }
            }),
        )
    }

    /// Calls `callback` when the model says `changed` and that may change a view that reads the
    /// stored values of the settings `reads` ([`SettingView::reads`](sway_things_core::view::SettingView::reads)):
    /// one of them changed, or something besides the stored values.
    #[track_caller]
    pub fn connect_changed_reading<F: Fn(&Self) + 'static>(
        &self,
        reads: BTreeSet<&'static str>,
        callback: F,
    ) -> glib::SignalHandlerId {
        let subscribed = Location::caller();
        let owner = self.imp().building.get();
        self.connect_closure(
            "changed",
            false,
            closure_local!(move |model: &Self| {
                let touched = model.imp().replaying.get().is_some()
                    || model
                        .imp()
                        .saying
                        .borrow()
                        .as_ref()
                        .is_none_or(|change| change.touches(&reads));
                if touched && model.runs_for(owner) {
                    model.call_as(owner, || {
                        measure::called(subscribed, || callback(model));
                    });
                }
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::Changed;

    #[test]
    fn what_changed_adds_up_and_all_takes_everything() {
        let mut change = Changed::Keys(BTreeSet::from(["a"]));
        change.add(Changed::Keys(BTreeSet::from(["b"])));
        assert_eq!(change, Changed::Keys(BTreeSet::from(["a", "b"])));
        assert!(change.touches(&BTreeSet::from(["b", "c"])));
        assert!(!change.touches(&BTreeSet::from(["c"])));
        assert!(!Changed::nothing().touches(&BTreeSet::from(["a"])));
        change.add(Changed::All);
        assert_eq!(change, Changed::All);
        change.add(Changed::nothing());
        assert!(change.touches(&BTreeSet::from(["c"])));
    }
}
