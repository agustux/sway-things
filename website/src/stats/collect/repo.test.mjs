// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Every collector on the fixture repository (fixture.mjs), through collectAll as scripts/collect-stats.sh runs them.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';

import { collectAll } from './all.mjs';
import { GITHUB, makeFixture } from './fixture.mjs';
import { readBlobs } from './git.mjs';

let fixture;
let read;
let path;

before(async () => {
  fixture = makeFixture();
  path = process.env.PATH;
  process.env.PATH = `${fixture.bin}:${path}`;
  const failed = await collectAll({ repo: fixture.repo, out: fixture.out, cacheDir: fixture.cacheDir });
  assert.deepEqual(failed, []);
  read = (name, dir = fixture.out) => JSON.parse(readFileSync(join(dir, `${name}.json`), 'utf8'));
});

after(() => {
  process.env.PATH = path;
  delete process.env.STATS_FIXTURE_GH_FAILS;
  fixture.remove();
});

test('lists the commits that aren’t merges, oldest first', () => {
  const commits = read('commits');
  assert.deepEqual(commits.map((c) => [c.a, c.type, c.scope, c.breaking]), [
    ['Ada', 'feat', 'core', false],
    ['Bob', 'fix', 'core', true],
    ['Ada', 'docs', null, false],
    ['Bob', 'feat', 'mouse', false],
    ['Ada', 'refactor', 'mouse', false],
  ]);
  // The first commit adds the lock file, the template and a binary file, which the source counts leave out, and a
  // submodule, which git counts as one line.
  assert.deepEqual([commits[0].files, commits[0].addSrc], [8, 34]);
  assert.ok(commits[0].add > commits[0].addSrc);
});

test('lists the releases with what came since the one before', () => {
  assert.deepEqual(read('releases').map((r) => [r.tag, r.commits, r.add, r.del]), [
    ['v0.1.0', 2, 37, 0],
    ['v0.2.0', 1, 2, 1],
  ]);
});

test('replays one snapshot per day of the first-parent line', () => {
  const history = read('history');
  // The topic branch's own day doesn't count; its merge does.
  assert.deepEqual(history.map((h) => h.date), ['2026-11-02', '2026-11-03', '2026-11-11', '2026-11-12']);
  assert.deepEqual(history.map((h) => [h.settings, h.msgids, h.tests, h.packages]), [
    [0, 1, 1, 5],
    [2, 2, 1, 5],
    [2, 2, 1, 5],
    [3, 2, 1, 5],
  ]);
  assert.deepEqual(history[0].catalog, { done: 1, open: 1 });
  assert.deepEqual(history.at(-1).catalog, { done: 2 });
  assert.deepEqual(history.at(-1).lines, { generated: 42, other: 15, docs: 13, code: 11 });
  assert.equal(history.at(-1).files, 9);
});

test('reads the Feature Catalog at HEAD', () => {
  assert.deepEqual(read('catalog').map((i) => [i.page, i.status, i.effort]), [
    ['Mouse & Touchpad', 'done', 'easy'],
    ['Mouse & Touchpad', 'done', 'hard'],
  ]);
});

test('finds the hotspots and the files changed together, without generated and binary files', () => {
  const churn = read('churn');
  const lib = churn.files.find((f) => f.path === 'crates/core/src/lib.rs');
  assert.deepEqual(lib, { path: 'crates/core/src/lib.rs', area: 'core', changes: 4, churn: 10, lines: 8, authors: 2 });
  assert.ok(!churn.files.some((f) => /Cargo\.lock|\.pot|\.png/.test(f.path)));
  assert.deepEqual(churn.pairs, [{ a: 'crates/core/src/lib.rs', b: 'crates/core/src/registry/mouse.rs', n: 3 }]);
});

test('counts the normal dependencies of the shipped crates', () => {
  assert.deepEqual(read('deps'), {
    direct: [
      { name: 'serde', transitive: 1, users: ['sway-things-core'] },
      { name: 'log', transitive: 0, users: ['sway-things-core'] },
    ],
    total: 3,
    inLock: 4,
  });
});

test('counts the lines by language and area', () => {
  const loc = read('loc');
  assert.deepEqual(loc.languages.Rust, { code: 8, comments: 1, blanks: 2 });
  assert.deepEqual(loc.languages.Gettext, { code: 6, comments: 1, blanks: 2 });
  assert.deepEqual(Object.keys(loc.areas).sort(), ['crates/core', 'wiki']);
});

test('layers the lines alive at every first-parent commit by day and by author', () => {
  const { days, authors, samples } = read('strata');
  assert.equal(samples.length, 5);
  assert.deepEqual(authors, ['Ada', 'Bob']);
  const last = samples.at(-1);
  const byDay = Object.fromEntries(last.d.map(([d, n]) => [days[d], n]));
  assert.deepEqual(byDay, { '2026-11-02': 32, '2026-11-03': 3, '2026-11-10': 2, '2026-11-12': 2 });
  // Bob's line of Nov 12 was rewritten by Ada the same day.
  assert.deepEqual(Object.fromEntries(last.a.map(([a, n]) => [authors[a], n])), { Ada: 36, Bob: 3 });
});

