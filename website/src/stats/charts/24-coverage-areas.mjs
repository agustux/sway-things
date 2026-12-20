// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

const MAX_AREAS = 24;

const VIEWS = [
  ['crates', 'Crates'],
  ['core', 'Core modules'],
  ['gui', 'GUI modules'],
];

/** The area a file of the coverage report (a path below crates/) counts to in a view, or null when it is outside. */
export function areaOf(path, view) {
  const parts = path.split('/');
  if (view === 'crates') {
    return parts[0];
  }
  if (parts[0] !== view || parts[1] !== 'src') {
    return null;
  }
  return parts.length > 3 ? parts[2] : parts[2].replace(/\.rs$/, '');
}

export default {
  id: 'coverage-areas',
  section: 'test-quality',
  height: 620,
  title: 'Coverage by Area',
  description: 'The lines the tests run and miss per crate or module, from the latest weekly test quality run',
  data: ['quality'],
  render({ plot, data, util: U, select, empty }) {
    const files = data.quality.files;
    if (!files.length) {
      empty('No weekly run has measured the coverage yet');
      return;
    }
    const draw = (view) => {
      const areas = new Map();
      for (const f of files) {
        const area = areaOf(f.path, view);
        if (area === null) {
          continue;
        }
        const a = areas.get(area) ?? { name: area, lines: 0, missed: 0, files: 0 };
        a.lines += f.lines[0];
        a.missed += f.lines[1];
        a.files += 1;
        areas.set(area, a);
      }
      // The largest first; past MAX_AREAS, the smallest are summed in one bar.
      const rows = [...areas.values()].sort((a, b) => b.lines - a.lines);
      const rest = rows.splice(MAX_AREAS);
      if (rest.length) {
        rows.push({
          name: `${rest.length} others`,
          lines: rest.reduce((n, a) => n + a.lines, 0),
          missed: rest.reduce((n, a) => n + a.missed, 0),
          files: rest.reduce((n, a) => n + a.files, 0),
        });
      }
      plot(bars, {
        categories: rows.map((a) => a.name),
        horizontal: true,
        head: view === 'crates' ? 'crate' : 'module',
        series: [
          { name: 'run', color: U.SERIES[0], values: rows.map((a) => a.lines - a.missed) },
          { name: 'missed', color: U.SERIES[1], values: rows.map((a) => a.missed) },
        ],
        tooltip: (i) => {
          const a = rows[i];
          const run = a.lines ? ((100 * (a.lines - a.missed)) / a.lines).toFixed(1) : '0.0';
          return { lines: [`${run} % of ${U.fmt(a.lines)} lines run · ${a.files} files`] };
        },
      });
    };
    select(VIEWS, draw);
    draw('crates');
  },
};
