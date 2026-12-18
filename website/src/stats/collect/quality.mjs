// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// quality.json: the coverage and the mutation testing of the Rust code, from the artifacts of the weekly Test Quality
// workflow (.github/workflows/quality.yml, scripts/quality.sh), through the GitHub CLI. Artifacts expire after 90
// days, so what a run left is kept in the cache and stays in the trend after its artifacts are gone.

import { execFile } from 'node:child_process';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';

const run = promisify(execFile);

async function gh(repo, ...args) {
  const { stdout } = await run('gh', args, { cwd: repo, maxBuffer: 1 << 28, encoding: 'utf8' });
  return stdout;
}

const pair = (total, missed) => [Number(total), Number(missed)];

/**
 * The table of `cargo llvm-cov report --summary-only`: per file, and the total, the regions, functions, lines and
 * branches as [total, missed].
 */
export function parseSummary(text) {
  const files = [];
  let total = null;
  for (const line of text.split('\n')) {
    const f = line.trim().split(/\s+/);
    if (f.length !== 13 || !/^\d+$/.test(f[1])) {
      continue;
    }
    const row = { regions: pair(f[1], f[2]), functions: pair(f[4], f[5]), lines: pair(f[7], f[8]) };
    row.branches = pair(f[10], f[11]);
    if (f[0] === 'TOTAL') {
      total = row;
    } else {
      files.push({ path: f[0], lines: row.lines, functions: row.functions });
    }
  }
  return total && { total, files };
}

/** Which mutants a part tested, from the first line of its `what` file: a slice of the core, or the changed lines. */
export function parseWhat(text) {
  const what = text.trim();
  const slice = /^(slice \d+ of \d+), part (\d+) of (\d+)$/.exec(what);
  if (slice) {
    return { kind: 'slice', name: slice[1], parts: Number(slice[3]) };
  }
  return { kind: 'changed', name: what };
}

const OUTCOMES = ['caught', 'missed', 'timeout', 'unviable'];

/** What one weekly run left, from its artifacts in `dir`, one folder each: its coverage and its mutants. */
async function readRun(dir, names) {
  const result = { coverage: null, mutants: {} };
  for (const name of names) {
    const base = join(dir, name);
    if (name === 'coverage') {
      const summary = parseSummary(await readFile(join(base, 'summary.txt'), 'utf8').catch(() => ''));
      if (summary) {
        const failed = await readFile(join(base, 'failed')).then(() => true, () => false);
        result.coverage = { ...summary, failed };
      }
      continue;
    }
    const [what, outcomes] = await Promise.all([
      readFile(join(base, 'what'), 'utf8').catch(() => null),
      readFile(join(base, 'mutants.out', 'outcomes.json'), 'utf8').then(JSON.parse, () => null),
    ]);
    if (!what || !outcomes) {
      continue;
    }
    const { kind, name: tested, parts } = parseWhat(what);
    const entry = (result.mutants[kind] ??= {
      name: tested,
      parts: parts ?? 1,
      done: 0,
      ...Object.fromEntries(OUTCOMES.map((o) => [o, 0])),
    });
    entry.done += 1;
    for (const o of OUTCOMES) {
      entry[o] += outcomes[o] ?? 0;
    }
  }
  return result;
}

/** Downloads the artifacts of run `id` that have not expired and reads them; null when none is left. */
async function fetchRun(repo, id) {
  const { artifacts } = JSON.parse(await gh(repo, 'api', `repos/{owner}/{repo}/actions/runs/${id}/artifacts`));
  const names = artifacts
    .filter((a) => !a.expired && (a.name === 'coverage' || a.name.startsWith('mutants-')))
    .map((a) => a.name);
  if (!names.length) {
    return null;
  }
  const dir = await mkdtemp(join(tmpdir(), 'sway-things-quality-'));
  try {
    for (const name of names) {
      await gh(repo, 'run', 'download', String(id), '--name', name, '--dir', join(dir, name));
    }
    return await readRun(dir, names);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

/**
 * Every finished weekly run with artifacts, oldest first: its date, commit, total coverage and mutants; and the
 * coverage per file of the newest run that measured it.
 */
export async function collect(repo, cacheDir) {
  const cacheFile = join(cacheDir, 'quality.json');
  const cache = JSON.parse(await readFile(cacheFile, 'utf8').catch(() => '{}'));
  const listed = JSON.parse(
    await gh(
      repo,
      'run',
      'list',
      '--workflow',
      'quality.yml',
      '--status',
      'completed',
      '--limit',
      '200',
      '--json',
      'databaseId,createdAt,headSha',
    ),
  );
  for (const r of listed) {
    const id = String(r.databaseId);
    if (cache[id]) {
      continue;
    }
    const result = await fetchRun(repo, id);
    if (result) {
      cache[id] = { date: r.createdAt, sha: r.headSha.slice(0, 8), ...result };
    }
  }
  const runs = Object.entries(cache)
    .map(([id, r]) => ({ id: Number(id), ...r }))
    .sort((a, b) => a.date.localeCompare(b.date));
  const newest = runs.findLast((r) => r.coverage);
  // Only the newest run's files are shown, so the older ones' leave the cache.
  for (const r of Object.values(cache)) {
    if (r.coverage && r.date !== newest.date) {
      r.coverage.files = [];
    }
  }
  await mkdir(cacheDir, { recursive: true });
  await writeFile(cacheFile, JSON.stringify(cache));

  return {
    runs: runs.map(({ coverage, ...r }) => ({
      ...r,
      coverage: coverage && { ...coverage.total, failed: coverage.failed },
    })),
    files: newest ? newest.coverage.files : [],
  };
}
