// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

export default {
  id: 'deps',
  section: 'codebase',
  height: 560,
  title: 'Heaviest Dependencies',
  description: 'The direct dependencies of the shipped crates, by how many crates each pulls in',
  data: ['deps'],
  render({ plot, data, util: U }) {
    const rows = data.deps.direct;
    plot(bars, {
      categories: rows.map((r) => r.name),
      horizontal: true,
      labels: true,
      head: 'dependency',
      note: `${rows.length} direct · ${data.deps.total} crates shipped · ${data.deps.inLock} in Cargo.lock`,
      series: [{ name: 'crates below it', color: U.SERIES[0], values: rows.map((r) => r.transitive) }],
      tooltip: (i) => ({ lines: [`Used by ${U.esc(rows[i].users.join(', '))}`] }),
    });
  },
};
