// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Colors taken from a picture, to match the windows to the wallpaper, and the colors of the
//! focused window made from one of them.
//!
//! [`extract`] sorts the pixels into buckets of similar colors (16 steps per channel) and ranks
//! the buckets by how much of the picture they cover, weighted toward saturated colors of a
//! middle lightness: those make good borders and accents, while the near black and near white
//! of shadows and skies rarely do. It then takes the best ones that differ clearly from the
//! ones taken before. Everything runs on the pixels given; nothing is read or fetched.
//!
//! ```
//! use sway_things_core::command::Color;
//! use sway_things_core::theme::palette::extract;
//!
//! let pixels = vec![[0x28, 0x55, 0x77]; 100];
//! assert_eq!(extract(pixels, 5), [Color::rgb(0x28, 0x55, 0x77)]);
//! ```

use super::{Rgb, text_on};
use crate::command::Color;
use crate::registry::Value;
use crate::registry::windows::{
    FOCUSED_BACKGROUND, FOCUSED_BORDER, FOCUSED_CHILD_BORDER, FOCUSED_INDICATOR, FOCUSED_TEXT,
};

/// The steps per channel of a bucket: 16, the upper four bits.
const SHIFT: u32 = 4;

/// The least share of the pixels a bucket must hold to be offered, unless no bucket does: a
/// few stray pixels are noise, not a color of the picture.
const LEAST_SHARE: f64 = 0.002;

/// How far apart (in RGB from 0 to 1) the colors offered are at least.
const DISTANCE: f64 = 0.18;

/// How strongly the split indicator differs from the border: this much of the title's text
/// color painted over it.
const INDICATOR: f64 = 0.35;

/// A bucket of similar pixels: how many, and the sum of each channel.
#[derive(Debug, Clone, Copy, Default)]
struct Bucket {
    count: u64,
    sums: [u64; 3],
}

impl Bucket {
    /// The mean color of the bucket's pixels.
    fn color(self) -> Color {
        let mean = |sum: u64| u8::try_from(sum / self.count.max(1)).unwrap_or(u8::MAX);
        Color::rgb(mean(self.sums[0]), mean(self.sums[1]), mean(self.sums[2]))
    }
}

/// At most `most` colors of the picture with `pixels`, the best first: the colors that cover
/// much of it, saturated ones and those of a middle lightness before others, each clearly
/// apart from those before. Empty without pixels.
pub fn extract(pixels: impl IntoIterator<Item = [u8; 3]>, most: usize) -> Vec<Color> {
    let mut buckets = vec![Bucket::default(); 1 << (3 * SHIFT)];
    let mut total = 0_u64;
    for [r, g, b] in pixels {
        let index = |channel: u8| usize::from(channel >> (8 - SHIFT));
        let bucket = &mut buckets[(index(r) << (2 * SHIFT)) | (index(g) << SHIFT) | index(b)];
        bucket.count += 1;
        bucket.sums[0] += u64::from(r);
        bucket.sums[1] += u64::from(g);
        bucket.sums[2] += u64::from(b);
        total += 1;
    }
    let filled: Vec<Bucket> = buckets
        .into_iter()
        .filter(|bucket| bucket.count > 0)
        .collect();
    let least = share(total, LEAST_SHARE);
    let mut candidates: Vec<(f64, Color)> = filled
        .iter()
        .filter(|bucket| bucket.count >= least)
        .map(|bucket| (score(*bucket), bucket.color()))
        .collect();
    if candidates.is_empty() {
        candidates = filled
            .iter()
            .map(|bucket| (score(*bucket), bucket.color()))
            .collect();
    }
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut chosen: Vec<Color> = Vec::new();
    for (_, color) in candidates {
        if chosen.len() >= most {
            break;
        }
        if chosen
            .iter()
            .all(|other| distance(*other, color) >= DISTANCE)
        {
            chosen.push(color);
        }
    }
    chosen
}

/// The colors of the focused window made from `color`: its border, title bar and child border
/// in `color`, the title text black or white, whichever reads better on it, and the split
/// indicator a shade toward the text.
pub fn focused_values(color: Color) -> Vec<(&'static str, Value)> {
    let fill = Rgb::from(color);
    let text = text_on(fill);
    let indicator = fill.under(text, INDICATOR);
    [
        (FOCUSED_BORDER, color),
        (FOCUSED_BACKGROUND, color),
        (FOCUSED_TEXT, to_color(text)),
        (FOCUSED_INDICATOR, to_color(indicator)),
        (FOCUSED_CHILD_BORDER, color),
    ]
    .into_iter()
    .map(|(key, color)| (key, Value::Color(color)))
    .collect()
}

/// How good a border or accent the bucket's color makes, by how much of the picture it covers.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of pixels stays far below 2^52"
)]
fn score(bucket: Bucket) -> f64 {
    let (_, saturation, lightness) = Rgb::from(bucket.color()).to_hsl();
    let lightness_weight = if (0.15..=0.85).contains(&lightness) {
        1.0
    } else {
        0.2
    };
    bucket.count as f64 * (0.25 + saturation) * lightness_weight
}

/// `fraction` of `total`, rounded up, at least 1.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count of pixels stays far below 2^52, and the result is positive"
)]
fn share(total: u64, fraction: f64) -> u64 {
    ((total as f64 * fraction).ceil() as u64).max(1)
}

/// The distance of two colors in RGB, each channel from 0 to 1.
fn distance(a: Color, b: Color) -> f64 {
    let (a, b) = (Rgb::from(a), Rgb::from(b));
    ((a.r - b.r).powi(2) + (a.g - b.g).powi(2) + (a.b - b.b).powi(2)).sqrt()
}

