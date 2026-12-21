// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Layers stacked over time. Stacked areas that share an edge leave a seam where the edge is smoothed, so here no
// layer shares one: each is drawn from the baseline up to its running total, the upper layers behind the lower ones.

import { cell, grid, legendOf, releasesFor, timeCells, tip, tooltip } from './frame.mjs';

const valueOf = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : 0);

/**
 * spec: {
 *   x: the times, as ISO dates or times,
 *   layers: [{ name, color, values }], the bottom one first,
 *   share? (each layer as a share of the total), step? (default true: a value holds until the next),
 *   points? (a dot per value), hollow? ((j) → whether the dots at j are hollow),
 *   releases? (U.releaseLines()), zoom? (a slider below), format?, axis? ({ min, max, format }), xAxis? (more of it),
 *   tooltip? ((j) → parts of the tip, see frame.tip), head?, legend?, note?, grid?
 * }
 */
export function areas(U, spec, hidden = new Set(), { compact = false } = {}) {
  const { x, share = false, step = true, points = false } = spec;
  const format = spec.format ?? (share ? (v) => `${v.toFixed(1)} %` : U.fmt);
  const visible = spec.layers.filter((l) => !hidden.has(l.name));

  // The running totals, bottom to top.
  const totals = x.map((_, j) => visible.reduce((sum, l) => sum + valueOf(l.values[j]), 0));
  const scaled = (l, j) => {
    const v = valueOf(l.values[j]);
    return share ? (totals[j] ? (100 * v) / totals[j] : 0) : v;
  };
  const tops = [];
  visible.forEach((l, k) => {
    tops.push(x.map((_, j) => (k ? tops[k - 1][j] : 0) + scaled(l, j)));
  });

  const series = visible.map((l, k) => ({
    name: l.name,
    type: 'line',
    step: step ? 'end' : false,
    color: l.color,
    symbol: points ? 'circle' : 'none',
    symbolSize: 7,
    showSymbol: points,
    lineStyle: { width: 0 },
    areaStyle: { color: l.color, opacity: 1 },
    // A hovered series comes to the front, lighter: its area from the baseline would cover the layers below it.
    emphasis: { disabled: true },
    data: x.map((t, j) => {
      const value = [t, Math.round(tops[k][j] * 1e6) / 1e6];
      return points && spec.hollow?.(j)
        ? { value, itemStyle: { color: U.SURFACE, borderColor: l.color, borderWidth: 2 } }
        : value;
    }),
  }));
  // The top layer first, so it lies behind the others.
  series.reverse();
  if (series.length && spec.releases) {
    series.at(-1).markLine = releasesFor(spec.releases, compact, x);
  }

  const formatter = (ps) => {
    const j = ps[0]?.dataIndex;
    if (j === undefined) {
      return '';
    }
    // As stacked: the top layer first.
    const rows = [...visible]
      .reverse()
      .filter((l) => valueOf(l.values[j]) > 0)
      .map((l) => ({ name: l.name, color: l.color, value: format(scaled(l, j)) }));
    const lines = share ? [] : [`total <b>${U.esc(U.fmt(totals[j]))}</b>`];
    return tip(U, { title: String(x[j]).slice(0, 10), rows, lines, ...spec.tooltip?.(j) });
  };

  const zoom = spec.zoom
    ? {
      dataZoom: [
        { type: 'inside', zoomOnMouseWheel: 'ctrl', moveOnMouseWheel: false, moveOnMouseMove: true },
        {
          type: 'slider',
          bottom: 8,
          height: 24,
          borderColor: U.GRID,
          backgroundColor: 'transparent',
          fillerColor: `${U.SERIES[0]}33`,
          handleStyle: { color: U.SURFACE, borderColor: U.TEXT2 },
          moveHandleStyle: { color: U.TEXT2 },
          textStyle: { color: U.TEXT2 },
          dataBackground: { lineStyle: { color: U.TEXT2 }, areaStyle: { color: U.GRID } },
          selectedDataBackground: {
            lineStyle: { color: U.SERIES[0] },
            areaStyle: { color: U.SERIES[0], opacity: 0.3 },
          },
        },
      ],
    }
    : {};

  const option = {
    tooltip: tooltip(formatter),
    grid: grid({ right: 24, ...(spec.zoom ? { bottom: 64 } : {}), ...spec.grid }),
    xAxis: { type: 'time', ...spec.xAxis },
    yAxis: {
      type: 'value',
      min: spec.axis?.min,
      max: spec.axis?.max ?? (share ? 100 : undefined),
      axisLabel: { formatter: spec.axis?.format ?? (share ? '{value} %' : (v) => U.fmt(v)) },
    },
    ...zoom,
    series,
  };

  const table = {
    head: [spec.head ?? 'date', ...spec.layers.map((l) => l.name)],
    rows: timeCells(x).map((t, j) => [t, ...spec.layers.map((l) => cell(valueOf(l.values[j])))]),
  };

  return {
    option,
    table,
    legend: spec.legend ?? legendOf(spec.layers, hidden),
    note: spec.note,
  };
}
