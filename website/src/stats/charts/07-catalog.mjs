// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

export default {
  id: 'catalog',
  section: 'project',
  height: 640,
  title: 'Feature Catalog per Page',
  description:
    'The items of the Feature Catalog per page, by status. “Effort” shows how hard the done and open items are.',
  data: ['catalog'],
  render({ plot, select, data, util: U }) {
    const pages = [...new Set(data.catalog.map((i) => i.page))];
    const draw = (mode) => {
      const keys = mode === 'status' ? ['done', 'open', 'maybe', 'discarded'] : ['easy', 'medium', 'hard', 'unknown'];
      const colors = mode === 'status'
        ? [U.SERIES[0], U.SERIES[1], U.SERIES[6], U.OTHER]
        : [U.SERIES[2], U.SERIES[3], U.SERIES[7], U.OTHER];
      const items = mode === 'status'
        ? data.catalog
        : data.catalog.filter((i) => i.status === 'done' || i.status === 'open');
      plot(bars, {
        categories: pages,
        horizontal: true,
        head: 'page',
        series: keys.map((k, i) => ({
          name: k,
          color: colors[i],
          values: pages.map((p) => items.filter((it) => it.page === p && it[mode] === k).length),
        })),
      });
    };
    select([['status', 'Status'], ['effort', 'Effort']], draw);
    draw('status');
  },
};
