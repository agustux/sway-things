// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which fonts to install for characters no installed font has.

use super::{NOTO_CJK_FONTS, NOTO_FONTS, Package};

/// The fonts that have the characters of `text`, none for one without characters a font can have:
/// those for private use mean something else in every font.
pub fn fonts_with(text: &str) -> Vec<&'static Package> {
    let shown = |letter: &char| !is_private(*letter) && !letter.is_control();
    let (cjk, others): (Vec<char>, Vec<char>) = text
        .chars()
        .filter(shown)
        .partition(|&letter| is_cjk(letter));
    let packages = [
        (!others.is_empty(), &NOTO_FONTS),
        (!cjk.is_empty(), &NOTO_CJK_FONTS),
    ];
    let packages = packages.into_iter().filter(|(needed, _)| *needed);
    packages.map(|(_, package)| package).collect()
}

/// Whether Unicode leaves it to each font what `letter` is, such as the logo of a company.
fn is_private(letter: char) -> bool {
    matches!(letter, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{10ffff}')
}

/// Whether `letter` is Chinese, Japanese or Korean.
fn is_cjk(letter: char) -> bool {
    matches!(
        letter,
        '\u{1100}'..='\u{11ff}'
            | '\u{2e80}'..='\u{2fdf}'
            | '\u{3000}'..='\u{9fff}'
            | '\u{a960}'..='\u{a97f}'
            | '\u{ac00}'..='\u{d7ff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{ff00}'..='\u{ffef}'
            | '\u{20000}'..='\u{3ffff}'
    )
}

#[cfg(test)]
mod tests {
    use super::{NOTO_CJK_FONTS, NOTO_FONTS, fonts_with};

    #[test]
    fn the_fonts_fit_the_script() {
        assert_eq!(fonts_with("\u{f40}"), [&NOTO_FONTS]);
        assert_eq!(fonts_with("ろ한"), [&NOTO_CJK_FONTS]);
        assert_eq!(fonts_with("ろ\u{1780}"), [&NOTO_FONTS, &NOTO_CJK_FONTS]);
        // Apple's logo, which some layouts have
        assert_eq!(fonts_with("\u{f8ff}"), [] as [&super::Package; 0]);
        assert_eq!(fonts_with(""), [] as [&super::Package; 0]);
    }
}
