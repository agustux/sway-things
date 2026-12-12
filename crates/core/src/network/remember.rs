// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Remembered VPN sign-ins: the answers the user chose to remember, field by field, kept by
//! NetworkManager in the connection's VPN secrets (flags 0), as the Wi-Fi passwords are. The
//! next sign-in shows them filled in.
//!
//! A plugin's secrets are kept under their own keys with their `<key>-flags` set to 0, so the
//! plugin has them and asks only for what is missing. The answers of our OpenConnect sign-in are
//! kept under `form:sway-things:<prompt>`, which NetworkManager-openconnect accepts without a
//! word as it does GNOME's `form:<form>:<field>`, and the sign-in fills them in when openconnect
//! asks the same prompt. Forgetting drops them and marks the plugin's secrets as asked for
//! every time (flags 2).

use std::collections::HashMap;

/// The beginning of the key of a remembered OpenConnect answer.
pub(super) const FORM_PREFIX: &str = "form:sway-things:";
/// The flags of a secret NetworkManager keeps.
const KEPT: &str = "0";
/// The flags of a secret asked for every time.
const NOT_SAVED: &str = "2";

/// What becomes of a VPN's sign-in once the VPN is up
/// ([`NetworkManager::remember_sign_in`](super::NetworkManager::remember_sign_in)): the
/// answers to remember and the remembered ones to forget, by key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keep {
    /// The answers to remember, by key.
    pub remember: Vec<(String, String)>,
    /// The keys of the remembered answers to forget.
    pub forget: Vec<String>,
}

impl Keep {
    /// Whether nothing changes.
    pub fn is_empty(&self) -> bool {
        self.remember.is_empty() && self.forget.is_empty()
    }
}

/// Which fields of a sign-in may be remembered, asked in order: those that aren't secret (a user
/// name, a group) and the first secret one (the password). A later secret one, such as a
/// one-time code, changes each time.
#[derive(Debug, Default)]
pub(super) struct MayKeep {
    /// The label of the first secret field.
    password: Option<String>,
}

impl MayKeep {
    /// Whether the answer of `field`, the next one asked, may be remembered.
    pub(super) fn allows(&mut self, field: &super::VpnField) -> bool {
        if !field.secret {
            return true;
        }
        if let Some(first) = &self.password {
            return *first == field.label;
        }
        self.password = Some(field.label.clone());
        true
    }
}

/// The key of the remembered answer to the OpenConnect prompt `label`.
pub(super) fn form_key(label: &str) -> String {
    format!("{FORM_PREFIX}{label}")
}

/// What to keep of `answers`, each a key, its answer and whether the user chose to remember it.
/// A key answered again (its answer was refused) counts with its last answer. A chosen answer
/// is remembered unless it is empty; one not chosen is forgotten if it is among `remembered`.
pub(super) fn choose(
    answers: impl IntoIterator<Item = (String, String, bool)>,
    remembered: &[String],
) -> Keep {
    let mut last: Vec<(String, String, bool)> = Vec::new();
    for (key, value, chosen) in answers {
        last.retain(|(known, _, _)| *known != key);
        last.push((key, value, chosen));
    }
    let mut keep = Keep::default();
    for (key, value, chosen) in last {
        if chosen && !value.is_empty() {
            keep.remember.push((key, value));
        } else if !chosen && remembered.contains(&key) {
            keep.forget.push(key);
        }
    }
    keep
}

/// The remembered OpenConnect answers in a connection's `secrets`, by prompt.
pub(super) fn known_answers(secrets: &[(String, String)]) -> Vec<(String, String)> {
    secrets
        .iter()
        .filter_map(|(key, value)| {
            let label = key.strip_prefix(FORM_PREFIX)?;
            Some((label.to_owned(), value.clone()))
        })
        .collect()
}

/// The keys of the secrets NetworkManager keeps for a VPN with this `data`: remembered
/// OpenConnect answers and plugin secrets, not those of a sign-in that change each time.
pub(super) fn kept_keys(data: &HashMap<String, String>) -> Vec<String> {
    let mut keys: Vec<String> = data
        .iter()
        .filter(|(_, flags)| *flags == KEPT)
        .filter_map(|(key, _)| key.strip_suffix("-flags"))
        .filter(|secret| {
            secret.starts_with(FORM_PREFIX) || !super::openconnect::SECRETS.contains(secret)
        })
        .map(ToOwned::to_owned)
        .collect();
    keys.sort();
    keys
}

/// Whether the VPN with this `data` keeps a sign-in ([`kept_keys`]).
pub(super) fn is_remembered(data: &HashMap<String, String>) -> bool {
    !kept_keys(data).is_empty()
}

/// Applies `keep` to a VPN's `data` and `secrets`.
pub(super) fn apply(
    data: &mut HashMap<String, String>,
    secrets: &mut HashMap<String, String>,
    keep: &Keep,
) {
    for (key, value) in &keep.remember {
        data.insert(format!("{key}-flags"), KEPT.to_owned());
        secrets.insert(key.clone(), value.clone());
    }
    for key in &keep.forget {
        secrets.remove(key);
        if key.starts_with(FORM_PREFIX) {
            data.remove(&format!("{key}-flags"));
        } else {
            data.insert(format!("{key}-flags"), NOT_SAVED.to_owned());
        }
    }
}

/// Forgets the whole remembered sign-in in a VPN's `data` and `secrets`.
pub(super) fn forget(data: &mut HashMap<String, String>, secrets: &mut HashMap<String, String>) {
    let keep = Keep {
        remember: Vec::new(),
        forget: kept_keys(data),
    };
    apply(data, secrets, &keep);
    secrets.retain(|key, _| !key.starts_with(FORM_PREFIX));
}

#[cfg(test)]
mod tests;