test('reuses the cached blames on a second run', async () => {
  assert.ok(existsSync(join(fixture.cacheDir, 'strata-blame.json')));
  const again = join(fixture.out, 'again');
  assert.deepEqual(
    await collectAll({ repo: fixture.repo, out: again, cacheDir: fixture.cacheDir, withGitHub: false }),
    [],
  );
  assert.deepEqual(read('strata', again), read('strata'));
  assert.ok(!existsSync(join(again, 'github.json')));
});

test('keeps the GitHub data with the authors as logins', () => {
  const github = read('github');
  assert.deepEqual(github.prs.map((p) => p.author), ['ada', null]);
  assert.deepEqual(github.issues[0].labels, ['bug']);
  assert.equal(github.runs.length, GITHUB.run.length);
});

test('names a collector that fails and still writes the others and the meta data', async () => {
  process.env.STATS_FIXTURE_GH_FAILS = '1';
  const out = join(fixture.out, 'failing');
  const lines = [];
  const failed = await collectAll({ repo: fixture.repo, out, cacheDir: fixture.cacheDir, log: (l) => lines.push(l) });
  delete process.env.STATS_FIXTURE_GH_FAILS;
  assert.deepEqual(failed, ['github', 'quality']);
  assert.ok(lines.some((l) => l.startsWith('  ✗ github')));
  assert.ok(!existsSync(join(out, 'github.json')));
  assert.equal(read('meta', out).head, 'v0.2.0-2-g' + read('meta', out).sha.slice(0, 7));
});

test('reads blobs of any size through one cat-file, a missing one as empty', async () => {
  const big = 'x'.repeat(300_000);
  const sha = execFileSync('git', ['-C', fixture.repo, 'hash-object', '-w', '--stdin'], { input: big }).toString()
    .trim();
  const read = [];
  await readBlobs(fixture.repo, [sha, '0'.repeat(40), sha], (blob, buffer) => read.push([blob, buffer.length]));
  assert.deepEqual(read, [[sha, 300_000], ['0'.repeat(40), 0], [sha, 300_000]]);
});

test('fails when git cat-file fails', async () => {
  await assert.rejects(readBlobs(join(fixture.out, 'no-repo'), ['0'.repeat(40)], () => {}), /git cat-file exited/);
});

test('sums the coverage and the mutants of each weekly run, the runs with expired artifacts left out', () => {
  const quality = read('quality');
  assert.deepEqual(
    quality.runs.map((r) => [r.id, r.sha, r.coverage.lines, r.coverage.failed]),
    [
      [101, 'bbbbbbbb', [180, 60], false],
      [102, 'cccccccc', [230, 60], true],
    ],
  );
  // Two of the four parts of slice 1, and the changed lines apart from them.
  assert.deepEqual(quality.runs[0].mutants, {
    slice: { name: 'slice 1 of 12', parts: 4, done: 2, caught: 15, missed: 3, timeout: 1, unviable: 1 },
    changed: {
      name: 'the lines of the core changed since 7 days ago (abc)',
      parts: 1,
      done: 1,
      caught: 3,
      missed: 1,
      timeout: 0,
      unviable: 2,
    },
  });
  assert.deepEqual(Object.keys(quality.runs[1].mutants), ['slice']);
  // The files of the newest run only.
  assert.deepEqual(
    quality.files.map((f) => [f.path, f.lines]),
    [
      ['cli/src/main.rs', [30, 0]],
      ['core/src/lib.rs', [100, 10]],
      ['core/src/registry/mouse.rs', [40, 20]],
      ['gui/src/app.rs', [60, 30]],
    ],
  );
});

test('downloads the artifacts of a weekly run once and keeps the run after they expire', async () => {
  const log = join(fixture.root, 'downloads.log');
  process.env.STATS_FIXTURE_GH_LOG = log;
  try {
    const cached = join(fixture.out, 'cached');
    assert.deepEqual(await collectAll({ repo: fixture.repo, out: cached, cacheDir: fixture.cacheDir }), []);
    assert.ok(!existsSync(log));
    assert.deepEqual(read('quality', cached), read('quality'));

    // A run only the cache still knows stays in the trend; the files are kept for the newest run alone.
    const cacheDir = join(fixture.root, 'other-cache');
    const old = {
      date: '2026-10-25T01:41:00Z',
      sha: '99999999',
      coverage: { ...read('quality').runs[0].coverage, files: [{ path: 'x' }] },
      mutants: {},
    };
    await collectAll({ repo: fixture.repo, out: join(fixture.out, 'old'), cacheDir, withGitHub: false });
    writeFileSync(join(cacheDir, 'quality.json'), JSON.stringify({ 99: old }));
    const fresh = join(fixture.out, 'fresh');
    assert.deepEqual(await collectAll({ repo: fixture.repo, out: fresh, cacheDir }), []);
    assert.deepEqual(readFileSync(log, 'utf8').trim().split('\n').sort(), [
      '101 coverage',
      '101 mutants-changed',
      '101 mutants-slice-0',
      '101 mutants-slice-1',
      '102 coverage',
      '102 mutants-slice-2',
    ]);
    assert.deepEqual(read('quality', fresh).runs.map((r) => r.id), [99, 101, 102]);
    const cache = JSON.parse(readFileSync(join(cacheDir, 'quality.json'), 'utf8'));
    assert.deepEqual(cache[99].coverage.files, []);
    assert.equal(cache[102].coverage.files.length, 4);
  } finally {
    delete process.env.STATS_FIXTURE_GH_LOG;
  }
});
