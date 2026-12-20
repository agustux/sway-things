// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Collects the repository statistics for the /stats/ page (all.mjs). Run by scripts/collect-stats.sh, which explains
// the options.
//
// Usage: node website/src/stats/collect/index.mjs OUT_DIR CACHE_DIR [--no-github]

import { fileURLToPath } from 'node:url';

import { collectAll } from './all.mjs';

const [out, cacheDir] = process.argv.slice(2);
if (!out || !cacheDir || cacheDir.startsWith('--')) {
  console.error('usage: index.mjs OUT_DIR CACHE_DIR [--no-github]');
  process.exit(2);
}
// The deploy sets STATS_REQUIRED: it fails rather than publish the page with a collector missing.
const required = Boolean(process.env.STATS_REQUIRED);

const failed = await collectAll({
  repo: fileURLToPath(new URL('../../../../', import.meta.url)),
  out,
  cacheDir,
  withGitHub: !process.argv.includes('--no-github'),
  log: (line) => console.log(line),
});
if (failed.length) {
  console.error(
    `${failed.length} collector(s) failed: their charts say so${
      required ? '' : ' (STATS_REQUIRED unset, so this is no error)'
    }`,
  );
  process.exit(required ? 1 : 0);
}
