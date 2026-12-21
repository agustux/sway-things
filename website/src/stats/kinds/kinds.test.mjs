// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// The chart kinds: what they draw, what their tooltips and tables say. Bars are drawn against a stand-in for the
// coordinate system, so their geometry is checked exactly.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { makeUtil } from '../util.mjs';
import { areas } from './areas.mjs';
import { bars } from './bars.mjs';
import { cell, releasesFor, shortName, timeCells, tip } from './frame.mjs';
import { lines } from './lines.mjs';
import { scatter } from './scatter.mjs';

const U = makeUtil(
  {
    SERIES: ['#s0', '#s1', '#s2'],
    OTHER: '#o',
    TEXT: '#t',
    TEXT2: '#t2',
    GRID: '#g',
    SURFACE: '#sf',
    DEEP: '#d',
    FONT: 'F',
  },
  async () => null,
);

/** Upright: category i is centered at 20 + 10 i, value v sits at 200 − v; a band is 10 wide. */
const upright = {
  coord: ([i, v]) => [20 + 10 * i, 200 - v],
  size: () => [10, 0],
};
/** Lying: category i is centered at 20 + 10 i, value v sits at 10 + v. */
const lying = {
  coord: ([v, i]) => [10 + v, 20 + 10 * i],
  size: () => [0, 10],
};

/** What series k draws at category i. */
const drawn = (figure, k, i, api) => figure.option.series[k].renderItem({ dataIndex: i }, api);

test('draws a stack as one shape, rounded at its top, with a hairline between its segments', () => {
  const figure = bars(U, {
    categories: ['a', 'b'],
    series: [
      { name: 'x', color: '#x', values: [10, 5] },
      { name: 'y', color: '#y', values: [20, 0] },
      { name: 'z', color: '#z', values: [null, 0.5] },
    ],
  });
  // Thickness: 62 % of the band.
  const [x, y] = [drawn(figure, 0, 0, upright), drawn(figure, 1, 0, upright)];
  assert.deepEqual(x.shape, { x: 16.9, y: 190, width: 6.2, height: 10 });
  // Every segment is cut from the whole stack, which is rounded at its top only.
  const outline = { x: 16.9, y: 170, width: 6.2, height: 30, r: [3.1, 3.1, 0, 0] };
  assert.deepEqual(x.clipPath.shape, outline);
  assert.deepEqual(y.clipPath.shape, outline);
  // The segment above the first leaves a pixel of the card at its foot.
  assert.deepEqual(y.shape, { x: 16.9, y: 170, width: 6.2, height: 19 });
  assert.equal(y.style.fill, '#y');
  // Nothing to draw.
  assert.equal(drawn(figure, 2, 0, upright), null);
  assert.equal(drawn(figure, 1, 1, upright), null);
  // A sliver on top of b: its stack still ends round, the sliver keeps what is left of it.
  const sliver = drawn(figure, 2, 1, upright);
  assert.deepEqual(sliver.clipPath.shape.r, [3.1, 3.1, 0, 0]);
  assert.equal(sliver.clipPath.shape.height, 5.5);
  assert.deepEqual([sliver.shape.y, sliver.shape.height], [194.5, 0.25]);
  // The value axis reaches the end of each stack.
  assert.deepEqual(figure.option.series[1].data, [[0, 30, 20], [1, 5, 0]]);
  assert.equal(figure.option.xAxis.type, 'category');
});

test('lays bars down, rounded at their right end, read top to bottom', () => {
  const figure = bars(U, {
    categories: ['a'],
    horizontal: true,
    series: [{ name: 'x', color: '#x', values: [100] }, { name: 'y', color: '#y', values: [50] }],
  });
  const y = drawn(figure, 1, 0, lying);
  assert.deepEqual(y.clipPath.shape, { x: 10, y: 16.9, width: 150, height: 6.2, r: [0, 3.1, 3.1, 0] });
  assert.deepEqual([y.shape.x, y.shape.width], [111, 49]);
  assert.equal(figure.option.yAxis.inverse, true);
  assert.deepEqual(figure.option.series[0].encode, { x: 1, y: 0 });
});

