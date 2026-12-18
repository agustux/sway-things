// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { tip } from '../kinds/frame.mjs';

const AREAS = 7;

/** The files as a circle, linked where they change together: a kind of its own, for this chart only. */
export function circle(U, { files, links, cats, cat, degree }, hidden, { compact = false } = {}) {
  const maxN = Math.max(...links.map((l) => l.n));
  return {
    option: {
      tooltip: {
        confine: true,
        padding: [8, 10],
        formatter: (p) =>
          p.dataType === 'edge'
            ? tip(U, { title: p.data.source, lines: [U.esc(p.data.target), `<b>${p.data.n}</b> commits together`] })
            : tip(U, { title: p.data.name, lines: [`${degree.get(p.data.name)} partners`] }),
      },
      series: {
        type: 'graph',
        layout: 'circular',
        circular: { rotateLabel: true },
        // The names stand around the circle; a compact plot shows them only on the file pointed at.
        top: compact ? 16 : 60,
        bottom: compact ? 16 : 60,
        left: compact ? 16 : 160,
        right: compact ? 16 : 160,
        categories: cats.map((c, i) => ({ name: c, itemStyle: { color: i < AREAS ? U.SERIES[i] : U.OTHER } })),
        data: files.map((f) => ({
          name: f,
          category: cat(f),
          symbolSize: 4 + 2 * Math.sqrt(degree.get(f)),
          label: { show: !compact, formatter: f.split('/').pop(), color: U.TEXT2, fontSize: 10 },
        })),
        links: links.map((l) => ({
          source: l.a,
          target: l.b,
          n: l.n,
          lineStyle: { width: 0.5 + (4 * l.n) / maxN, opacity: 0.25 + (0.5 * l.n) / maxN, curveness: 0.3 },
        })),
        lineStyle: { color: 'source' },
        emphasis: { focus: 'adjacency', lineStyle: { opacity: 1 }, label: { show: true } },
      },
    },
    table: {
      head: ['file', 'file', 'commits together'],
      rows: links.map((l) => [l.a, l.b, String(l.n)]),
    },
    legend: {
      toggle: false,
      items: cats.map((c, i) => ({ name: c, color: i < AREAS ? U.SERIES[i] : U.OTHER })),
    },
  };
}

export default {
  id: 'coupling',
  section: 'codebase',
  height: 640,
  wide: true,
  title: 'Change Coupling',
  description:
    'Files that change in the same commits, from commits of up to 25 files. A thicker link means they changed together more often. Point at a file to see its partners.',
  data: ['churn'],
  render({ plot, select, empty, data, util: U }) {
    const areaOf = (p) => (p.startsWith('crates/') ? p.split('/')[1] : p.split('/')[0]);
    const draw = (min) => {
      const links = data.churn.pairs.filter((l) => l.n >= min);
      if (!links.length) {
        empty('No files changed together this often');
        return;
      }
      const files = [...new Set(links.flatMap((l) => [l.a, l.b]))];
      const areas = [...U.countBy(files, areaOf)].sort((a, b) => b[1] - a[1]).map((e) => e[0]);
      const cats = areas.slice(0, AREAS).concat(areas.length > AREAS ? ['other'] : []);
      const cat = (p) => (cats.indexOf(areaOf(p)) === -1 ? AREAS : Math.min(cats.indexOf(areaOf(p)), AREAS));
      const degree = U.countBy(links.flatMap((l) => [l.a, l.b]), (x) => x);
      files.sort((a, b) => cat(a) - cat(b) || a.localeCompare(b));
      plot(circle, { files, links, cats, cat, degree });
    };
    select(
      [['3', '3 times or more'], ['5', '5 times or more'], ['10', '10 times or more'], ['20', '20 times or more']],
      (v) => draw(Number(v)),
      '5',
    );
    draw(5);
  },
};
