// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Bars per category: one series, series side by side, or series stacked; upright or lying. ECharts draws its own bars
// with every segment rounded or none, so the bars are drawn here: a stack is one shape, rounded at its outer end and
// square at the baseline, its segments cut from that shape with a hairline between them. So even a segment too thin
// to see leaves the end of its stack round.

import { cell, GAP, grid, legendOf, RADIUS, shortName, tip, tooltip } from './frame.mjs';

/** The share of a band a stack fills, and the most it gets in pixels. */
const FILL = 0.62;
const MAX = 40;
/** Side by side: the share of a band the group fills, the most a bar gets, the gap between bars. */
const GROUP_FILL = 0.8;
const GROUP_MAX = 28;
const GROUP_GAP = 2;

const valueOf = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : 0);

/**
 * spec: {
 *   categories: names in reading order, top to bottom or left to right,
 *   series: [{ name, color, values, colors? (a color per category) }],
 *   horizontal?, stacked? (default true), labels? (the value at the end of each bar or stack),
 *   format? (a value as text), axis? ({ max, format }), head? (the table's first column),
 *   tooltip? ((i) → parts of the tip, see frame.tip), table? ({ head, rows }), note?, legend?, grid?
 * }
 */
export function bars(U, spec, hidden = new Set(), { compact = false } = {}) {
  const { categories, horizontal = false, stacked = true, labels = false } = spec;
  const format = spec.format ?? U.fmt;
  const visible = spec.series.filter((s) => !hidden.has(s.name));
  const n = visible.length;

  // Per category: where each visible series starts and ends, in values.
  const layout = categories.map((_, i) => {
    let at = 0;
    const parts = visible.map((s) => {
      const v = valueOf(s.values[i]);
      const start = stacked ? at : 0;
      at = stacked ? at + v : at;
      return { start, end: start + v, v };
    });
    const shown = parts.map((p, k) => (p.v > 0 ? k : -1)).filter((k) => k >= 0);
    return { parts, total: stacked ? at : 0, first: shown[0], last: shown.at(-1) };
  });

  const renderItem = (k) => (params, api) => {
    const i = params.dataIndex;
    const { parts, total, first, last } = layout[i];
    const part = parts[k];
    const band = api.size(horizontal ? [0, 1] : [1, 0])[horizontal ? 1 : 0];
    let thickness;
    let center = api.coord(horizontal ? [0, i] : [i, 0])[horizontal ? 1 : 0];
    if (stacked || n === 1) {
      thickness = Math.min(band * FILL, MAX);
    } else {
      thickness = Math.min((band * GROUP_FILL - GROUP_GAP * (n - 1)) / n, GROUP_MAX);
      center += (k - (n - 1) / 2) * (thickness + GROUP_GAP);
    }
    const at = (v) => api.coord(horizontal ? [v, i] : [i, v])[horizontal ? 0 : 1];
    const label = (end, value) => ({
      type: 'text',
      silent: true,
      style: {
        text: format(value),
        fill: U.TEXT2,
        font: `11px ${U.FONT}`,
        ...(horizontal
          ? { x: end + 6, y: center, align: 'left', verticalAlign: 'middle' }
          : { x: center, y: end - 4, align: 'center', verticalAlign: 'bottom' }),
      },
    });
    if (!(part.v > 0)) {
      // A bar of nothing still says so; a stack says it once.
      const alone = !stacked || (first === undefined && k === n - 1);
      return labels && alone ? label(at(0), 0) : null;
    }
    const box = (from, to) => {
      const a = at(from);
      const b = at(to);
      return horizontal
        ? { x: Math.min(a, b), y: center - thickness / 2, width: Math.abs(b - a), height: thickness }
        : { x: center - thickness / 2, y: Math.min(a, b), width: thickness, height: Math.abs(b - a) };
    };
    // The whole bar or stack, its outer end rounded.
    const outline = box(0, stacked ? total : part.end);
    const length = horizontal ? outline.width : outline.height;
    const r = Math.min(RADIUS, thickness / 2, length);
    const shape = box(part.start, part.end);
    // A hairline before every segment but the first, where the segment is wide enough to keep some color.
    if (stacked && k !== first) {
      const cut = Math.min(GAP, (horizontal ? shape.width : shape.height) / 2);
      if (horizontal) {
        shape.x += cut;
        shape.width -= cut;
      } else {
        shape.height -= cut;
      }
    }
    const color = visible[k].colors?.[i] ?? visible[k].color;
    const rect = {
      type: 'rect',
      shape,
      style: { fill: color },
      clipPath: { type: 'rect', shape: { ...outline, r: horizontal ? [0, r, r, 0] : [r, r, 0, 0] } },
    };
    if (!labels || (stacked ? k !== last : false)) {
      return rect;
    }
    const text = label(at(stacked ? total : part.end), stacked ? total : part.v);
    return { type: 'group', children: [rect, text] };
  };

  const rows = (i) =>
    visible
      .map((s) => ({ name: s.name, color: s.colors?.[i] ?? s.color, v: s.values[i] }))
      .filter((row) => row.v !== null && row.v !== undefined && (n === 1 || row.v !== 0));
  const formatter = (ps) => {
    const i = ps[0]?.dataIndex;
    if (i === undefined) {
      return '';
    }
    let list = rows(i).map(({ name, color, v }) => ({ name, color, value: format(v) }));
    // Upright stacks list their top segment first, as drawn.
    if (stacked && !horizontal) {
      list = list.reverse();
    }
    const lines = stacked && list.length > 1 ? [`total <b>${U.esc(format(layout[i].total))}</b>`] : [];
    return tip(U, { title: categories[i], rows: list, lines, ...spec.tooltip?.(i) });
  };

  const valueAxis = {
    type: 'value',
    max: spec.axis?.max,
    splitNumber: compact && horizontal ? 3 : undefined,
    axisLabel: { formatter: spec.axis?.format ?? ((v) => U.fmt(v)) },
  };
  const categoryAxis = {
    type: 'category',
    data: categories,
    // Lying bars read top to bottom.
    inverse: horizontal,
    axisLabel: horizontal ? { formatter: (name) => shortName(name, compact) } : { hideOverlap: true },
  };
  const room = labels ? (horizontal ? { right: 44 } : { top: 24 }) : {};

  const option = {
    tooltip: tooltip(formatter, { axisPointer: { type: 'shadow' } }),
    grid: grid({ ...room, ...spec.grid }),
    xAxis: horizontal ? valueAxis : categoryAxis,
    yAxis: horizontal ? categoryAxis : valueAxis,
    series: visible.map((s, k) => ({
      name: s.name,
      type: 'custom',
      // The value axis reaches the end of each segment, so a stack fits.
      data: categories.map((_, i) => [i, layout[i].parts[k].end, valueOf(s.values[i])]),
      encode: horizontal ? { x: 1, y: 0 } : { x: 0, y: 1 },
      itemStyle: { color: s.color },
      clip: false,
      renderItem: renderItem(k),
    })),
  };

  const head = [spec.head ?? '', ...spec.series.map((s) => s.name)];
  const total = stacked && spec.series.length > 1;
  const table = spec.table ?? {
    head: total ? [...head, 'total'] : head,
    rows: categories.map((name, i) => {
      const values = spec.series.map((s) => valueOf(s.values[i]));
      const out = [name, ...values.map(cell)];
      return total ? [...out, cell(values.reduce((a, b) => a + b, 0))] : out;
    }),
  };

  return {
    option,
    table,
    legend: spec.legend ?? (spec.series.length > 1 ? legendOf(spec.series, hidden) : null),
    note: spec.note,
  };
}
