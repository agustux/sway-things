// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

export default {
  id: 'kpis',
  section: 'overview',
  wide: true,
  // Tiles of text, which need no table view or picture.
  plain: true,
  height: 210,
  title: 'At a Glance',
  description: 'The headline numbers of the latest commit on main',
  data: ['commits', 'releases', 'history', 'github', 'loc'],
  render({ el, data, util: U }) {
    const h = data.history.at(-1);
    const authors = new Set(data.commits.filter((c) => !c.a.includes('[bot]')).map((c) => c.a));
    const days = (new Date(data.commits.at(-1).t) - new Date(data.commits[0].t)) / 864e5 + 1;
    const rust = data.loc.languages.Rust ?? { code: 0 };
    const merged = data.github.prs.filter((p) => p.mergedAt).length;
    const done = h.catalog.done ?? 0;
    const kpis = [
      [data.commits.length, 'commits, merges left out'],
      [Math.round(days), 'days of history'],
      [(data.commits.length / days).toFixed(1), 'commits per day'],
      [authors.size, 'authors'],
      [data.releases.length, 'releases'],
      [U.fmt(rust.code), 'lines of Rust code'],
      [h.settings, 'settings, roughly'],
      [h.tests, 'tests'],
      [h.msgids, 'translatable strings'],
      [merged, 'merged pull requests'],
      [`${done}/${done + (h.catalog.open ?? 0)}`, 'catalog items done'],
      [h.files, 'tracked files'],
    ];
    el.style.height = 'auto';
    el.removeAttribute('role');
    el.removeAttribute('aria-label');
    el.innerHTML = `<dl class="kpis">${
      kpis.map(([value, label]) => `<div class="kpi"><dt>${U.esc(label)}</dt><dd>${U.esc(value)}</dd></div>`).join('')
    }</dl>`;
  },
};
