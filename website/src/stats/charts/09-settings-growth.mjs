// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { lines } from '../kinds/lines.mjs';

export default {
  id: 'settings-growth',
  section: 'project',
  height: 360,
  title: 'Settings over Time',
  description:
    'Calls of the Setting constructors in the registry per day. Helpers make one call for several settings, so this is a rough count.',
  data: ['history'],
  async render({ plot, data, util: U }) {
    plot(lines, {
      series: [{
        name: 'constructor calls',
        color: U.SERIES[0],
        step: true,
        fill: true,
        points: data.history.map((h) => [h.date, h.settings]),
      }],
      releases: await U.releaseLines(),
    });
  },
};
