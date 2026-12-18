// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { lines } from '../kinds/lines.mjs';

export default {
  id: 'tests',
  section: 'test-quality',
  height: 340,
  title: 'Tests over Time',
  description: 'The #[test] attributes in the tracked Rust files per day',
  data: ['history'],
  async render({ plot, data, util: U }) {
    plot(lines, {
      series: [{
        name: 'tests',
        color: U.SERIES[2],
        step: true,
        fill: true,
        points: data.history.map((h) => [h.date, h.tests]),
      }],
      releases: await U.releaseLines(),
    });
  },
};
