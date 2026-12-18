// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

const VIEWS = [
  ['slice', 'Weekly slice'],
  ['changed', 'Changed lines'],
];

/** The share of the mutants that build which a test caught: a timeout counts as not caught. */
export const score = (m) => {
  const viable = m.caught + m.missed + m.timeout;
  return viable ? (100 * m.caught) / viable : 0;
};

export default {
  id: 'mutants',
  section: 'test-quality',
  height: 380,
  title: 'Mutation Testing',
  description:
    'Whether a test fails on the small changes cargo-mutants makes to the core. Each week tests one of twelve slices and the lines changed that week',
  data: ['quality'],
  render({ plot, data, util: U, select, empty }) {
    const outcomes = [
      ['caught', U.SERIES[0]],
      ['missed', U.SERIES[1]],
      ['timeout', U.SERIES[3]],
      ['unviable', U.OTHER],
    ];
    const draw = (kind) => {
      const runs = data.quality.runs.filter((r) => r.mutants?.[kind]);
      if (!runs.length) {
        empty('No weekly run has tested mutants yet');
        return;
      }
      plot(bars, {
        categories: runs.map((r) => r.date.slice(0, 10)),
        head: 'run',
        note: `${score(runs.at(-1).mutants[kind]).toFixed(0)} % caught in the latest run`,
        series: outcomes.map(([o, color]) => ({ name: o, color, values: runs.map((r) => r.mutants[kind][o]) })),
        tooltip: (i) => {
          const m = runs[i].mutants[kind];
          const parts = m.done < m.parts ? [`${m.done} of ${m.parts} parts tested`] : [];
          return {
            sub: runs[i].sha,
            lines: [U.esc(m.name), ...parts, `<b>${score(m).toFixed(0)} %</b> caught`],
          };
        },
      });
    };
    select(VIEWS, draw);
    draw('slice');
  },
};
