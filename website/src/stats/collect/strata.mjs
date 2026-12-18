// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// strata.json: at every commit on the first-parent line of HEAD, the lines alive in the tracked text files, counted by
// the day they were written and by their author (git blame). Generated and binary files are left out. The method and
// the chart follow strata by czechbol (https://github.com/czechbol/strata, MIT); the code here is our own.
//
// A file's blame only changes when its content does, so it is kept per path and blob: each commit blames only the
// files it changed. The blames are also cached on disk, so a second run blames only the new commits.

import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

import { git, pool } from './git.mjs';
import { BINARY, GENERATED } from './paths.mjs';

/**
 * The lines of one file from `git blame --incremental`, by the commit that wrote them. `commits` collects the author
 * and day of every commit seen, since the output names them only the first time.
 */
export function parseIncremental(out, commits) {
  const lines = new Map();
  let current = null;
  for (const line of out.split('\n')) {
    const group = /^([0-9a-f]{40}) \d+ \d+ (\d+)$/.exec(line);
    if (group) {
      current = group[1];
      lines.set(current, (lines.get(current) ?? 0) + Number(group[2]));
      if (!commits.has(current)) {
        commits.set(current, { author: null, day: null });
      }
    } else if (current && line.startsWith('author ')) {
      commits.get(current).author = line.slice(7);
    } else if (current && line.startsWith('author-time ')) {
      commits.get(current).day = new Date(Number(line.slice(12)) * 1000).toISOString().slice(0, 10);
    }
  }
  return Object.fromEntries(lines);
}

export async function collect(repo, cacheDir) {
  const cacheFile = join(cacheDir, 'strata-blame.json');
  let cache = { commits: {}, blames: {} };
  try {
    cache = JSON.parse(await readFile(cacheFile, 'utf8'));
  } catch {
    // Nothing blamed yet.
  }
  const commits = new Map(Object.entries(cache.commits));
  const blames = new Map(Object.entries(cache.blames));

  const history = (await git(repo, 'log', '--first-parent', '--reverse', '--format=%H %cI', 'HEAD'))
    .split('\n')
    .filter(Boolean)
    .map((line) => line.split(' '));

  const days = new Map();
  const authors = new Map();
  const index = (map, key) => {
    if (!map.has(key)) {
      map.set(key, map.size);
    }
    return map.get(key);
  };
  const used = new Set();
  const samples = [];
  for (const [sha, date] of history) {
    const files = (await git(repo, 'ls-tree', '-r', sha))
      .split('\n')
      .filter(Boolean)
      .map((row) => {
        const tab = row.indexOf('\t');
        const [, kind, blob] = row.slice(0, tab).split(' ');
        return { kind, blob, path: row.slice(tab + 1) };
      })
      .filter(({ kind, path }) => kind === 'blob' && !BINARY.test(path) && !GENERATED.test(path));
    const missing = files.filter(({ path, blob }) => !blames.has(`${path}:${blob}`));
    await pool(missing, 8, async ({ path, blob }) => {
      const out = await git(repo, 'blame', '--incremental', '-w', sha, '--', path);
      blames.set(`${path}:${blob}`, parseIncremental(out, commits));
    });
    const byDay = new Map();
    const byAuthor = new Map();
    for (const { path, blob } of files) {
      used.add(`${path}:${blob}`);
      for (const [commit, n] of Object.entries(blames.get(`${path}:${blob}`))) {
        const { author, day } = commits.get(commit);
        const d = index(days, day);
        const a = index(authors, author);
        byDay.set(d, (byDay.get(d) ?? 0) + n);
        byAuthor.set(a, (byAuthor.get(a) ?? 0) + n);
      }
    }
    samples.push({ h: sha.slice(0, 8), t: date, d: [...byDay], a: [...byAuthor] });
  }

  // Keep only the blames of files still in the history, and the commits they name.
  const kept = Object.fromEntries([...blames].filter(([key]) => used.has(key)));
  const named = new Set(Object.values(kept).flatMap((lines) => Object.keys(lines)));
  await mkdir(cacheDir, { recursive: true });
  await writeFile(
    cacheFile,
    JSON.stringify({ commits: Object.fromEntries([...commits].filter(([c]) => named.has(c))), blames: kept }),
  );
  return { days: [...days.keys()], authors: [...authors.keys()], samples };
}
