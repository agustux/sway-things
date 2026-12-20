// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { areas } from '../kinds/areas.mjs';

export default {
  id: 'catalog-burnup',
  section: 'project',
  height: 360,
  title: 'Feature Catalog Burn-Up',
  description: 'The items of the Feature Catalog by status, at the end of each day on main',
  data: ['history'],
  async render({ plot, data, util: U }) {
    const keys = [['done', U.SERIES[0]], ['open', U.SERIES[1]], ['maybe', U.SERIES[6]], ['discarded', U.OTHER]];
    plot(areas, {
      x: data.history.map((h) => h.date),
      layers: keys.map(([name, color]) => ({ name, color, values: data.history.map((h) => h.catalog[name] ?? 0) })),
      releases: await U.releaseLines(),
    });
  },
};
