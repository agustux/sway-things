// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { blend, countBy, day, esc, fmt, makeUtil, median, week } from './util.mjs';

test('escapes text for the HTML of a tooltip', () => {
  assert.equal(esc(`<b title="x">'&'</b>`), '&lt;b title=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/b&gt;');
  assert.equal(esc(42), '42');
});

test('shortens numbers', () => {
  assert.deepEqual([0, 12.34, 950, 1234, 34567, 1500000].map(fmt), ['0', '12.3', '950', '1.2k', '35k', '1.5M']);
});

test('reads days and ISO weeks of ISO dates', () => {
  assert.equal(day('2026-11-02T10:00:00+01:00'), '2026-11-02');
  assert.equal(week('2026-11-02T10:00:00+01:00'), '2026-W45');
  assert.equal(week('2027-01-01'), '2026-W53');
  assert.equal(week('2026-01-01'), '2026-W01');
});

test('counts and takes medians', () => {
  assert.deepEqual([...countBy([{ k: 'a' }, { k: 'b' }, { k: 'a' }], 'k')], [['a', 2], ['b', 1]]);
  assert.deepEqual([...countBy([1, 2, 3, 4], (n) => n % 2)], [[1, 2], [0, 2]]);
  assert.equal(median([]), 0);
  assert.equal(median([5, 1, 3]), 3);
  assert.equal(median([4, 1, 3, 2]), 3);
});

test('blends two colors evenly, ends included', () => {
  const colors = blend('#257de0', '#f47230', 5);
  assert.equal(colors.length, 5);
  assert.equal(colors[0], '#257de0');
  assert.equal(colors[4], '#f47230');
  assert.equal(new Set(colors).size, 5);
  for (const color of colors) {
    assert.match(color, /^#[0-9a-f]{6}$/);
  }
  assert.deepEqual(blend('#257de0', '#f47230', 1), ['#f47230']);
  // From orange to blue goes the other way around the hue circle, through the same colors.
  assert.deepEqual(blend('#f47230', '#257de0', 5), [...colors].reverse());
});

test('blends across the hue angle where it wraps, the short way', () => {
  // Aqua and a sky blue sit on either side of the wrap: the short way stays among the blues and greens.
  for (const [from, to] of [['#00b894', '#0099cc'], ['#0099cc', '#00b894']]) {
    const [, middle] = blend(from, to, 3);
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(middle.slice(i, i + 2), 16));
    assert.ok(r < 0x40 && g > 0x80 && b > 0x80, middle);
  }
});

test('marks the releases on a time axis, or nothing without them', async () => {
  const colors = { TEXT2: '#555', OTHER: '#777' };
  const releases = [{ tag: 'v0.1.0', date: '2026-11-03T11:00:00+01:00' }];
  const util = makeUtil(colors, async () => releases);
  const lines = await util.releaseLines();
  assert.deepEqual(lines.data, [{ name: 'v0.1.0', xAxis: '2026-11-03T11:00:00+01:00' }]);
  assert.equal(await makeUtil(colors, async () => null).releaseLines(), undefined);
  assert.equal(util.TEXT2, '#555');
});
