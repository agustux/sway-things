// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { scatter } from '../kinds/scatter.mjs';

// The files most likely worth a look are named.
const NAMED = 12;

export default {
  id: 'hotspots',
  section: 'codebase',
  height: 480,
  wide: true,
  title: 'Hotspots',
  description:
    'Every file that still exists, by how often it changed and how big it is today. Big files that change often sit top right. The size of a dot is the lines changed in total.',
  data: ['churn'],
  render({ plot, select, data, util: U }) {
    const all = data.churn.files.filter((f) => f.lines > 0);
    const draw = (filter) => {
      const files = all.filter((f) =>
        filter === 'all' || (filter === 'rs' ? f.path.endsWith('.rs') : f.path.endsWith('.md'))
      );
      const maxChurn = Math.max(...files.map((f) => f.churn));
      const score = (f) => Math.log(f.changes) * Math.log(f.lines);
      const top = new Set([...files].sort((a, b) => score(b) - score(a)).slice(0, NAMED).map((f) => f.path));
      plot(scatter, {
        xAxis: { type: 'log', name: 'changes', middle: true, min: 1 },
        yAxis: { type: 'log', name: 'lines', min: 1 },
        grid: { bottom: 32 },
        legend: {
          toggle: false,
          items: [{ name: 'file', color: U.SERIES[0] }, { name: `top ${NAMED}`, color: U.SERIES[1] }],
        },
        series: [{
          name: 'files',
          color: U.SERIES[0],
          points: files.map((f) => ({
            name: f.path,
            x: f.changes,
            y: f.lines,
            f,
            size: 5 + 30 * Math.sqrt(f.churn / maxChurn),
            color: top.has(f.path) ? U.SERIES[1] : undefined,
            label: top.has(f.path) ? f.path.split('/').slice(-2).join('/') : undefined,
          })),
        }],
        tooltip: ({ f }) => ({
          title: f.path,
          lines: [`${f.changes} changes · ${f.lines} lines`, `${f.churn} lines changed · ${f.authors} authors`],
        }),
        table: {
          head: ['file', 'changes', 'lines', 'lines changed', 'authors'],
          rows: files.map((f) => [f.path, f.changes, f.lines, f.churn, f.authors]),
        },
      });
    };
    select([['all', 'All'], ['rs', 'Rust'], ['md', 'Markdown']], draw);
    draw('all');
  },
};
