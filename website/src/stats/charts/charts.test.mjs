// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Every chart drawn from the fixture repository's data (../collect/fixture.mjs), in every view it offers, with a
// stand-in for the page's chart context that keeps what the chart asks for.

import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';

import { collectAll } from '../collect/all.mjs';
import { makeFixture } from '../collect/fixture.mjs';
import { makeUtil } from '../util.mjs';
import { areaOf } from './24-coverage-areas.mjs';
import { charts, sections } from './index.mjs';

const COLORS = {
  SERIES: ['#257de0', '#f47230', '#00b894', '#f2a600', '#ee7fac', '#008a17', '#6a4ce2', '#ec4647'],
  OTHER: '#7a8188',
  TEXT: '#3a3f44',
  TEXT2: '#5c6369',
  GRID: '#dededa',
  SURFACE: '#fbfbfa',
  DEEP: '#e9e9e6',
  FONT: 'IBM Plex Sans',
};

let fixture;
let data;

before(async () => {
  fixture = makeFixture();
  const path = process.env.PATH;
  process.env.PATH = `${fixture.bin}:${path}`;
  await collectAll({ repo: fixture.repo, out: fixture.out, cacheDir: fixture.cacheDir });
  process.env.PATH = path;
  data = Object.fromEntries(
    readdirSync(fixture.out).map((file) => [
      file.replace(/\.json$/, ''),
      JSON.parse(readFileSync(join(fixture.out, file), 'utf8')),
    ]),
  );
});

after(() => fixture.remove());

const byId = (id) => charts.find((chart) => chart.id === id);

/** Draws a chart and then every choice of every view it offers; returns what it asked the page for. */
async function draw(chart) {
  const load = async (name) => data[name] ?? null;
  const asked = { plots: [], selects: [], empty: [] };
  const el = {
    style: {},
    innerHTML: '',
    attributes: ['role', 'aria-label'],
    removeAttribute(name) {
      this.attributes = this.attributes.filter((a) => a !== name);
    },
  };
  const ctx = {
    el,
    data: Object.fromEntries(chart.data.map((name) => [name, data[name]])),
    util: makeUtil(COLORS, load),
    load,
    // The figure as drawn, and as drawn in a compact plot.
    plot: (kind, spec) =>
      asked.plots.push({
        spec,
        figure: kind(ctx.util, spec, new Set(), { compact: false }),
        compact: kind(ctx.util, spec, new Set(), { compact: true }),
      }),
    select: (options, onChange, initial) => {
      const select = { options, onChange, initial, disabled: false };
      asked.selects.push(select);
      return select;
    },
    empty: (text) => asked.empty.push(text),
  };
  await chart.render(ctx);
  for (const select of [...asked.selects]) {
    for (const [value] of select.options) {
      await select.onChange(value);
    }
  }
  return { asked, el };
}

/** Every number in the series' data, wherever it sits. */
function values(option) {
  const out = [];
  const walk = (v) => {
    if (typeof v === 'number') {
      out.push(v);
    } else if (Array.isArray(v)) {
      v.forEach(walk);
    } else if (v && typeof v === 'object') {
      walk(v.value);
    }
  };
  for (const series of [option.series ?? []].flat()) {
    walk(series.data);
  }
  return out;
}

test('every chart has an id of its own, a known section, a title, a description and its data', () => {
  const ids = charts.map((chart) => chart.id);
  assert.equal(new Set(ids).size, ids.length);
  const known = sections.map(([id]) => id);
  // Both are anchors on one page.
  assert.deepEqual(ids.filter((id) => known.includes(id)), []);
  for (const chart of charts) {
    assert.ok(known.includes(chart.section), chart.id);
    assert.ok(chart.title && chart.description && chart.height > 0, chart.id);
    assert.ok(Array.isArray(chart.data) && chart.data.length, chart.id);
    assert.equal(typeof chart.render, 'function', chart.id);
  }
});

test('every chart file is in the list', () => {
  const files = readdirSync(new URL('.', import.meta.url)).filter((file) => /^\d+-.*\.mjs$/.test(file));
  assert.equal(files.length, charts.length);
});

