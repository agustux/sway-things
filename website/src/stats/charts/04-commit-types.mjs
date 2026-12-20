// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

const ORDER = ['feat', 'fix', 'docs', 'refactor', 'test', 'ci', 'build', 'perf'];

export default {
  id: 'commit-types',
  section: 'activity',
  height: 360,
  title: 'Commit Types per Week',
  description: 'The Conventional Commits type of every commit that isn’t a merge, stacked per ISO week',
  data: ['commits'],
  render({ plot, select, data, util: U }) {
    const typeOf = (c) => (ORDER.includes(c.type) ? c.type : 'other');
    const byWeek = new Map();
    for (const c of data.commits) {
      const w = U.week(c.t);
      byWeek.set(w, [...(byWeek.get(w) ?? []), c]);
    }
    const weeks = [...byWeek.keys()].sort();
    const draw = (mode) => {
      const share = mode === 'share';
      plot(bars, {
        categories: weeks,
        head: 'week',
        format: share ? (v) => `${v.toFixed(1)} %` : U.fmt,
        axis: share ? { max: 100, format: '{value} %' } : undefined,
        series: [...ORDER, 'other'].map((type, i) => ({
          name: type,
          color: U.SERIES[i] ?? U.OTHER,
          values: weeks.map((w) => {
            const inWeek = byWeek.get(w);
            const n = inWeek.filter((c) => typeOf(c) === type).length;
            return share ? (100 * n) / inWeek.length : n;
          }),
        })),
      });
    };
    select([['count', 'Count'], ['share', 'Share']], draw);
    draw('count');
  },
};
