// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// The chart colors, read from the custom properties of the page (src/pages/stats.astro), so light and dark come from
// one place. The categorical slots keep their order in both schemes and are never cycled.

const read = (style, name) => style.getPropertyValue(name).trim();

/** The colors of the current scheme. */
export function colors(root) {
  const style = getComputedStyle(root);
  const list = (prefix, n) => Array.from({ length: n }, (_, i) => read(style, `${prefix}-${i + 1}`));
  return {
    SERIES: list('--series', 8),
    OTHER: read(style, '--stats-other'),
    TEXT: read(style, '--stats-ink'),
    TEXT2: read(style, '--stats-ink-muted'),
    GRID: read(style, '--stats-grid'),
    SURFACE: read(style, '--stats-surface'),
    DEEP: read(style, '--stats-deep'),
    FONT: read(style, '--font-text'),
  };
}

/** The ECharts theme for these colors. */
export function theme(c) {
  return {
    color: c.SERIES,
    backgroundColor: 'transparent',
    textStyle: { color: c.TEXT2, fontFamily: c.FONT },
    tooltip: {
      backgroundColor: c.SURFACE,
      borderColor: c.GRID,
      textStyle: { color: c.TEXT },
      extraCssText: 'box-shadow:0 4px 16px rgb(0 0 0 / 0.25);border-radius:8px;',
    },
    categoryAxis: {
      axisLine: { lineStyle: { color: c.GRID } },
      axisTick: { show: false },
      axisLabel: { color: c.TEXT2 },
      splitLine: { show: false },
    },
    valueAxis: {
      axisLine: { show: false },
      axisLabel: { color: c.TEXT2, hideOverlap: true },
      splitLine: { lineStyle: { color: c.GRID, type: 'dashed' } },
    },
    timeAxis: {
      axisLine: { lineStyle: { color: c.GRID } },
      axisLabel: { color: c.TEXT2, hideOverlap: true },
      splitLine: { show: false },
    },
    logAxis: {
      axisLabel: { color: c.TEXT2, hideOverlap: true },
      splitLine: { lineStyle: { color: c.GRID, type: 'dashed' } },
    },
    line: { symbol: 'none', lineStyle: { width: 2 } },
  };
}
