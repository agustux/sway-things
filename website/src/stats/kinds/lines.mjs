// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Values over time, a line per series. A single series may be filled down to the axis.

import { cell, grid, legendOf, releasesFor, timeCells, tip, tooltip } from './frame.mjs';

/**
 * spec: {
 *   series: [{ name, color, points: [[time, value]], step?, fill?, dots?, hollow? ((j) → whether dot j is hollow) }],
 *   endLabels? (the last value at the end of each line), releases? (U.releaseLines()), format?,
 *   axis? ({ min, max, log, name, format }), xAxis? (more of it), tooltip? ((j) → parts of the tip, see frame.tip,
 *   for series that share their times), head?, legend?, note?, grid?
 * }
 */
export function lines(U, spec, hidden = new Set(), { compact = false } = {}) {
  const format = spec.format ?? U.fmt;
  const visible = spec.series.filter((s) => !hidden.has(s.name));

  const series = visible.map((s) => ({
    name: s.name,
    type: 'line',
    color: s.color,
    step: s.step ? 'end' : false,
    symbol: s.dots ? 'circle' : 'none',
    symbolSize: 8,
    showSymbol: Boolean(s.dots),
    lineStyle: { width: 2 },
    areaStyle: s.fill ? { color: s.color, opacity: 0.15 } : undefined,
    endLabel: spec.endLabels
      ? { show: true, formatter: (p) => format(p.value[1]), color: U.TEXT2, fontSize: 11 }
      : undefined,
    data: s.points.map((point, j) =>
      s.dots && s.hollow?.(j)
        ? { value: point, itemStyle: { color: U.SURFACE, borderColor: s.color, borderWidth: 2 } }
        : point
    ),
  }));
  if (series.length && spec.releases) {
    series.at(-1).markLine = releasesFor(
      spec.releases,
      compact,
      visible.flatMap((s) => s.points.map((point) => point[0])),
    );
  }

  const formatter = (ps) => {
    if (!ps.length) {
      return '';
    }
    const rows = ps.map((p) => ({ name: p.seriesName, color: p.color, value: format(p.value[1]) }));
    const title = String(ps[0].value[0]).slice(0, 10);
    return tip(U, { title, rows, ...spec.tooltip?.(ps[0].dataIndex) });
  };

  const axis = spec.axis ?? {};
  const option = {
    tooltip: tooltip(formatter),
    grid: grid({ right: spec.endLabels ? 56 : 24, ...spec.grid }),
    xAxis: { type: 'time', ...spec.xAxis },
    yAxis: {
      type: axis.log ? 'log' : 'value',
      name: axis.name,
      min: axis.min,
      max: axis.max,
      axisLabel: { formatter: axis.format ?? ((v) => U.fmt(v)) },
    },
    series,
  };

  // A row per time any series has a value at; the last value at a time wins.
  const times = [...new Set(spec.series.flatMap((s) => s.points.map((p) => p[0])))].sort();
  const at = spec.series.map((s) => new Map(s.points.map((p) => [p[0], p[1]])));
  const table = {
    head: [spec.head ?? 'date', ...spec.series.map((s) => s.name)],
    rows: timeCells(times).map((t, j) => [t, ...at.map((m) => cell(m.get(times[j])))]),
  };

  return {
    option,
    table,
    legend: spec.legend ?? (spec.series.length > 1 ? legendOf(spec.series, hidden) : null),
    note: spec.note,
  };
}
