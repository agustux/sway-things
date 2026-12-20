// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Run by scripts/check-website.sh: node --test website/src/stats/collect/*.test.mjs

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { parseChurn } from './churn.mjs';
import { numstat, parseLog } from './commits.mjs';
import { lockGraph, normalDependencies } from './deps.mjs';
import { blobStats, parseCatalog } from './history.mjs';
import { countLines, language } from './loc.mjs';
import { area, category, conventional, lineCount } from './paths.mjs';
import { parseIncremental } from './strata.mjs';

test('sorts paths by kind and area', () => {
  assert.equal(category('crates/core/src/state.rs'), 'code');
  assert.equal(category('crates/core/tests/state.rs'), 'tests');
  assert.equal(category('crates/gui/src/widgets/bar_tests.rs'), 'tests');
  assert.equal(category('wiki/Home.md'), 'docs');
  assert.equal(category('scripts/check-shell.sh'), 'tooling');
  assert.equal(category('justfile'), 'tooling');
  assert.equal(category('Cargo.lock'), 'generated');
  assert.equal(category('website/package-lock.json'), 'generated');
  assert.equal(category('po/sway-things.pot'), 'generated');
  assert.equal(category('ci/integration/generated/outputs'), 'generated');
  assert.equal(category('website/src/pages/index.astro'), 'other');
  assert.equal(area('crates/gui/src/main.rs'), 'gui');
  assert.equal(area('wiki/Home.md'), 'wiki');
  assert.equal(area('README.md'), '(root)');
});

test('reads Conventional Commits subjects', () => {
  assert.deepEqual(conventional('feat(bar): show the clock'), { type: 'feat', scope: 'bar', breaking: false });
  assert.deepEqual(conventional('fix!: drop the old key'), { type: 'fix', scope: null, breaking: true });
  assert.deepEqual(conventional('Merge pull request #1'), { type: null, scope: null, breaking: false });
});

test('counts lines like wc -l', () => {
  assert.equal(lineCount(''), 0);
  assert.equal(lineCount('a\nb\n'), 2);
  assert.equal(lineCount('a\nb'), 1);
});

test('sums numstat lines, without generated files in the source counts', () => {
  const sum = numstat('3\t1\tsrc/a.rs\n10\t5\tCargo.lock\n-\t-\tdata/icon.png\n');
  assert.deepEqual(sum, { add: 13, del: 6, addSrc: 3, delSrc: 1, files: 3 });
});

test('parses the log oldest first', () => {
  const log = '\x1eaaaaaaaaaa\x1f2026-11-08T10:00:00+01:00\x1fAda\x1ffeat(x): b\n\n1\t0\ta.rs\n'
    + '\x1ebbbbbbbbbb\x1f2026-11-07T10:00:00+01:00\x1fAda\x1fdocs: a\n';
  const commits = parseLog(log);
  assert.deepEqual(commits.map((c) => c.h), ['bbbbbbbb', 'aaaaaaaa']);
  assert.equal(commits[1].scope, 'x');
  assert.equal(commits[1].add, 1);
  assert.equal(commits[0].files, 0);
});

const catalog = `# Feature Catalog

## Status legend

- [x] not an item

## Devices

### Mouse & Touchpad

- [x] 🟢 Pointer speed
- [ ] 🔴 Gestures
- ~~Something~~ dropped
- **Maybe:** 🟡 Later

## Screens

### Displays

- [x] Scale
`;

test('reads the Feature Catalog', () => {
  assert.deepEqual(parseCatalog(catalog), [
    { group: 'Devices', page: 'Mouse & Touchpad', status: 'done', effort: 'easy' },
    { group: 'Devices', page: 'Mouse & Touchpad', status: 'open', effort: 'hard' },
    { group: 'Devices', page: 'Mouse & Touchpad', status: 'discarded', effort: 'unknown' },
    { group: 'Devices', page: 'Mouse & Touchpad', status: 'maybe', effort: 'medium' },
    { group: 'Screens', page: 'Displays', status: 'done', effort: 'unknown' },
  ]);
});

test('counts what a blob adds to a snapshot', () => {
  const rust = '#[test]\nfn a() {}\n#[gtk::test]\nfn b() {}\nSetting::toggle(\nSetting::choice(\n';
  assert.deepEqual(blobStats('crates/core/src/registry/mouse.rs', rust), { lines: 6, tests: 2, settings: 2 });
  assert.deepEqual(blobStats('crates/gui/src/a.rs', rust), { lines: 6, tests: 2 });
  assert.equal(blobStats('po/sway-things.pot', '# Template\nmsgid ""\nmsgstr ""\n\nmsgid "A"\nmsgid "B"\n').msgids, 2);
  assert.equal(blobStats('Cargo.lock', '[[package]]\n[[package]]\n').packages, 2);
  assert.deepEqual(blobStats('wiki/Feature-Catalog.md', catalog).catalog, { done: 2, open: 1, discarded: 1, maybe: 1 });
});

