// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { areas } from '../kinds/areas.mjs';
import { lines } from '../kinds/lines.mjs';

const MEASURES = [
  ['lines', 'lines'],
  ['functions', 'functions'],
  ['regions', 'regions'],
  ['branches', 'branches'],
];

const VIEWS = [
  ['lines', 'Lines'],
  ['share', 'Share'],
];

const share = ([total, missed]) => (total ? (100 * (total - missed)) / total : null);

export default {
  id: 'coverage-trend',
  section: 'test-quality',
  height: 340,
  title: 'Coverage over Time',
  description:
    'The lines of Rust code the tests run and miss, measured by the weekly test quality run with cargo llvm-cov',
  data: ['quality'],
  render({ plot, data, util: U, empty, select }) {
    const runs = data.quality.runs.filter((r) => r.coverage);
    if (!runs.length) {
      empty('No weekly run has measured the coverage yet');
      return;
    }
    // Branches count only once the compiler measures them.
    const measures = MEASURES.filter(([key]) => runs.some((r) => r.coverage[key][0] > 0));
    const last = runs.at(-1).coverage;
    const tooltip = (j) => {
      const r = runs[j];
      return {
        title: r.date.slice(0, 10),
        sub: r.sha,
        rows: measures.map(([key, label], i) => {
          const [total, missed] = r.coverage[key];
          return {
            name: label,
            color: U.SERIES[i],
            value: `${share(r.coverage[key]).toFixed(1)} % · ${U.fmt(total - missed)} of ${U.fmt(total)}`,
          };
        }),
        lines: r.coverage.failed ? ['A test failed, so this misses what it would have run'] : [],
      };
    };
    // A tick per run.
    const ticks = runs.map((r) => r.date);
    const xAxis = {
      axisLabel: { customValues: ticks, formatter: '{MMM} {d}', hideOverlap: true },
      axisTick: { show: true, customValues: ticks },
    };
    // A run with a failing test is drawn hollow.
    const hollow = (j) => Boolean(runs[j].coverage.failed);
    const views = {
      lines: () =>
        plot(areas, {
          x: runs.map((r) => r.date),
          step: false,
          points: true,
          hollow,
          xAxis,
          note: `${share(last.lines).toFixed(1)} % of ${U.fmt(last.lines[0])} lines in the latest run`,
          layers: [
            { name: 'run', color: U.SERIES[0], values: runs.map((r) => r.coverage.lines[0] - r.coverage.lines[1]) },
            { name: 'missed', color: U.SERIES[1], values: runs.map((r) => r.coverage.lines[1]) },
          ],
          tooltip,
        }),
      share: () => {
        const values = runs.flatMap((r) => measures.map(([key]) => share(r.coverage[key])));
        plot(lines, {
          format: (v) => `${v.toFixed(1)} %`,
          endLabels: true,
          xAxis,
          // Scaled to the measured shares, with room around them: a week's change shows.
          axis: {
            min: Math.max(0, Math.floor(Math.min(...values) / 10) * 10 - 10),
            max: Math.min(100, Math.ceil(Math.max(...values) / 10) * 10 + 10),
            format: '{value} %',
          },
          series: measures.map(([key, label], i) => ({
            name: label,
            color: U.SERIES[i],
            dots: true,
            hollow,
            points: runs.map((r) => [r.date, share(r.coverage[key])]),
          })),
          tooltip,
        });
      },
    };
    select(VIEWS, (view) => views[view]());
    views.lines();
  },
};