for (const chart of charts) {
  test(`draws ${chart.id} in every view, with numbers only`, async () => {
    const { asked, el } = await draw(chart);
    if (chart.id === 'kpis') {
      assert.match(el.innerHTML, /<dl class="kpis">/);
      return;
    }
    assert.ok(asked.plots.length + asked.empty.length > asked.selects.length, chart.id);
    for (const { figure, compact } of asked.plots) {
      for (const { option, table } of [figure, compact]) {
        assert.ok(option.series, chart.id);
        for (const v of values(option)) {
          assert.ok(Number.isFinite(v), `${chart.id}: ${v}`);
        }
        assert.ok(table.head.length > 1, chart.id);
        for (const row of table.rows) {
          assert.equal(row.length, table.head.length, chart.id);
          assert.ok(row.every((c) => typeof c === 'string'), chart.id);
        }
      }
    }
  });
}

test('shows the headline numbers of the fixture', async () => {
  const { el } = await draw(byId('kpis'));
  const kpis = Object.fromEntries(
    [...el.innerHTML.matchAll(/<dt>([^<]*)<\/dt><dd>([^<]*)<\/dd>/g)].map((m) => [m[1], m[2]]),
  );
  assert.deepEqual(
    {
      commits: kpis['commits, merges left out'],
      authors: kpis.authors,
      releases: kpis.releases,
      settings: kpis['settings, roughly'],
      merged: kpis['merged pull requests'],
      catalog: kpis['catalog items done'],
    },
    { commits: '5', authors: '2', releases: '2', settings: '3', merged: '1', catalog: '2/2' },
  );
  assert.deepEqual(el.attributes, []);
});

test('escapes the titles and paths it puts in tooltips', async () => {
  const lead = (await draw(byId('pr-lead-time'))).asked.plots[0].figure.option;
  const html = lead.tooltip.formatter({ seriesIndex: 0, dataIndex: 0 });
  assert.match(html, /Start &lt;b&gt;the&lt;\/b&gt; core/);
  assert.match(html, /<b>2\.0 h<\/b>/);
  assert.match(lead.tooltip.formatter({ seriesIndex: 1, dataIndex: 0 }), /<b>2\.0 h<\/b> in the week up to/);

  const hotspots = (await draw(byId('hotspots'))).asked.plots[0];
  const lib = hotspots.spec.series[0].points.findIndex((p) => p.name === 'crates/core/src/lib.rs');
  assert.match(
    hotspots.figure.option.tooltip.formatter({ seriesIndex: 0, dataIndex: lib }),
    /<b>crates\/core\/src\/lib\.rs<\/b>.*4 changes · 8 lines/,
  );
});

test('tells the release, dependency and coupling details in their tooltips', async () => {
  const releases = (await draw(byId('releases'))).asked.plots[0].figure.option;
  assert.match(
    releases.tooltip.formatter([{ dataIndex: 1 }]),
    /<b>v0\.2\.0<\/b> <span[^>]*>2026-11-11<\/span>.*1 commits/,
  );

  const deps = (await draw(byId('deps'))).asked.plots[0];
  const log = deps.spec.categories.indexOf('log');
  assert.match(deps.figure.option.tooltip.formatter([{ dataIndex: log }]), /<b>log<\/b>.*Used by sway-things-core/);

  const coupling = (await draw(byId('coupling'))).asked;
  // Only "3 times or more" has a pair in the fixture: the first view (5) and the last two say so instead.
  assert.equal(coupling.plots.length, 1);
  assert.deepEqual(coupling.empty, Array(4).fill('No files changed together this often'));
  const { figure, compact } = coupling.plots[0];
  assert.match(
    figure.option.tooltip.formatter({ dataType: 'edge', data: { source: 'a<', target: 'b', n: 3 } }),
    /<b>a&lt;<\/b>.*b<br><b>3<\/b> commits together/,
  );
  assert.match(
    figure.option.tooltip.formatter({ dataType: 'node', data: { name: 'crates/core/src/lib.rs' } }),
    /1 partners/,
  );
  assert.equal(compact.option.series.data[0].label.show, false);
  assert.deepEqual(figure.table.head, ['file', 'file', 'commits together']);
});

