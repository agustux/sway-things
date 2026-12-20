// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

export default {
  id: 'prs-per-week',
  section: 'quality',
  height: 340,
  title: 'Pull Requests per Week',
  description: 'Pull requests merged and issues closed per ISO week',
  data: ['github'],
  render({ plot, data, util: U }) {
    const merged = U.countBy(data.github.prs.filter((p) => p.mergedAt), (p) => U.week(p.mergedAt));
    const closed = U.countBy(data.github.issues.filter((i) => i.closedAt), (i) => U.week(i.closedAt));
    const weeks = [...new Set([...merged.keys(), ...closed.keys()])].sort();
    plot(bars, {
      categories: weeks,
      stacked: false,
      labels: true,
      head: 'week',
      series: [
        { name: 'pull requests merged', color: U.SERIES[0], values: weeks.map((w) => merged.get(w) ?? 0) },
        { name: 'issues closed', color: U.SERIES[1], values: weeks.map((w) => closed.get(w) ?? 0) },
      ],
    });
  },
};
