// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

const EDGES = [0, 10, 25, 50, 100, 200, 350, 500, 750, 1000, 2000, 5000, Infinity];

export default {
  id: 'commit-size',
  section: 'activity',
  height: 360,
  title: 'Commit Size',
  description:
    'Commits by lines added and deleted, generated files left out. Orange bins are past the 500 lines where CONTRIBUTING asks to split a commit.',
  data: ['commits'],
  render({ plot, data, util: U }) {
    const label = (i) => (EDGES[i + 1] === Infinity ? `${EDGES[i]}+` : `${EDGES[i]}–${EDGES[i + 1] - 1}`);
    // On the axis, a bin by where it starts.
    const short = (i) =>
      `${EDGES[i] >= 1000 ? `${EDGES[i] / 1000}k` : EDGES[i]}${EDGES[i + 1] === Infinity ? '+' : ''}`;
    const sizes = data.commits.map((c) => c.addSrc + c.delSrc);
    const bins = EDGES.slice(0, -1).map((_, i) => sizes.filter((s) => s >= EDGES[i] && s < EDGES[i + 1]).length);
    const over = sizes.filter((s) => s > 500).length;
    plot(bars, {
      categories: bins.map((_, i) => short(i)),
      labels: true,
      tooltip: (i) => ({ title: `${label(i)} lines` }),
      table: { head: ['lines', 'commits'], rows: bins.map((n, i) => [label(i), String(n)]) },
      note: `Median ${U.median(sizes)} lines · ${over} commits over 500 (${(100 * over / sizes.length).toFixed(1)} %)`,
      series: [{
        name: 'commits',
        color: U.SERIES[0],
        colors: bins.map((_, i) => (EDGES[i] >= 500 ? U.SERIES[1] : U.SERIES[0])),
        values: bins,
      }],
    });
  },
};
