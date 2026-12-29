// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The search for a keyboard layout, best match first.

use super::{Item, XkbRules};

/// A layout with a variant that a search found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found<'a> {
    /// The name of the layout.
    pub layout: &'a str,
    /// The name of its variant, empty for the layout as it is.
    pub variant: &'a str,
}

/// How well something matches, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    /// The query is its code or its whole name.
    Same,
    /// Every word of the query is a word in it.
    Word,
    /// Every word starts one in it.
    Start,
    /// A word is only found inside one of its words.
    Inside,
}

/// The texts of a layout or a variant that are searched, as words.
#[derive(Debug, Default)]
struct Texts {
    /// The code and the names: a query that is one of them is what was looked for.
    names: Vec<Vec<String>>,
    /// The short name, the languages and the countries.
    others: Vec<Vec<String>>,
}

impl Texts {
    fn of(item: &Item) -> Self {
        let codes = item.short_description.iter();
        let codes = codes.chain(&item.languages).chain(&item.countries);
        Self {
            names: vec![words(&item.name), words(item.label()), words(item.shown())],
            others: codes.map(|code| words(code)).collect(),
        }
    }

    /// How well `word` matches a word in one of the texts.
    fn best(&self, word: &str) -> Option<Rank> {
        let texts = self.names.iter().chain(&self.others).flatten();
        texts
            .filter_map(|text| match text.find(word)? {
                0 if text.len() == word.len() => Some(Rank::Word),
                0 => Some(Rank::Start),
                _ => Some(Rank::Inside),
            })
            .min()
    }
}

/// The words of `text` in lowercase, without what is between them: `English (US)` is `english` and
/// `us`.
fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

impl XkbRules {
    /// The layouts and their variants that match `query`, the best first: every word of it is in
    /// their names, their codes, their languages or their countries. A variant is found by its
    /// layout too.
    ///
    /// First comes what is called like the query, then what has its words, what has words that
    /// start like them and the rest. Among those a layout comes before a variant, an exotic one
    /// last, and else they keep the order of the registry. A query without words finds nothing.
    pub fn find(&self, query: &str) -> Vec<Found<'_>> {
        let query = words(query);
        if query.is_empty() {
            return Vec::new();
        }
        let rank = |own: &Texts, of_layout: Option<&Texts>| {
            if own.names.contains(&query) {
                return Some(Rank::Same);
            }
            query.iter().try_fold(Rank::Word, |worst, word| {
                let of_layout = of_layout.and_then(|texts| texts.best(word));
                let best = [own.best(word), of_layout].into_iter().flatten().min()?;
                Some(worst.max(best))
            })
        };
        let mut found = Vec::new();
        for layout in &self.layouts {
            let name = layout.item.name.as_str();
            let texts = Texts::of(&layout.item);
            if let Some(rank) = rank(&texts, None) {
                let key = (rank, false, layout.item.extra);
                found.push((
                    key,
                    Found {
                        layout: name,
                        variant: "",
                    },
                ));
            }
            for variant in &layout.variants {
                if let Some(rank) = rank(&Texts::of(variant), Some(&texts)) {
                    let key = (rank, true, variant.extra);
                    found.push((
                        key,
                        Found {
                            layout: name,
                            variant: &variant.name,
                        },
                    ));
                }
            }
        }
        found.sort_by_key(|(key, _)| *key);
        found.into_iter().map(|(_, found)| found).collect()
    }
}
