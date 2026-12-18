// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { scatter } from '../kinds/scatter.mjs';

const hours = (h) => (h < 1 ? `${Math.round(h * 60)} min` : `${h.toFixed(1)} h`);

export default {
  id: 'pr-lead-time',
  section: 'quality',
  height: 380,
  title: 'Pull Request Lead Time',
  description: 'Hours from opening to merge for every merged pull request on a log scale, with the weekly median',
  data: ['github'],
  render({ plot, data, util: U }) {
    const prs = data.github.prs
      .filter((p) => p.mergedAt)
      .map((p) => ({ ...p, h: (new Date(p.mergedAt) - new Date(p.createdAt)) / 36e5 }));
    const byWeek = new Map();
    for (const p of prs) {
      const w = U.week(p.mergedAt);
      byWeek.set(w, [...(byWeek.get(w) ?? []), p]);
    }
    const medians = [...byWeek.values()]
      .map((ps) => [ps.reduce((last, p) => (p.mergedAt > last ? p.mergedAt : last), ''), U.median(ps.map((p) => p.h))])
      .sort((a, b) => a[0].localeCompare(b[0]));
    plot(scatter, {
      note: `Median ${hours(U.median(prs.map((p) => p.h)))} over ${prs.length} pull requests`,
      xAxis: { type: 'time' },
      yAxis: {
        type: 'log',
        min: 0.01,
        format: (v) => (v < 1 ? `${Math.round(v * 60)}m` : `${v}h`),
      },
      series: [
        {
          name: 'pull request',
          color: U.SERIES[0],
          points: prs.map((p) => ({ name: `#${p.number} ${p.title}`, x: p.mergedAt, y: Math.max(p.h, 0.01), p })),
        },
        {
          name: 'weekly median',
          color: U.SERIES[1],
          line: true,
          points: medians.map(([t, h]) => ({ x: t, y: Math.max(h, 0.01), h })),
        },
      ],
      tooltip: (point, s) =>
        point.p
          ? {
            title: `#${point.p.number} ${point.p.title}`,
            lines: [`<b>${hours(point.p.h)}</b> · +${point.p.additions} −${point.p.deletions}`],
          }
          : { title: s.name, lines: [`<b>${hours(point.h)}</b> in the week up to ${point.x.slice(0, 10)}`] },
      table: {
        head: ['pull request', 'merged', 'hours'],
        rows: prs.map((p) => [`#${p.number} ${p.title}`, p.mergedAt.slice(0, 10), p.h]),
      },
    });
  },
};
