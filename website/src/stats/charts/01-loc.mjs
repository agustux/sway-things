// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { bars } from '../kinds/bars.mjs';

const KINDS = [['code', 'code'], ['comments', 'comments'], ['blanks', 'blank']];

export default {
  id: 'loc',
  section: 'codebase',
  height: 420,
  title: 'Lines by Language',
  description: 'Code, comment and blank lines of the tracked files, per language or per area of the repository',
  data: ['loc'],
  render({ plot, select, data, util: U }) {
    const draw = (mode) => {
      let rows;
      if (mode === 'lang') {
        rows = Object.entries(data.loc.languages).map(([name, v]) => ({ name, ...v }));
      } else {
        rows = Object.entries(data.loc.areas).map(([area, langs]) => {
          const sum = { name: area, code: 0, comments: 0, blanks: 0 };
          for (const v of Object.values(langs)) {
            for (const [k] of KINDS) {
              sum[k] += v[k];
            }
          }
          return sum;
        });
      }
      rows.sort((a, b) => b.code + b.comments - (a.code + a.comments));
      rows = rows.slice(0, 16);
      const colors = [U.SERIES[0], U.SERIES[1], U.OTHER];
      plot(bars, {
        categories: rows.map((r) => r.name),
        horizontal: true,
        head: mode === 'lang' ? 'language' : 'area',
        series: KINDS.map(([key, name], i) => ({ name, color: colors[i], values: rows.map((r) => r[key]) })),
      });
    };
    select([['lang', 'Language'], ['area', 'Area']], draw);
    draw('lang');
  },
};