test('leaves the series switched off out of the stack', () => {
  const spec = {
    categories: ['a'],
    series: [{ name: 'x', color: '#x', values: [10] }, { name: 'y', color: '#y', values: [20] }],
  };
  const figure = bars(U, spec, new Set(['x']));
  assert.deepEqual(figure.option.series.map((s) => s.name), ['y']);
  const y = drawn(figure, 0, 0, upright);
  // Now first and alone: no hairline, its own end.
  assert.deepEqual([y.shape.y, y.shape.height], [180, 20]);
  assert.deepEqual(figure.legend.items.map((i) => [i.name, i.hidden]), [['x', true], ['y', false]]);
  // The table keeps every series.
  assert.deepEqual(figure.table, { head: ['', 'x', 'y', 'total'], rows: [['a', '10', '20', '30']] });
});

test('sets bars side by side, each rounded, and names the value at its end', () => {
  const figure = bars(U, {
    categories: ['a'],
    stacked: false,
    labels: true,
    series: [{ name: 'x', color: '#x', values: [10] }, { name: 'y', color: '#y', values: [0] }],
  });
  const x = drawn(figure, 0, 0, upright);
  const [rect, text] = x.children;
  // 80 % of the band less a gap, shared by two bars.
  assert.equal(rect.shape.width, 3);
  assert.deepEqual(rect.clipPath.shape.r, [1.5, 1.5, 0, 0]);
  assert.deepEqual([text.style.text, text.style.y, text.style.align], ['10', 186, 'center']);
  // A bar of nothing still says so.
  assert.equal(drawn(figure, 1, 0, upright).style.text, '0');
  assert.equal(figure.option.grid.top, 24);
  assert.equal(figure.table.head.includes('total'), false);
});

test('names a stack once, at its end, with its total', () => {
  const figure = bars(U, {
    categories: ['a'],
    horizontal: true,
    labels: true,
    format: (v) => `${v} items`,
    series: [{ name: 'x', color: '#x', values: [1] }, { name: 'y', color: '#y', values: [2] }],
  });
  assert.equal(drawn(figure, 0, 0, lying).type, 'rect');
  const [, text] = drawn(figure, 1, 0, lying).children;
  assert.deepEqual([text.style.text, text.style.x, text.style.align], ['3 items', 19, 'left']);
  assert.equal(figure.option.grid.right, 44);
});

test('colors a bar by its category when asked', () => {
  const figure = bars(U, {
    categories: ['a', 'b'],
    series: [{ name: 'x', color: '#x', colors: ['#a', '#b'], values: [1, 2] }],
  });
  assert.equal(drawn(figure, 0, 1, upright).style.fill, '#b');
  assert.equal(figure.legend, null);
});

test('tells a stack in its tooltip, top segment first, and takes more from the chart', () => {
  const spec = {
    categories: ['<a>'],
    series: [
      { name: 'x', color: '#x', values: [1] },
      { name: 'y', color: '#y', values: [2] },
      { name: 'z', color: '#z', values: [0] },
    ],
  };
  const html = bars(U, spec).option.tooltip.formatter([{ dataIndex: 0 }]);
  assert.match(html, /<b>&lt;a&gt;<\/b>/);
  assert.ok(html.indexOf('</i>y') < html.indexOf('</i>x'));
  assert.doesNotMatch(html, /<\/i>z/);
  assert.match(html, /total <b>3<\/b>/);
  const more = bars(U, { ...spec, tooltip: () => ({ sub: 'abc', lines: ['more'] }) }).option.tooltip.formatter([{
    dataIndex: 0,
  }]);
  assert.match(more, /abc/);
  assert.match(more, /more/);
  assert.equal(bars(U, spec).option.tooltip.formatter([]), '');
});

test('shortens the names of lying bars in a compact plot', () => {
  const spec = {
    categories: ['gui/src/widgets/page_view/backup.rs'],
    horizontal: true,
    series: [{ name: 'x', values: [1] }],
  };
  const label = (compact) => bars(U, spec, new Set(), { compact }).option.yAxis.axisLabel.formatter(spec.categories[0]);
  assert.equal(label(false), 'gui/src/widgets/page_view/backup.rs');
  assert.equal(label(true), '…ge_view/backup.rs');
  assert.equal(bars(U, spec, new Set(), { compact: true }).option.xAxis.splitNumber, 3);
});

