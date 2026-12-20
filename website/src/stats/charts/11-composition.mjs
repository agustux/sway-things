// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { areas } from '../kinds/areas.mjs';

export default {
  id: 'composition',
  section: 'codebase',
  height: 400,
  wide: true,
  title: 'Code, Tests and Docs over Time',
  description:
    'The lines of every tracked file at the end of each day on main, by kind. Generated files are lock files, the translation template, man pages and fixtures.',
  data: ['history'],
  async render({ plot, select, data, util: U }) {
    const keys = [
      ['code', U.SERIES[0]],
      ['tests', U.SERIES[2]],
      ['docs', U.SERIES[1]],
      ['tooling', U.SERIES[3]],
      ['other', U.SERIES[6]],
      ['generated', U.OTHER],
    ];
    const releases = await U.releaseLines();
    const draw = (mode) =>
      plot(areas, {
        x: data.history.map((h) => h.date),
        layers: keys.map(([name, color]) => ({ name, color, values: data.history.map((h) => h.lines[name] ?? 0) })),
        share: mode === 'share',
        releases,
      });
    select([['abs', 'Lines'], ['share', 'Share']], draw);
    draw('abs');
  },
};
