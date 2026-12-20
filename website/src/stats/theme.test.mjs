// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import assert from 'node:assert/strict';
import { afterEach, test } from 'node:test';

import { colors, theme } from './theme.mjs';

const properties = {
  '--stats-other': '#7a8188',
  '--stats-ink': '#3a3f44',
  '--stats-ink-muted': '#5c6369',
  '--stats-grid': '#dededa',
  '--stats-surface': '#fbfbfa',
  '--stats-deep': '#e9e9e6',
  '--font-text': '"IBM Plex Sans", system-ui, sans-serif',
  ...Object.fromEntries(Array.from({ length: 8 }, (_, i) => [`--series-${i + 1}`, ` #00000${i} `])),
};

afterEach(() => {
  delete globalThis.getComputedStyle;
});

test('reads the chart colors from the page', () => {
  const root = {};
  globalThis.getComputedStyle = (element) => {
    assert.equal(element, root);
    return { getPropertyValue: (name) => properties[name] ?? '' };
  };
  const c = colors(root);
  assert.deepEqual(c.SERIES, Array.from({ length: 8 }, (_, i) => `#00000${i}`));
  assert.equal(c.SURFACE, '#fbfbfa');
  assert.equal(c.FONT, '"IBM Plex Sans", system-ui, sans-serif');
});

test('makes an ECharts theme of them', () => {
  const c = { SERIES: ['#1', '#2'], TEXT: '#t', TEXT2: '#t2', GRID: '#g', SURFACE: '#s', FONT: 'F' };
  const t = theme(c);
  assert.deepEqual(t.color, ['#1', '#2']);
  assert.equal(t.textStyle.fontFamily, 'F');
  assert.equal(t.tooltip.backgroundColor, '#s');
  assert.equal(t.valueAxis.splitLine.lineStyle.color, '#g');
});