/// `rgb` as a color of sway, each channel rounded to a byte.
fn to_color(rgb: Rgb) -> Color {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the channel is clamped to 0..=255 first"
    )]
    let byte = |channel: f64| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::rgb(byte(rgb.r), byte(rgb.g), byte(rgb.b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{LARGE_TEXT, ratio};

    #[test]
    fn a_solid_picture_gives_its_color() {
        let pixels = vec![[0x3b, 0x6e, 0x4f]; 64 * 40];
        assert_eq!(extract(pixels, 5), [Color::rgb(0x3b, 0x6e, 0x4f)]);
    }

    #[test]
    fn a_two_color_picture_gives_both_the_larger_first() {
        let red = [0xc0, 0x30, 0x30];
        let blue = [0x30, 0x50, 0xc0];
        let mut pixels = vec![red; 600];
        pixels.extend(vec![blue; 400]);
        assert_eq!(
            extract(pixels, 5),
            [Color::rgb(0xc0, 0x30, 0x30), Color::rgb(0x30, 0x50, 0xc0)]
        );
    }

    #[test]
    fn a_photo_gives_distinct_colors_and_prefers_color_over_its_shadows() {
        // A sky that fades from pale to deep blue over dark ground, with a small orange sun
        // and a few stray pixels.
        let mut pixels = Vec::new();
        for row in 0..100_u8 {
            for column in 0..160_u16 {
                let pixel = if row < 60 {
                    if (20..24).contains(&row) && (120..130).contains(&column) {
                        [0xf0, 0x90, 0x20]
                    } else {
                        [0x40, 0x70 + row, 0xd0]
                    }
                } else {
                    [0x14, 0x12, 0x10]
                };
                pixels.push(pixel);
            }
        }
        pixels.push([0xff, 0x00, 0xff]);
        let colors = extract(pixels, 5);
        assert!((2..=5).contains(&colors.len()), "{colors:?}");
        let blue = Rgb::from(colors[0]);
        assert!(blue.b > blue.r && blue.b > blue.g, "{colors:?}");
        assert!(
            colors
                .iter()
                .any(|color| { Rgb::from(*color).r > 0.8 && Rgb::from(*color).b < 0.3 }),
            "the sun is offered: {colors:?}"
        );
        assert!(
            !colors.contains(&Color::rgb(0xff, 0x00, 0xff)),
            "{colors:?}"
        );
        for (index, a) in colors.iter().enumerate() {
            for b in &colors[index + 1..] {
                assert!(distance(*a, *b) >= DISTANCE, "{a} and {b}");
            }
        }
    }

    #[test]
    fn colors_that_differ_in_one_channel_stay_apart() {
        for (a, b) in [
            ([0xe0, 0x50, 0x50], [0x20, 0x50, 0x50]),
            ([0x50, 0xe0, 0x50], [0x50, 0x20, 0x50]),
            ([0x50, 0x50, 0xe0], [0x50, 0x50, 0x20]),
        ] {
            let mut pixels = vec![a; 500];
            pixels.extend(vec![b; 400]);
            let colors = extract(pixels, 5);
            let expected = [Color::rgb(a[0], a[1], a[2]), Color::rgb(b[0], b[1], b[2])];
            assert_eq!(colors.len(), 2, "{a:?} and {b:?}: {colors:?}");
            assert!(
                expected.iter().all(|color| colors.contains(color)),
                "{colors:?}"
            );
        }
    }

    #[test]
    fn a_gray_that_covers_most_of_the_picture_comes_first() {
        let gray = [0x80, 0x80, 0x80];
        let red = [0xd0, 0x20, 0x20];
        let mut pixels = vec![gray; 900];
        pixels.extend(vec![red; 100]);
        assert_eq!(
            extract(pixels, 5),
            [Color::rgb(0x80, 0x80, 0x80), Color::rgb(0xd0, 0x20, 0x20)]
        );
    }

    #[test]
    fn the_distance_counts_every_channel() {
        let black = Color::rgb(0, 0, 0);
        for color in [
            Color::rgb(0xff, 0, 0),
            Color::rgb(0, 0xff, 0),
            Color::rgb(0, 0, 0xff),
        ] {
            assert!((distance(black, color) - 1.0).abs() < 1e-9, "{color}");
        }
        let white = Color::rgb(0xff, 0xff, 0xff);
        assert!((distance(black, white) - 3.0_f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn no_pixels_give_no_colors() {
        assert_eq!(extract(Vec::new(), 5), []);
    }

    #[test]
    fn the_focused_title_stays_readable() {
        for color in [
            Color::rgb(0xf5, 0xf5, 0xf4),
            Color::rgb(0x1d, 0x1d, 0x1d),
            Color::rgb(0xe8, 0xd6, 0xa8),
            Color::rgb(0x5b, 0x2a, 0x86),
        ] {
            let values = focused_values(color);
            assert_eq!(values.len(), 5);
            let get = |key: &str| match values.iter().find(|(other, _)| *other == key) {
                Some((_, Value::Color(color))) => Rgb::from(*color),
                _ => panic!("{key} is missing"),
            };
            assert!(ratio(get(FOCUSED_TEXT), get(FOCUSED_BACKGROUND)) >= LARGE_TEXT);
            assert_eq!(get(FOCUSED_CHILD_BORDER), Rgb::from(color));
            assert_ne!(get(FOCUSED_INDICATOR), get(FOCUSED_BORDER));
        }
    }
}
