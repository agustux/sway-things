// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { lines } from '../kinds/lines.mjs';

export default {
  id: 'deps-growth',
  section: 'codebase',
  height: 320,
  title: 'Crates in Cargo.lock',
  description: 'The packages in the root Cargo.lock per day, the workspace’s own crates included',
  data: ['history'],
  async render({ plot, data, util: U }) {
    plot(lines, {
      series: [{
        name: 'crates',
        color: U.SERIES[3],
        step: true,
        fill: true,
        points: data.history.filter((h) => h.packages).map((h) => [h.date, h.packages]),
      }],
      releases: await U.releaseLines(),
    });
  },
};