test('stacks the strata with a layer per period or author', async () => {
  const { asked } = await draw(byId('strata'));
  const [byAge] = asked.plots;
  assert.deepEqual(asked.selects[1].options.map(([id]) => id), ['week']);
  // Nov 2 and 3 are in one ISO week, Nov 10 and 12 in the next.
  assert.deepEqual(byAge.spec.layers.map((l) => l.name), ['2026-W45', '2026-W46']);
  // A sample per commit; nothing of the newer week before its lines exist.
  const newer = byAge.spec.layers[1].values;
  assert.equal(newer.length, 5);
  assert.deepEqual([newer[0], newer.at(-1)], [0, 4]);
  // By age, the legend names the two ends of the blend.
  assert.deepEqual(byAge.spec.legend.items.map((i) => i.name), ['oldest, 2026-W45', 'newest, 2026-W46']);
  assert.equal(byAge.spec.legend.toggle, false);
  const tip = byAge.figure.option.tooltip.formatter([{ dataIndex: 4 }]);
  assert.match(tip, /<b>2026-11-12<\/b> <span[^>]*>[0-9a-f]{8}<\/span>/);
  assert.match(tip, /total <b>39<\/b>/);
  // Newest on top, as stacked.
  assert.ok(tip.indexOf('2026-W46') < tip.indexOf('2026-W45'));
  assert.equal(byAge.figure.option.dataZoom.length, 2);

  const byAuthor = asked.plots.at(-1);
  assert.deepEqual(byAuthor.spec.layers.map((l) => l.name), ['Ada', 'Bob']);
  assert.equal(byAuthor.spec.legend, undefined);
  assert.equal(asked.selects[1].disabled, true);
});

test('groups the authors past the seventh as other, and flows a long tooltip into columns', async () => {
  const authors = Array.from({ length: 9 }, (_, i) => `Author ${i}`);
  // Ten days a week and a day apart: ten weeks over three months.
  const days = Array.from({ length: 10 }, (_, i) => new Date(Date.UTC(2026, 0, 5 + 8 * i)).toISOString().slice(0, 10));
  const sample = (t) => ({
    h: 'abcdef12',
    t,
    d: days.map((_, i) => [i, 10 + i]),
    a: authors.map((_, i) => [i, 100 - i]),
  });
  const saved = data.strata;
  data.strata = { days, authors, samples: [sample('2026-03-20T10:00:00Z'), sample('2026-03-21T10:00:00Z')] };
  try {
    const { asked } = await draw(byId('strata'));
    const [byAge] = asked.plots;
    assert.deepEqual(asked.selects[1].options.map(([id]) => id), ['week', 'month']);
    // Ten weeks: in order, newest first, in one column.
    const tip = byAge.figure.option.tooltip.formatter([{ dataIndex: 0 }]);
    const weeks = [...tip.matchAll(/2026-W\d\d/g)].map((m) => m[0]);
    assert.equal(weeks.length, 10);
    assert.deepEqual(weeks, [...weeks].sort().reverse());
    assert.match(tip, /repeat\(10,auto\)/);
    const byAuthor = asked.plots.find((p) => p.spec.layers.some((l) => l.name === 'other'));
    assert.deepEqual(byAuthor.spec.layers.map((l) => l.name), [...authors.slice(0, 7), 'other']);
    // Authors 7 and 8 have 93 and 92 lines.
    assert.equal(byAuthor.spec.layers.at(-1).values.at(-1), 185);
  } finally {
    data.strata = saved;
  }
});

test('draws the coverage of each weekly run, a run with a failing test hollow', async () => {
  const { asked } = await draw(byId('coverage-trend'));
  const [lines, , share] = asked.plots;
  assert.deepEqual(lines.spec.layers.map((l) => [l.name, l.values]), [['run', [120, 170]], ['missed', [60, 60]]]);
  assert.deepEqual([lines.spec.hollow(0), lines.spec.hollow(1)], [false, true]);
  assert.equal(lines.figure.option.series[0].data[1].itemStyle.color, COLORS.SURFACE);
  assert.equal(lines.spec.note, '73.9 % of 230 lines in the latest run');
  // A tick per run.
  assert.equal(lines.figure.option.xAxis.axisLabel.customValues.length, 2);
  const tip = lines.figure.option.tooltip.formatter([{ dataIndex: 1 }]);
  assert.match(tip, /^<div[^>]*><b>2026-11-15<\/b> <span[^>]*>cccccccc<\/span>/);
  assert.match(tip, /lines<b[^>]*>73\.9 % · 170 of 230<\/b>/);
  assert.match(tip, /A test failed/);

  assert.deepEqual(share.spec.series.map((s) => s.name), ['lines', 'functions', 'regions']);
  assert.deepEqual(share.spec.series[0].points.map((p) => p[1].toFixed(1)), ['66.7', '73.9']);
  // Scaled to the shares, 66.7 to 73.9 % and the like, with room around them.
  assert.deepEqual([share.figure.option.yAxis.min, share.figure.option.yAxis.max], [50, 90]);
  assert.equal(share.figure.option.series[0].endLabel.formatter({ value: ['x', 73.91] }), '73.9 %');
});

