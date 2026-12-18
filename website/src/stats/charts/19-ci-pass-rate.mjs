// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

export default {
  id: 'ci-pass-rate',
  section: 'quality',
  height: 380,
  title: 'CI Outcome per Workflow',
  description: 'How the runs of each workflow ended, from the last 1500 runs',
  data: ['github'],
  render({ plot, data, util: U }) {
    const runs = data.github.runs.filter((r) => r.conclusion);
    const names = [...U.countBy(runs, 'workflowName')].sort((a, b) => b[1] - a[1]).map((e) => e[0]);
    const outcomes = [
      ['success', U.SERIES[0]],
      ['failure', U.SERIES[7]],
      ['cancelled', U.SERIES[3]],
      ['other', U.OTHER],
    ];
    // Skipped runs, startup failures and the rare rest count as other.
    const outcome = (r) => (outcomes.some(([o]) => o === r.conclusion) ? r.conclusion : 'other');
    plot(bars, {
      categories: names,
      horizontal: true,
      head: 'workflow',
      series: outcomes.map(([o, color]) => ({
        name: o,
        color,
        values: names.map((n) => runs.filter((r) => r.workflowName === n && outcome(r) === o).length),
      })),
    });
  },
};
