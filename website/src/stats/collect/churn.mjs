// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// churn.json: per file at HEAD how often and how much it changed (hotspots), and the files that change together
// (coupling). Generated and binary files are left out.

import { git, readBlobs } from './git.mjs';
import { area, BINARY, GENERATED, lineCount } from './paths.mjs';

// Bigger commits are sweeping changes, not coupling.
const MAX_FILES_PER_COMMIT = 25;
const TOP_COUPLED = 40;
const MIN_TOGETHER = 3;
const MAX_PAIRS = 300;

/** Changes, lines changed, authors and pairs changed together, from `git log --numstat --format=<RS>%an`. */
export function parseChurn(out, alive) {
  const files = new Map();
  const pairs = new Map();
  for (const chunk of out.split('\x1e').slice(1)) {
    const newline = chunk.indexOf('\n');
    const author = newline < 0 ? chunk : chunk.slice(0, newline);
    const touched = [];
    for (const line of (newline < 0 ? '' : chunk.slice(newline + 1)).split('\n')) {
      const parts = line.split('\t');
      if (parts.length !== 3) {
        continue;
      }
      const path = parts[2];
      if (!alive.has(path) || GENERATED.test(path) || BINARY.test(path)) {
        continue;
      }
      const file = files.get(path) ?? { changes: 0, churn: 0, authors: new Set() };
      file.changes++;
      file.churn += (Number(parts[0]) || 0) + (Number(parts[1]) || 0);
      file.authors.add(author);
      files.set(path, file);
      touched.push(path);
    }
    if (touched.length > 1 && touched.length <= MAX_FILES_PER_COMMIT) {
      touched.sort();
      for (let i = 0; i < touched.length; i++) {
        for (let j = i + 1; j < touched.length; j++) {
          const key = `${touched[i]}\n${touched[j]}`;
          pairs.set(key, (pairs.get(key) ?? 0) + 1);
        }
      }
    }
  }
  const top = new Set(
    [...files]
      .sort((a, b) => b[1].changes - a[1].changes)
      .slice(0, TOP_COUPLED * 2)
      .map(([path]) => path),
  );
  const links = [...pairs]
    .map(([key, n]) => {
      const [a, b] = key.split('\n');
      return { a, b, n };
    })
    .filter(({ a, b, n }) => top.has(a) && top.has(b) && n >= MIN_TOGETHER)
    .sort((x, y) => y.n - x.n)
    .slice(0, MAX_PAIRS);
  return { files, links };
}

export async function collect(repo) {
  const tree = (await git(repo, 'ls-tree', '-r', 'HEAD'))
    .split('\n')
    .filter(Boolean)
    .map((row) => {
      const tab = row.indexOf('\t');
      return [row.slice(tab + 1), row.slice(0, tab).split(' ')[2]];
    });
  const alive = new Map(tree);
  const log = await git(repo, 'log', '--no-merges', '--no-renames', '--numstat', '--format=\x1e%an');
  const { files, links } = parseChurn(log, alive);

  const paths = [...files.keys()];
  const lines = new Map();
  let i = 0;
  await readBlobs(
    repo,
    paths.map((path) => alive.get(path)),
    (_, buffer) => lines.set(paths[i++], lineCount(buffer.toString('utf8'))),
  );
  return {
    files: paths.map((path) => {
      const { changes, churn, authors } = files.get(path);
      return { path, area: area(path), changes, churn, lines: lines.get(path), authors: authors.size };
    }),
    pairs: links,
  };
}