test('sums the coverage per crate and per module', async () => {
  assert.deepEqual(
    ['core/src/lib.rs', 'core/src/registry/mouse.rs', 'gui/src/app.rs'].map((
      p,
    ) => [areaOf(p, 'crates'), areaOf(p, 'core')]),
    [
      ['core', 'lib'],
      ['core', 'registry'],
      ['gui', null],
    ],
  );
  const { asked } = await draw(byId('coverage-areas'));
  // The first view, then every view again.
  const [crates, , core] = asked.plots;
  // The largest first.
  assert.deepEqual(crates.spec.categories, ['core', 'gui', 'cli']);
  assert.deepEqual(crates.spec.series.map((s) => s.values), [
    [110, 30, 30],
    [30, 30, 0],
  ]);
  assert.match(
    crates.figure.option.tooltip.formatter([{ dataIndex: 0 }]),
    /<b>core<\/b>.*78\.6 % of 140 lines run · 2 files/,
  );
  assert.deepEqual(core.spec.categories, ['lib', 'registry']);
});

test('lists the files with the most lines missed, or the lowest share of the large ones', async () => {
  const { asked } = await draw(byId('coverage-files'));
  const [missed] = asked.plots;
  assert.deepEqual(missed.spec.categories, ['gui/src/app.rs', 'core/src/registry/mouse.rs', 'core/src/lib.rs']);
  assert.match(
    missed.figure.option.tooltip.formatter([{ dataIndex: 0 }]),
    /gui\/src\/app\.rs<\/b>.*50\.0 % of 60 lines run<br>3 of 6 functions/,
  );
  // No file of the fixture has 100 lines and misses some, but core/src/lib.rs.
  assert.deepEqual(asked.plots[2].spec.categories, ['core/src/lib.rs']);
});

test('stacks the mutants of each weekly run and tells the parts that were left out', async () => {
  const { asked } = await draw(byId('mutants'));
  const [slice, , changed] = asked.plots;
  assert.deepEqual(slice.spec.categories, ['2026-11-08', '2026-11-15']);
  assert.deepEqual(slice.spec.series.map((s) => s.values), [
    [15, 7],
    [3, 3],
    [1, 0],
    [1, 0],
  ]);
  assert.equal(slice.spec.note, '70 % caught in the latest run');
  assert.match(
    slice.figure.option.tooltip.formatter([{ dataIndex: 0 }]),
    /slice 1 of 12<br>2 of 4 parts tested<br><b>79 %<\/b> caught/,
  );
  assert.deepEqual(changed.spec.categories, ['2026-11-08']);
  assert.doesNotMatch(changed.figure.option.tooltip.formatter([{ dataIndex: 0 }]), /parts tested/);
});

test('sums the smallest modules in one bar past the 24 largest', async () => {
  const saved = data.quality;
  data.quality = {
    runs: saved.runs,
    files: Array.from({ length: 30 }, (_, i) => ({
      path: `core/src/m${i}.rs`,
      lines: [100 + i, i],
      functions: [1, 0],
    })),
  };
  try {
    const core = (await draw(byId('coverage-areas'))).asked.plots[2].spec;
    assert.equal(core.categories.length, 25);
    assert.deepEqual([core.categories[0], core.categories.at(-1)], ['m29', '6 others']);
    // m0 to m5: 615 lines, 15 missed.
    assert.deepEqual([core.series[0].values.at(-1), core.series[1].values.at(-1)], [600, 15]);
  } finally {
    data.quality = saved;
  }
});
