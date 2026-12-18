// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

const COUNT = 20;
const MIN_LINES = 100;

const VIEWS = [
  ['missed', 'Most missed'],
  ['share', 'Lowest share'],
];

export default {
  id: 'coverage-files',
  section: 'test-quality',
  height: 560,
  title: 'Least Covered Files',
  description:
    `The ${COUNT} files whose lines the tests run least, from the latest weekly test quality run. “Lowest share” counts files of ${MIN_LINES} lines or more.`,
  data: ['quality'],
  render({ plot, data, util: U, select, empty }) {
    const share = (f) => (f.lines[0] - f.lines[1]) / f.lines[0];
    const ranked = {
      missed: () => data.quality.files.filter((f) => f.lines[1] > 0).sort((a, b) => b.lines[1] - a.lines[1]),
      share: () =>
        data.quality.files
          .filter((f) => f.lines[0] >= MIN_LINES && f.lines[1] > 0)
          .sort((a, b) => share(a) - share(b) || b.lines[1] - a.lines[1]),
    };
    const draw = (view) => {
      const rows = ranked[view]().slice(0, COUNT);
      if (!rows.length) {
        empty('No file misses lines');
        return;
      }
      plot(bars, {
        categories: rows.map((f) => f.path),
        horizontal: true,
        head: 'file',
        series: [
          { name: 'run', color: U.SERIES[0], values: rows.map((f) => f.lines[0] - f.lines[1]) },
          { name: 'missed', color: U.SERIES[1], values: rows.map((f) => f.lines[1]) },
        ],
        tooltip: (i) => {
          const f = rows[i];
          const [functions, missedFunctions] = f.functions;
          return {
            lines: [
              `${(100 * share(f)).toFixed(1)} % of ${U.fmt(f.lines[0])} lines run`,
              `${missedFunctions} of ${functions} functions never run`,
            ],
          };
        },
      });
    };
    select(VIEWS, draw);
    draw('missed');
  },
};
