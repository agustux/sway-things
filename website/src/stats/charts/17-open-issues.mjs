// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { lines } from '../kinds/lines.mjs';

export default {
  id: 'open-issues',
  section: 'quality',
  height: 340,
  title: 'Open Issues over Time',
  description: 'Issues opened and closed in total, and the gap between them, which is the issues open at that time',
  data: ['github'],
  async render({ plot, data, util: U }) {
    const events = [];
    for (const i of data.github.issues) {
      events.push([i.createdAt, 1, 0]);
      if (i.closedAt) {
        events.push([i.closedAt, 0, 1]);
      }
    }
    events.sort((a, b) => a[0].localeCompare(b[0]));
    let o = 0;
    let c = 0;
    const opened = [];
    const closed = [];
    const open = [];
    for (const [t, a, b] of events) {
      o += a;
      c += b;
      opened.push([t, o]);
      closed.push([t, c]);
      open.push([t, o - c]);
    }
    plot(lines, {
      head: 'time',
      series: [
        { name: 'opened', color: U.SERIES[1], step: true, points: opened },
        { name: 'closed', color: U.SERIES[0], step: true, points: closed },
        { name: 'open', color: U.SERIES[2], step: true, fill: true, points: open },
      ],
      releases: await U.releaseLines(),
    });
  },
};
