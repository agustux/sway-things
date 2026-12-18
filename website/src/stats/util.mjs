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

  return { ...c, esc, fmt, day, week, countBy, median, releaseLines };
}