test('stacks areas without shared edges: each from the baseline, the top one behind', () => {
  const figure = areas(U, {
    x: ['2026-11-01', '2026-11-02'],
    layers: [
      { name: 'low', color: '#l', values: [1, 2] },
      { name: 'high', color: '#h', values: [3, null] },
    ],
    releases: { data: [] },
  });
  const [high, low] = figure.option.series;
  assert.deepEqual([high.name, low.name], ['high', 'low']);
  assert.deepEqual(high.data, [['2026-11-01', 4], ['2026-11-02', 2]]);
  assert.deepEqual(low.data, [['2026-11-01', 1], ['2026-11-02', 2]]);
  assert.equal(high.stack, undefined);
  assert.deepEqual([high.lineStyle.width, high.areaStyle.opacity, high.step], [0, 1, 'end']);
  // Hovering keeps every layer where it is and as it is.
  assert.deepEqual([high.emphasis, low.emphasis], [{ disabled: true }, { disabled: true }]);
  // The release lines lie in front.
  assert.equal(low.markLine.data.length, 0);
  assert.deepEqual(figure.table, {
    head: ['date', 'low', 'high'],
    rows: [['2026-11-01', '1', '3'], ['2026-11-02', '2', '0']],
  });
  const html = figure.option.tooltip.formatter([{ dataIndex: 0 }]);
  assert.ok(html.indexOf('</i>high') < html.indexOf('</i>low'));
  assert.match(html, /total <b>4<\/b>/);
  // A layer without lines at a time is left out of its tooltip.
  assert.doesNotMatch(figure.option.tooltip.formatter([{ dataIndex: 1 }]), /<\/i>high/);
});

test('stacks areas as shares, with hollow dots where asked', () => {
  const figure = areas(U, {
    x: ['2026-11-01'],
    share: true,
    points: true,
    hollow: () => true,
    layers: [{ name: 'a', color: '#a', values: [1] }, { name: 'b', color: '#b', values: [3] }],
  });
  const [b, a] = figure.option.series;
  assert.equal(a.data[0].value[1], 25);
  assert.equal(b.data[0].value[1], 100);
  assert.equal(b.data[0].itemStyle.color, '#sf');
  assert.equal(figure.option.yAxis.max, 100);
  assert.match(figure.option.tooltip.formatter([{ dataIndex: 0 }]), /75\.0 %/);
  assert.equal(areas(U, { x: [], layers: [], share: true }).option.tooltip.formatter([]), '');
});

test('zooms areas with a slider when asked, and names the releases shorter and fewer in a compact plot', () => {
  const releases = {
    label: { formatter: '{b}', position: 'insideEndTop' },
    data: [
      { name: 'v0.1.0', xAxis: '2026-11-01T10:00:00+01:00' },
      { name: 'v0.2.0', xAxis: '2026-11-10' },
      { name: 'v0.2.1', xAxis: '2026-11-11' },
      { name: 'v0.3.0', xAxis: '2026-11-30' },
    ],
  };
  const spec = {
    x: ['2026-11-01', '2026-12-02'],
    zoom: true,
    releases,
    layers: [{ name: 'a', values: [1, 2] }],
  };
  assert.equal(areas(U, spec).option.dataZoom.length, 2);
  assert.equal(areas(U, spec).option.grid.bottom, 64);
  // A wide plot draws the release lines as they come.
  assert.equal(areas(U, spec).option.series[0].markLine, releases);
  const compact = areas(U, spec, new Set(), { compact: true }).option.series[0].markLine;
  assert.equal(compact.label.position, 'insideEndTop');
  assert.deepEqual(
    ['v0.1.0', 'v0.2.1', 'v0.10.0', 'v1.2.3', 'v2.0.0-rc.1'].map((name) => compact.label.formatter({ name })),
    ['0.1', '0.2.1', '0.10', '1.2.3', '2.0.0-rc.1'],
  );
  // Every line stays; of two names a day apart, the later one is kept.
  assert.deepEqual(compact.data.map((d) => d.name), ['v0.1.0', 'v0.2.0', 'v0.2.1', 'v0.3.0']);
  assert.deepEqual(compact.data.map((d) => d.label?.show ?? true), [true, false, true, true]);
  assert.equal(releasesFor(undefined, true), undefined);
  // Lines pass the times of their points as the extent of the axis.
  const drawn = lines(
    U,
    {
      releases,
      series: [{ name: 'a', points: [['2026-11-01', 1], ['2026-12-02', 2]] }],
    },
    new Set(),
    { compact: true },
  );
  assert.deepEqual(drawn.option.series[0].markLine.data.map((d) => d.label?.show ?? true), [true, false, true, true]);
});

