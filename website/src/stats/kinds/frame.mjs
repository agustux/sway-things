// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// What the chart kinds share: the grid, the axes, the tooltip and the table, in one look. A kind is a function
// (U, spec, hidden, view) → figure: the ECharts option, the table of the data, the legend and a note. `hidden` holds
// the names of the series the reader switched off in the legend; `view.compact` is set on a narrow plot.

/** The radius of the outer end of a bar. */
export const RADIUS = 4;
/** The gap between the segments of a stacked bar, in the card's color. */
export const GAP = 1;

/** The plot area: the legend and the note sit above the canvas, so only the axes need room. */
export const grid = (extra) => ({ left: 8, right: 16, top: 12, bottom: 8, containLabel: true, ...extra });

/** A number as the axes show it. */
export const axisNumber = (U) => (v) => U.fmt(v);

/** The legend of a figure: a switch per series, or labels only. */
export const legendOf = (series, hidden, toggle = true) => ({
  toggle,
  items: series.map((s) => ({ name: s.name, color: s.color, hidden: hidden.has(s.name) })),
});

const swatch = (U, color) =>
  `<i style="display:inline-block;width:10px;height:10px;border-radius:3px;background:${U.esc(color)}"></i>`;

/**
 * The HTML of a tooltip: a title, an optional line beside it, rows of a swatch, a name and a value, then lines of
 * text. Past `columns` rows, the rows flow into more columns. Names and titles are escaped here; `lines` are HTML.
 */
export function tip(U, { title, sub, rows = [], lines = [], columns = 12 }) {
  const head = `<b>${U.esc(title)}</b>${sub ? ` <span style="color:${U.TEXT2}">${U.esc(sub)}</span>` : ''}`;
  let body = '';
  if (rows.length) {
    const height = Math.ceil(rows.length / Math.ceil(rows.length / columns));
    const cells = rows.map(({ name, color, value }) =>
      `<span style="display:flex;align-items:center;gap:6px">${color ? swatch(U, color) : ''}${U.esc(name)}`
      + `<b style="margin-left:auto;padding-left:12px">${U.esc(value)}</b></span>`
    );
    body = `<div style="display:grid;grid-auto-flow:column;grid-template-rows:repeat(${height},auto);gap:2px 20px;`
      + `margin-top:4px;font-variant-numeric:tabular-nums">${cells.join('')}</div>`;
  }
  const text = lines.length ? `<div style="margin-top:4px">${lines.join('<br>')}</div>` : '';
  return `<div style="font-size:12px;line-height:1.5">${head}${body}${text}</div>`;
}

/** The tooltip shell every kind uses. */
export const tooltip = (formatter, extra) => ({
  trigger: 'axis',
  confine: true,
  padding: [8, 10],
  formatter,
  ...extra,
});

/** A time as the table shows it: the day, or the minute when one day has more than one. */
export function timeCells(xs) {
  const days = xs.map((x) => String(x).slice(0, 10));
  const minutes = new Set(days).size < days.length;
  return xs.map((x) => (minutes ? `${String(x).slice(0, 16).replace('T', ' ')} UTC` : String(x).slice(0, 10)));
}

/** A release's name as a compact plot shows it: v0.13.0 is 0.13, v0.2.1 is 0.2.1. */
export const shortRelease = (name) => String(name).replace(/^v/, '').replace(/^(\d+\.\d+)\.0$/, '$1');

// A compact plot keeps a release's name only this share of the time axis away from the next name kept.
const RELEASE_GAP = 1 / 16;

/**
 * The release lines as a plot of this width draws them. A compact plot names them shorter, and only as many as fit:
 * from the latest back, a name too close to the one after it is left out; the line stays. `times` are the times of the
 * plot's data, the extent of its time axis.
 */
export function releasesFor(releases, compact, times = []) {
  if (!releases || !compact) {
    return releases;
  }
  const at = (t) => Date.parse(t);
  const all = [...times.map(at), ...releases.data.map((d) => at(d.xAxis))].filter(Number.isFinite);
  const gap = all.length ? (Math.max(...all) - Math.min(...all)) * RELEASE_GAP : 0;
  const shown = new Set();
  let next = Infinity;
  for (const d of [...releases.data].sort((a, b) => at(b.xAxis) - at(a.xAxis))) {
    if (next - at(d.xAxis) >= gap) {
      shown.add(d);
      next = at(d.xAxis);
    }
  }
  return {
    ...releases,
    label: { ...releases.label, formatter: (p) => shortRelease(p.name) },
    data: releases.data.map((d) => (shown.has(d) ? d : { ...d, label: { show: false } })),
  };
}

/** A category name in a compact plot: a path keeps its end, other names their start. */
export function shortName(name, compact, max = 18) {
  const text = String(name);
  if (!compact || text.length <= max) {
    return text;
  }
  return text.includes('/') ? `…${text.slice(-(max - 1))}` : `${text.slice(0, max - 1)}…`;
}

/** A number as the table shows it: in full, with up to one decimal. */
export const cell = (v) => (v === null || v === undefined ? '' : String(Math.round(v * 10) / 10));
