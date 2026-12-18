// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

export default {
  id: 'scopes',
  section: 'activity',
  height: 520,
  title: 'Most Worked-On Scopes',
  description: 'Commits per Conventional Commits scope, the top 30. A scope is a page or an area.',
  data: ['commits'],
  render({ plot, select, data, util: U }) {
    const draw = (type) => {
      const list = data.commits.filter((c) => c.scope && (type === 'all' || c.type === type));
      const rows = [...U.countBy(list, 'scope')].sort((a, b) => b[1] - a[1]).slice(0, 30);
      plot(bars, {
        categories: rows.map((r) => r[0]),
        horizontal: true,
        labels: true,
        head: 'scope',
        series: [{ name: 'commits', color: U.SERIES[0], values: rows.map((r) => r[1]) }],
      });
    };
    select(
      [
        ['all', 'All types'],
        ['feat', 'feat'],
        ['fix', 'fix'],
        ['docs', 'docs'],
        ['refactor', 'refactor'],
        ['test', 'test'],
      ],
      draw,
    );
    draw('all');
  },
};
