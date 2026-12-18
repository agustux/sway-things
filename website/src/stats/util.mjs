// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Helpers the charts share. makeUtil binds them to the colors of the current scheme and the data loader.

const HTML = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

/** Text made safe for the HTML of a tooltip: titles, paths and names come from outside. */
export const esc = (value) => String(value).replace(/[&<>"']/g, (ch) => HTML[ch]);

/** A number in a few characters: 950, 1.2k, 34k, 1.5M. */
export const fmt = (n) =>
  n >= 1e6
    ? `${(n / 1e6).toFixed(1)}M`
    : n >= 1e4
    ? `${Math.round(n / 1e3)}k`
    : n >= 1e3
    ? `${(n / 1e3).toFixed(1)}k`
    : String(Math.round(n * 10) / 10);

export const day = (iso) => iso.slice(0, 10);

/** The ISO week of an ISO date, like 2026-W47. */
export function week(iso) {
  const d = new Date(`${iso.slice(0, 10)}T00:00:00Z`);
  const weekday = (d.getUTCDay() + 6) % 7;
  d.setUTCDate(d.getUTCDate() - weekday + 3);
  const first = new Date(Date.UTC(d.getUTCFullYear(), 0, 4));
  const n = 1 + Math.round(((d - first) / 864e5 - 3 + ((first.getUTCDay() + 6) % 7)) / 7);
  return `${d.getUTCFullYear()}-W${String(n).padStart(2, '0')}`;
}

export function countBy(list, key) {
  const counts = new Map();
  for (const x of list) {
    const k = typeof key === 'function' ? key(x) : x[key];
    counts.set(k, (counts.get(k) ?? 0) + 1);
  }
  return counts;
}

export function median(xs) {
  if (!xs.length) {
    return 0;
  }
  const sorted = [...xs].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

// sRGB hex ↔ OKLCH, for ramps that stay even to the eye (https://bottosson.github.io/posts/oklab/).
const toLinear = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const toGamma = (v) => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);

function oklch(hex) {
  const [r, g, b] = [1, 3, 5].map((i) => toLinear(parseInt(hex.slice(i, i + 2), 16) / 255));
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [L, Math.hypot(A, B), Math.atan2(B, A)];
}

function hex([L, C, H]) {
  const A = C * Math.cos(H);
  const B = C * Math.sin(H);
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3;
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3;
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3;
  const rgb = [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
  return `#${
    rgb.map((v) => Math.round(255 * Math.min(1, Math.max(0, toGamma(v)))).toString(16).padStart(2, '0')).join('')
  }`;
}

/** n colors from `from` to `to`, evenly in OKLCH, around the shorter way of the hue circle. */
export function blend(from, to, n) {
  const a = oklch(from);
  const b = oklch(to);
  let dh = b[2] - a[2];
  if (dh > Math.PI) {
    dh -= 2 * Math.PI;
  } else if (dh < -Math.PI) {
    dh += 2 * Math.PI;
  }
  return Array.from({ length: n }, (_, i) => {
    const t = n > 1 ? i / (n - 1) : 1;
    return hex([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + dh * t]);
  });
}

export function makeUtil(c, load) {
  /** The release tags as a markLine on a time axis. */
  async function releaseLines() {
    const releases = await load('releases');
    if (!releases) {
      return undefined;
    }
    return {
      silent: true,
      symbol: 'none',
      lineStyle: { color: c.OTHER, type: 'dashed', width: 1, opacity: 0.6 },
      label: { color: c.TEXT2, formatter: '{b}', position: 'insideEndTop', fontSize: 9, distance: 2 },
      data: releases.map((r) => ({ name: r.tag, xAxis: r.date })),
    };
  }

  return { ...c, esc, fmt, day, week, countBy, median, blend, releaseLines };
}
