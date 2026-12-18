// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Replays the history one snapshot per day: the day's last commit on the first-parent line of HEAD.
//
// history.json: per day the lines by kind, tests, settings, strings, crates and the catalog by status.
// catalog.json: the items of the Feature Catalog at HEAD, with group, page, status and effort.

import { git, readBlobs } from './git.mjs';
import { BINARY, category, lineCount } from './paths.mjs';

const TEST_ATTRIBUTE = /#\[(?:[\w:]+::)?test\b/g;
const SETTING = /Setting::(?:toggle|integer|decimal|choice|color|opaque_color|text|list)\(/g;
const EFFORT = { '🟢': 'easy', '🟡': 'medium', '🔴': 'hard' };
const CATALOG = 'wiki/Feature-Catalog.md';

/** The items of the Feature Catalog: group, page, status (done, open, discarded, maybe) and effort. */
export function parseCatalog(text) {
  const items = [];
  let group = null;
  let page = null;
  let started = false;
  for (const line of text.split('\n')) {
    if (line.startsWith('## ')) {
      group = line.slice(3).trim();
      started = group !== 'Status legend' && group !== 'Effort legend';
      page = null;
    } else if (line.startsWith('### ')) {
      page = line.slice(4).trim();
    }
    if (!started || !page) {
      continue;
    }
    const s = line.trimStart();
    let status = null;
    if (s.startsWith('- [x]')) {
      status = 'done';
    } else if (s.startsWith('- [ ]')) {
      status = 'open';
    } else if (s.startsWith('- ~~')) {
      status = 'discarded';
    } else if (s.startsWith('- **Maybe:**') || s.startsWith('**Maybe:**')) {
      status = 'maybe';
    }
    if (status) {
      const head = [...s].slice(0, 30).join('');
      const effort = Object.entries(EFFORT).find(([mark]) => head.includes(mark))?.[1] ?? 'unknown';
      items.push({ group, page, status, effort });
    }
  }
  return items;
}

/** What one blob adds to a snapshot: its lines and, by its path, tests, settings, strings, crates or the catalog. */
export function blobStats(path, text) {
  const stats = { lines: lineCount(text) };
  if (path.endsWith('.rs')) {
    stats.tests = text.match(TEST_ATTRIBUTE)?.length ?? 0;
    if (path.startsWith('crates/core/src/registry/')) {
      stats.settings = text.match(SETTING)?.length ?? 0;
    }
  } else if (path.endsWith('.pot')) {
    stats.msgids = text.split('\nmsgid "').length - 2;
  } else if (path === 'Cargo.lock') {
    stats.packages = text.split('[[package]]').length - 1;
  } else if (path === CATALOG) {
    const catalog = {};
    for (const item of parseCatalog(text)) {
      catalog[item.status] = (catalog[item.status] ?? 0) + 1;
    }
    stats.catalog = catalog;
  }
  return stats;
}

/** [date, sha] of the last first-parent commit of each day, oldest first. */
async function samples(repo) {
  const days = new Map();
  for (
    const line of (await git(repo, 'log', '--first-parent', '--format=%H %aI', 'HEAD')).split('\n').filter(Boolean)
  ) {
    const [sha, date] = line.split(' ');
    // Newest first, so the first commit seen of a day is its last.
    if (!days.has(date.slice(0, 10))) {
      days.set(date.slice(0, 10), sha);
    }
  }
  return [...days].sort(([a], [b]) => a.localeCompare(b));
}

export async function collect(repo) {
  const snapshots = [];
  // The stats of a blob depend on its path only for the registry and the catalog; the key keeps those apart.
  const keyOf = (
    blob,
    path,
  ) => (path.startsWith('crates/core/src/registry/') || path === CATALOG ? `${blob}:${path}` : blob);
  const wanted = new Map();
  for (const [date, sha] of await samples(repo)) {
    const entries = [];
    for (const row of (await git(repo, 'ls-tree', '-r', sha)).split('\n').filter(Boolean)) {
      const tab = row.indexOf('\t');
      const [, kind, blob] = row.slice(0, tab).split(' ');
      const path = row.slice(tab + 1);
      if (kind !== 'blob') {
        continue;
      }
      entries.push([path, blob]);
      if (!BINARY.test(path)) {
        wanted.set(keyOf(blob, path), [blob, path]);
      }
    }
    snapshots.push({ date, sha, entries });
  }

  const stats = new Map();
  const jobs = [...wanted];
  await readBlobs(
    repo,
    jobs.map(([, [blob]]) => blob),
    (() => {
      let i = 0;
      return (_, buffer) => {
        const [key, [, path]] = jobs[i++];
        stats.set(key, blobStats(path, buffer.toString('utf8')));
      };
    })(),
  );

  const history = [];
  for (const { date, sha, entries } of snapshots) {
    const lines = {};
    const totals = { files: 0, tests: 0, settings: 0, msgids: 0, packages: 0, wikiLines: 0 };
    let catalog = {};
    for (const [path, blob] of entries) {
      const st = BINARY.test(path) ? { lines: 0 } : stats.get(keyOf(blob, path));
      const kind = category(path);
      lines[kind] = (lines[kind] ?? 0) + st.lines;
      totals.files++;
      for (const key of ['tests', 'settings', 'msgids', 'packages']) {
        totals[key] += st[key] ?? 0;
      }
      if (st.catalog) {
        catalog = st.catalog;
      }
      if (path.startsWith('wiki/')) {
        totals.wikiLines += st.lines;
      }
    }
    history.push({ date, sha: sha.slice(0, 8), lines, ...totals, catalog });
  }

  return {
    history,
    catalog: parseCatalog(await git(repo, 'show', `HEAD:${CATALOG}`)),
  };
}