test('draws lines, a row per time in their table', () => {
  const figure = lines(U, {
    endLabels: true,
    format: (v) => `${v} min`,
    series: [
      { name: 'a', color: '#a', fill: true, step: true, points: [['2026-11-01', 1], ['2026-11-03', 3]] },
      { name: 'b', color: '#b', dots: true, hollow: (j) => j === 0, points: [['2026-11-02', 2]] },
    ],
  });
  const [a, b] = figure.option.series;
  assert.deepEqual([a.step, a.areaStyle.opacity, b.areaStyle], ['end', 0.15, undefined]);
  assert.equal(b.data[0].itemStyle.borderColor, '#b');
  assert.equal(a.endLabel.formatter({ value: ['x', 4] }), '4 min');
  assert.deepEqual(figure.table.rows, [['2026-11-01', '1', ''], ['2026-11-02', '', '2'], ['2026-11-03', '3', '']]);
  const html = figure.option.tooltip.formatter([{
    dataIndex: 0,
    seriesName: 'a',
    color: '#a',
    value: ['2026-11-01T10:00', 1],
  }]);
  assert.match(html, /<b>2026-11-01<\/b>/);
  assert.match(html, /1 min/);
  assert.equal(figure.option.tooltip.formatter([]), '');
  assert.equal(lines(U, { series: [{ name: 'a', points: [] }] }).legend, null);
  assert.equal(lines(U, { axis: { log: true }, series: [] }).option.yAxis.type, 'log');
});

test('draws dots, names them unless the plot is compact, and tells each in its tooltip', () => {
  const spec = {
    xAxis: { type: 'log', name: 'changes', middle: true },
    yAxis: { type: 'log', name: 'lines' },
    series: [
      { name: 'files', color: '#f', points: [{ name: 'a<', x: 1, y: 2, label: 'a', color: '#c' }] },
      { name: 'median', color: '#m', line: true, points: [{ x: 1, y: 2 }] },
    ],
    tooltip: (point) => ({ title: point.name ?? 'median' }),
    table: { head: ['file', 'changes'], rows: [['a<', 1.25]] },
  };
  const figure = scatter(U, spec);
  const [dots, line] = figure.option.series;
  assert.deepEqual([dots.type, line.type], ['scatter', 'line']);
  assert.equal(dots.data[0].label.formatter, 'a');
  assert.equal(scatter(U, spec, new Set(), { compact: true }).option.series[0].data[0].label, undefined);
  assert.match(figure.option.tooltip.formatter({ seriesIndex: 0, dataIndex: 0 }), /a&lt;/);
  assert.deepEqual(figure.table.rows, [['a<', '1.3']]);
  assert.equal(figure.option.grid.top, 32);
  assert.equal(figure.option.yAxis.nameTextStyle.align, 'left');
  assert.equal(scatter(U, spec, new Set(['files'])).option.tooltip.formatter({ seriesIndex: 1, dataIndex: 0 }), '');
});

test('shares a tooltip, table cells and short names', () => {
  const rows = Array.from({ length: 13 }, (_, i) => ({ name: `r${i}`, value: String(i) }));
  const html = tip(U, { title: 't', sub: 's', rows, lines: ['l'] });
  // Thirteen rows flow into two columns of seven.
  assert.match(html, /repeat\(7,auto\)/);
  assert.match(html, /<span style="color:#t2">s<\/span>/);
  assert.equal(tip(U, { title: 't' }), '<div style="font-size:12px;line-height:1.5"><b>t</b></div>');
  assert.deepEqual(timeCells(['2026-11-01T10:00:00Z', '2026-11-02T09:00:00Z']), ['2026-11-01', '2026-11-02']);
  assert.deepEqual(timeCells(['2026-11-01T10:00:00Z', '2026-11-01T12:30:00Z']), [
    '2026-11-01 10:00 UTC',
    '2026-11-01 12:30 UTC',
  ]);
  assert.deepEqual([cell(null), cell(1.26), cell(3)], ['', '1.3', '3']);
  assert.equal(shortName('Man pages and completions', true), 'Man pages and com…');
  assert.equal(shortName('short', true), 'short');
});