test('finds hotspots and files that change together', () => {
  const log = '\x1eAda\n1\t1\ta.rs\n2\t0\tb.rs\n'
    + '\x1eBob\n1\t1\ta.rs\n1\t1\tb.rs\n1\t0\tCargo.lock\n'
    + '\x1eAda\n5\t5\ta.rs\n1\t1\tb.rs\n'
    + '\x1eAda\n1\t0\tgone.rs\n';
  const { files, links } = parseChurn(log, new Map([['a.rs', 'x'], ['b.rs', 'y'], ['Cargo.lock', 'z']]));
  assert.deepEqual([...files.keys()].sort(), ['a.rs', 'b.rs']);
  assert.equal(files.get('a.rs').changes, 3);
  assert.equal(files.get('a.rs').churn, 14);
  assert.equal(files.get('a.rs').authors.size, 2);
  assert.deepEqual(links, [{ a: 'a.rs', b: 'b.rs', n: 3 }]);
});

test('reads the normal dependencies of a manifest', () => {
  const manifest = {
    dependencies: { gtk: { package: 'gtk4', workspace: true }, serde: { workspace: true }, log: '0.4' },
    'dev-dependencies': { tempfile: '3' },
    target: { 'cfg(unix)': { dependencies: { nix: '0.30' } } },
  };
  const workspace = { gtk: { version: '0.10', package: 'gtk4' }, serde: '1' };
  assert.deepEqual([...normalDependencies(manifest, workspace)].sort(), ['gtk4', 'log', 'nix', 'serde']);
});

test('resolves the dependencies of a lock file', () => {
  const graph = lockGraph({
    package: [
      { name: 'app', version: '0.1.0', dependencies: ['dep', 'syn 2.0.0'] },
      { name: 'dep', version: '1.0.0', source: 'registry', dependencies: ['syn 1.0.0'] },
      { name: 'syn', version: '1.0.0', source: 'registry' },
      { name: 'syn', version: '2.0.0', source: 'registry' },
    ],
  });
  assert.deepEqual(graph.get('app@0.1.0'), { name: 'app', member: true, deps: ['dep@1.0.0', 'syn@2.0.0'] });
  assert.deepEqual(graph.get('dep@1.0.0').deps, ['syn@1.0.0']);
});

test('counts code, comment and blank lines', () => {
  assert.equal(language('crates/core/src/lib.rs').name, 'Rust');
  assert.equal(language('justfile').name, 'Just');
  assert.equal(language('data/icons/app.png'), null);
  const rust = '//! Docs\n\nfn a() {}\n/* one\n   two */\n// end\n';
  assert.deepEqual(countLines(rust, language('a.rs').syntax), { code: 1, comments: 4, blanks: 1 });
  const shell = '#!/usr/bin/env bash\n# comment\necho hi\n';
  assert.deepEqual(countLines(shell, language('a.sh').syntax), { code: 2, comments: 1, blanks: 0 });
});

test('reads incremental blame by commit, with the author and day of each commit', () => {
  const a = 'a'.repeat(40);
  const b = 'b'.repeat(40);
  const out = `${a} 1 1 2\nauthor Ada\nauthor-time ${Date.UTC(2026, 10, 9, 12) / 1000}\nfilename x\n`
    + `${b} 3 3 1\nauthor Bob\nauthor-time ${Date.UTC(2026, 10, 20, 12) / 1000}\nfilename x\n`
    + `${a} 4 4 3\nfilename x\n`;
  const commits = new Map();
  assert.deepEqual(parseIncremental(out, commits), { [a]: 5, [b]: 1 });
  assert.deepEqual(commits.get(a), { author: 'Ada', day: '2026-11-09' });
  assert.deepEqual(commits.get(b), { author: 'Bob', day: '2026-11-20' });
});

test('reads the coverage table of cargo llvm-cov and what a mutants part tested', async () => {
  const { parseSummary, parseWhat } = await import('./quality.mjs');
  const { summary } = await import('./fixture.mjs');
  assert.deepEqual(parseSummary(summary([['core/src/a.rs', 10, 4], ['core/src/empty.rs', 0, 0]])), {
    total: { regions: [20, 8], functions: [1, 1], lines: [10, 4], branches: [0, 0] },
    files: [
      { path: 'core/src/a.rs', lines: [10, 4], functions: [1, 1] },
      { path: 'core/src/empty.rs', lines: [0, 0], functions: [0, 0] },
    ],
  });
  assert.equal(parseSummary('error: no profile data\n'), null);
  assert.deepEqual(parseWhat('slice 8 of 12, part 2 of 4\n'), { kind: 'slice', name: 'slice 8 of 12', parts: 4 });
  assert.deepEqual(parseWhat('the lines of the core changed since 7 days ago (e656e9ec9040)\n'), {
    kind: 'changed',
    name: 'the lines of the core changed since 7 days ago (e656e9ec9040)',
  });
});
