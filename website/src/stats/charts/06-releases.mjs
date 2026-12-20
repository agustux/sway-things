// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

const METRICS = [
  ['commits', 'Commits', 'commits'],
  ['add', 'Lines added', 'lines added'],
  ['del', 'Lines deleted', 'lines deleted'],
  ['days', 'Days between', 'days between'],
];

export default {
  id: 'releases',
  section: 'activity',
  height: 360,
  title: 'Releases',
  description: 'Per release, the commits and lines since the one before, generated files left out, or the days between',
  data: ['releases'],
  render({ plot, select, data, util: U }) {
    const rel = data.releases;
    const gap = rel.map((r, i) => (i ? (new Date(r.date) - new Date(rel[i - 1].date)) / 864e5 : 0));
    const draw = (metric) => {
      const [, , name] = METRICS.find(([id]) => id === metric);
      plot(bars, {
        categories: rel.map((r) => r.tag),
        labels: true,
        head: 'release',
        series: [{
          name,
          color: U.SERIES[0],
          values: metric === 'days' ? gap : rel.map((r) => r[metric]),
        }],
        tooltip: (i) => ({
          sub: rel[i].date.slice(0, 10),
          rows: [],
          lines: [
            `${rel[i].commits} commits`,
            `+${rel[i].add} −${rel[i].del} lines`,
            `${gap[i].toFixed(1)} days after the one before`,
          ],
        }),
      });
    };
    select(METRICS.map(([id, label]) => [id, label]), draw);
    draw('commits');
  },
};
