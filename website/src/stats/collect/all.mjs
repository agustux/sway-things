// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Runs every collector on a repository and writes their JSON files, one per data file, and a meta.json.

import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

import * as churn from './churn.mjs';
import * as commits from './commits.mjs';
import * as deps from './deps.mjs';
import { git } from './git.mjs';
import * as github from './github.mjs';
import * as history from './history.mjs';
import * as loc from './loc.mjs';
import * as quality from './quality.mjs';
import * as strata from './strata.mjs';

/**
 * Collects the statistics of `repo` into `out`. A collector that fails leaves its files out; the names of the failed
 * ones are returned. `log` gets a line per collector.
 */
export async function collectAll({ repo, out, cacheDir, withGitHub = true, log = () => {} }) {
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
    collectors.quality = async () => write('quality', await quality.collect(repo, cacheDir));
  }

  const results = await Promise.allSettled(
    Object.entries(collectors).map(async ([name, collect]) => {
      const start = performance.now();
      await collect();
      log(`  ✓ ${name} (${((performance.now() - start) / 1000).toFixed(1)} s)`);
    }),
  );
  const failed = [];
  Object.keys(collectors).forEach((name, i) => {
    if (results[i].status === 'rejected') {
      failed.push(name);
      log(`  ✗ ${name}: ${results[i].reason?.message ?? results[i].reason}`);
    }
  });

  await write('meta', {
    head: (await git(repo, 'describe', '--tags', '--always', 'HEAD')).trim(),
    sha: (await git(repo, 'rev-parse', 'HEAD')).trim(),
    collected: new Date().toISOString(),
  });
  return failed;
}
