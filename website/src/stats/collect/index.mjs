// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Collects the repository statistics for the /stats/ page into JSON files, one per collector and a meta.json. Run by
// scripts/collect-stats.sh, which explains the options.
//
// Usage: node website/src/stats/collect/index.mjs OUT_DIR CACHE_DIR [--no-github]

import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import * as churn from './churn.mjs';
import * as commits from './commits.mjs';
import * as deps from './deps.mjs';
import { git } from './git.mjs';
import * as github from './github.mjs';
import * as history from './history.mjs';
import * as loc from './loc.mjs';
import * as strata from './strata.mjs';

const repo = fileURLToPath(new URL('../../../../', import.meta.url));
const [out, cacheDir] = process.argv.slice(2);
if (!out || !cacheDir || cacheDir.startsWith('--')) {
  console.error('usage: index.mjs OUT_DIR CACHE_DIR [--no-github]');
  process.exit(2);
}
const withGitHub = !process.argv.includes('--no-github');
// The deploy sets STATS_REQUIRED: it fails rather than publish the page with a collector missing.
const required = Boolean(process.env.STATS_REQUIRED);

await mkdir(out, { recursive: true });
const write = (name, value) => writeFile(join(out, `${name}.json`), JSON.stringify(value));

const collectors = {
  commits: async () => {
    const result = await commits.collect(repo);
    await write('commits', result.commits);
    await write('releases', result.releases);
  },
  history: async () => {
    const result = await history.collect(repo);
    await write('history', result.history);
    await write('catalog', result.catalog);
  },
  churn: async () => write('churn', await churn.collect(repo)),
  deps: async () => write('deps', await deps.collect(repo)),
  loc: async () => write('loc', await loc.collect(repo)),
  strata: async () => write('strata', await strata.collect(repo, cacheDir)),
};
if (withGitHub) {
  collectors.github = async () => write('github', await github.collect(repo));
}

const results = await Promise.allSettled(
  Object.entries(collectors).map(async ([name, collect]) => {
    const start = performance.now();
    await collect();
    console.log(`  ✓ ${name} (${((performance.now() - start) / 1000).toFixed(1)} s)`);
  }),
);
const failed = [];
Object.keys(collectors).forEach((name, i) => {
  if (results[i].status === 'rejected') {
    failed.push(name);
    console.error(`  ✗ ${name}: ${results[i].reason?.message ?? results[i].reason}`);
  }
});

await write('meta', {
  head: (await git(repo, 'describe', '--tags', '--always', 'HEAD')).trim(),
  sha: (await git(repo, 'rev-parse', 'HEAD')).trim(),
  collected: new Date().toISOString(),
});

if (failed.length) {
  console.error(
    `${failed.length} collector(s) failed: their charts say so${
      required ? '' : ' (STATS_REQUIRED unset, so this is no error)'
    }`,
  );
  process.exit(required ? 1 : 0);
}
