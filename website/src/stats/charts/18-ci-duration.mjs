// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { lines } from '../kinds/lines.mjs';

const WORKFLOWS = 7;

export default {
  id: 'ci-duration',
  section: 'quality',
  height: 380,
  wide: true,
  title: 'CI Duration per Workflow',
  description:
    'The daily median wall time of the successful runs of the 7 workflows that ran most, from the last 1500 runs',
  data: ['github'],
  render({ plot, data, util: U }) {
    const runs = data.github.runs.filter((r) => r.conclusion === 'success' && r.startedAt && r.updatedAt);
    const names = [...U.countBy(runs, 'workflowName')]
      .sort((a, b) => b[1] - a[1])
      .slice(0, WORKFLOWS)
      .map((e) => e[0]);
    plot(lines, {
      format: (v) => `${v.toFixed(1)} min`,
      axis: { name: 'minutes' },
      grid: { top: 28 },
      series: names.map((name, i) => {
        const days = new Map();
        for (const r of runs.filter((r) => r.workflowName === name)) {
          const d = r.startedAt.slice(0, 10);
          days.set(d, [...(days.get(d) ?? []), (new Date(r.updatedAt) - new Date(r.startedAt)) / 6e4]);
        }
        return {
          name,
          color: U.SERIES[i],
          dots: true,
          points: [...days].sort((a, b) => a[0].localeCompare(b[0])).map(([d, xs]) => [d, U.median(xs)]),
        };
      }),
    });
  },
};
