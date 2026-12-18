// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { lines } from '../kinds/lines.mjs';

export default {
  id: 'strings',
  section: 'project',
  height: 320,
  title: 'Translatable Strings',
  description: 'The msgid entries in po/sway-things.pot per day, so how much text the app shows',
  data: ['history'],
  async render({ plot, data, util: U }) {
    plot(lines, {
      series: [{
        name: 'strings',
        color: U.SERIES[4],
        step: true,
        fill: true,
        points: data.history.map((h) => [h.date, h.msgids]),
      }],
      releases: await U.releaseLines(),
    });
  },
};
