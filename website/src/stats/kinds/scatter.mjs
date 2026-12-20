// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Dots on two axes, and lines through some of them.

import { cell, grid, legendOf, tip } from './frame.mjs';

const axisOf = (U, a = {}) => ({
  type: a.type ?? 'value',
  name: a.name,
  nameLocation: a.middle ? 'middle' : undefined,
  nameGap: a.middle ? 26 : undefined,
  // A name above the axis starts at the axis line, clear of the labels left of it.
  nameTextStyle: a.middle ? undefined : { align: 'left' },
  min: a.min,
  axisLabel: { formatter: a.format ?? (a.type === 'time' ? undefined : (v) => U.fmt(v)) },
  splitLine: a.type === 'time' ? { show: false } : { lineStyle: { color: U.GRID, type: 'dashed' } },
});

/**
 * spec: {
 *   xAxis, yAxis: { type ('value', 'log' or 'time'), name, middle? (the name below the axis), min, format },
 *   series: [{ name, color, line? (joined, not dots), points: [{ x, y, name?, size?, label?, color? }] }],
 *   tooltip: ((point, series) → parts of the tip, see frame.tip),
 *   table: { head, rows }, legend?, note?, grid?
 * }
 */
export function scatter(U, spec, hidden = new Set(), { compact = false } = {}) {
  const visible = spec.series.filter((s) => !hidden.has(s.name));
  const series = visible.map((s) => ({
    name: s.name,
    type: s.line ? 'line' : 'scatter',
    color: s.color,
    symbol: 'circle',
    symbolSize: s.line ? 6 : 8,
    lineStyle: s.line ? { width: 2 } : undefined,
    itemStyle: s.line ? undefined : { borderColor: U.SURFACE, borderWidth: 1, opacity: 0.7 },
    data: s.points.map((p) => ({
      name: p.name,
      value: [p.x, p.y],
      symbolSize: p.size,
      itemStyle: p.color ? { color: p.color, opacity: 0.95 } : undefined,
      // A compact plot has no room for names: the tooltip tells them.
      label: p.label && !compact
        ? { show: true, formatter: p.label, position: 'right', color: U.TEXT, fontSize: 11 }
        : undefined,
    })),
  }));

  const formatter = (p) => {
    const s = visible[p.seriesIndex];
    return s ? tip(U, spec.tooltip(s.points[p.dataIndex], s)) : '';
  };

  return {
    option: {
      tooltip: { trigger: 'item', confine: true, padding: [8, 10], formatter },
      // A name above the y axis needs room.
      grid: grid({ right: 32, top: spec.yAxis?.name ? 32 : 16, ...spec.grid }),
      xAxis: axisOf(U, spec.xAxis),
      yAxis: axisOf(U, spec.yAxis),
      series,
    },
    table: {
      head: spec.table.head,
      rows: spec.table.rows.map((row) => row.map((v) => (typeof v === 'number' ? cell(v) : v))),
    },
    legend: spec.legend ?? (spec.series.length > 1 ? legendOf(spec.series, hidden) : null),
    note: spec.note,
  };
}
