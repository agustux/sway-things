// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// For the tests only: a small git repository with known history, and a stand-in for gh that answers with known pull
// requests, issues and workflow runs, and the artifacts of the weekly Test Quality runs.
//
// main, first parent (with a submodule at vendor/sub from C1 on):  C1 (Ada, Nov 2) → C2 (Bob, Nov 3, v0.1.0) → M (merge of C3, Nov 11, v0.2.0) → C4 (Bob, Nov 12)
//                      → C5 (Ada, Nov 12)
// topic:               C3 (Ada, Nov 10), merged by M

import { execFileSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';

export const CARGO_TOML = `[workspace]
members = ["crates/core"]

[workspace.dependencies]
serde = "1"
`;

export const CORE_TOML = `[package]
name = "sway-things-core"
version = "0.1.0"

[dependencies]
serde = { workspace = true }
log = "0.4"

[dev-dependencies]
tempfile = "3"
`;

const registry = (name) => `name = "${name}"\nversion = "1.0.0"\nsource = "registry+https://example.org/index"\n`;

export const CARGO_LOCK = `version = 4

[[package]]
name = "log"
version = "0.4.0"
source = "registry+https://example.org/index"

[[package]]
${registry('serde')}dependencies = [
 "serde_derive",
]

[[package]]
${registry('serde_derive')}
[[package]]
name = "sway-things-core"
version = "0.1.0"
dependencies = [
 "log",
 "serde",
 "tempfile",
]

[[package]]
${registry('tempfile')}`;

const CATALOG = (second) => `# Feature Catalog

## Status legend

- [x] not an item

## Devices

### Mouse & Touchpad

- [x] 🟢 Pointer speed
- [${second}] 🔴 Gestures
`;

const POT = (...ids) => `# Template\nmsgid ""\nmsgstr ""\n${ids.map((id) => `\nmsgid "${id}"\nmsgstr ""\n`).join('')}`;

const PRS = [
  {
    number: 1,
    title: 'Start <b>the</b> core',
    createdAt: '2026-11-02T10:00:00Z',
    mergedAt: '2026-11-02T12:00:00Z',
    closedAt: '2026-11-02T12:00:00Z',
    additions: 10,
    deletions: 0,
    changedFiles: 3,
    author: { login: 'ada' },
  },
  {
    number: 2,
    title: 'Open',
    createdAt: '2026-11-03T10:00:00Z',
    mergedAt: null,
    closedAt: null,
    additions: 1,
    deletions: 1,
    changedFiles: 1,
    author: null,
  },
];
const ISSUES = [
  {
    number: 3,
    title: 'Bug',
    createdAt: '2026-11-02T09:00:00Z',
    closedAt: '2026-11-04T09:00:00Z',
    labels: [{ name: 'bug' }],
    author: { login: 'bob' },
    stateReason: 'COMPLETED',
  },
  {
    number: 4,
    title: 'Idea',
    createdAt: '2026-11-05T09:00:00Z',
    closedAt: null,
    labels: [],
    author: { login: 'ada' },
    stateReason: null,
  },
];
const RUNS = [
  ['CI', '2026-11-02T10:00:00Z', '2026-11-02T10:10:00Z', 'success'],
  ['CI', '2026-11-02T11:00:00Z', '2026-11-02T11:20:00Z', 'success'],
  ['CI', '2026-11-03T10:00:00Z', '2026-11-03T10:05:00Z', 'failure'],
  ['Website', '2026-11-03T10:00:00Z', '2026-11-03T10:02:00Z', 'success'],
  ['Website', '2026-11-04T10:00:00Z', '2026-11-04T10:01:00Z', 'cancelled'],
  ['Website', '2026-11-05T10:00:00Z', null, null],
].map(([workflowName, startedAt, updatedAt, conclusion]) => ({
  workflowName,
  createdAt: startedAt,
  startedAt,
  updatedAt,
  conclusion,
  event: 'push',
}));

/** What the gh stand-in answers, by its first argument. */
export const GITHUB = { pr: PRS, issue: ISSUES, run: RUNS };

/** The table of `cargo llvm-cov report --summary-only` for files of [path, lines, missed lines], with a total. */
export function summary(files) {
  const row = (name, lines, missed) => {
    const cover = lines ? `${((100 * (lines - missed)) / lines).toFixed(2)}%` : '-';
    // Regions and functions follow the lines: twice and a tenth of them.
    const counts = [2 * lines, 2 * missed, cover, Math.ceil(lines / 10), Math.ceil(missed / 10), cover];
    return [name, ...counts, lines, missed, cover, 0, 0, '-'].join('  ');
  };
  const sum = (i) => files.reduce((n, f) => n + f[i], 0);
  return [
    'Filename  Regions  Missed Regions  Cover  Functions  Missed Functions  Executed  Lines  Missed Lines  Cover  Branches  Missed Branches  Cover',
    '-'.repeat(40),
    ...files.map((f) => row(...f)),
    '-'.repeat(40),
    row('TOTAL', sum(1), sum(2)),
    '',
  ].join('\n');
}

const mutants = (what, caught, missed, timeout, unviable) => ({
  what: `${what}\n`,
  'mutants.out/outcomes.json': JSON.stringify({
    total_mutants: caught + missed + timeout + unviable,
    caught,
    missed,
    timeout,
    unviable,
    success: 0,
  }),
});

/**
 * The runs of the weekly Test Quality workflow and their artifacts, as path → content. The first run's artifacts have
 * expired. The second measured coverage, tested two of the four parts of a slice and the changed lines. The third had
 * a failing test and tested one part.
 */
export const QUALITY = {
  runs: [
    { databaseId: 100, createdAt: '2026-11-01T01:41:00Z', headSha: 'a'.repeat(40) },
    { databaseId: 101, createdAt: '2026-11-08T01:41:00Z', headSha: 'b'.repeat(40) },
    { databaseId: 102, createdAt: '2026-11-15T01:41:00Z', headSha: 'c'.repeat(40) },
  ],
  artifacts: {
    100: { coverage: null },
    101: {
      coverage: {
        'summary.txt': summary([['core/src/lib.rs', 100, 20], ['gui/src/app.rs', 50, 40], ['cli/src/main.rs', 30, 0]]),
      },
      'mutants-slice-0': mutants('slice 1 of 12, part 1 of 4', 10, 2, 0, 1),
      'mutants-slice-1': mutants('slice 1 of 12, part 2 of 4', 5, 1, 1, 0),
      'mutants-changed': mutants('the lines of the core changed since 7 days ago (abc)', 3, 1, 0, 2),
      'website-build': { 'index.html': '' },
    },
    102: {
      coverage: {
        'summary.txt': summary([
          ['cli/src/main.rs', 30, 0],
          ['core/src/lib.rs', 100, 10],
          ['core/src/registry/mouse.rs', 40, 20],
          ['gui/src/app.rs', 60, 30],
        ]),
        failed: 'a test failed\n',
      },
      'mutants-slice-2': mutants('slice 2 of 12, part 3 of 4', 7, 3, 0, 0),
    },
  },
};

/**
 * The gh stand-in, run as a script of its own: `pr`, `issue` and `run list` print their answers, `run list --workflow`
 * the weekly runs, `api` the artifacts of a run and `run download` writes one. With STATS_FIXTURE_GH_FAILS set, it
 * fails; with STATS_FIXTURE_GH_LOG set, it adds a line to that file for every download.
 */
function standIn(answers, quality) {
  const fs = require('node:fs');
  const path = require('node:path');
  const [command, sub, ...args] = process.argv.slice(2);
  const option = (name) => args[args.indexOf(name) + 1];
  if (process.env.STATS_FIXTURE_GH_FAILS) {
    process.exit(1);
  }
  if (command === 'api') {
    const id = /runs\/(\d+)\/artifacts/.exec(sub)[1];
    const artifacts = Object.entries(quality.artifacts[id] ?? {}).map(([name, files]) => ({ name, expired: !files }));
    process.stdout.write(JSON.stringify({ artifacts }));
  } else if (command === 'run' && sub === 'download') {
    const files = quality.artifacts[args[0]][option('--name')];
    for (const [file, content] of Object.entries(files)) {
      fs.mkdirSync(path.dirname(path.join(option('--dir'), file)), { recursive: true });
      fs.writeFileSync(path.join(option('--dir'), file), content);
    }
    if (process.env.STATS_FIXTURE_GH_LOG) {
      fs.appendFileSync(process.env.STATS_FIXTURE_GH_LOG, `${args[0]} ${option('--name')}\n`);
    }
  } else if (command === 'run' && args.includes('--workflow')) {
    process.stdout.write(JSON.stringify(quality.runs));
  } else if (answers[command]) {
    process.stdout.write(JSON.stringify(answers[command]));
  } else {
    process.exit(1);
  }
}

/** Makes the repository and a directory with the gh stand-in; returns their paths and a function that removes both. */
export function makeFixture() {
  const root = mkdtempSync(join(tmpdir(), 'stats-fixture-'));
  const repo = join(root, 'repo');
  const bin = join(root, 'bin');
  mkdirSync(repo);
  mkdirSync(bin);

  const env = (who, date) => ({
    ...process.env,
    GIT_AUTHOR_NAME: who,
    GIT_AUTHOR_EMAIL: `${who.toLowerCase()}@example.org`,
    GIT_AUTHOR_DATE: date,
    GIT_COMMITTER_NAME: who,
    GIT_COMMITTER_EMAIL: `${who.toLowerCase()}@example.org`,
    GIT_COMMITTER_DATE: date,
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
  });
  const git = (who, date, ...args) =>
    execFileSync('git', ['-C', repo, '-c', 'commit.gpgsign=false', '-c', 'tag.gpgsign=false', ...args], {
      env: env(who, date),
      stdio: 'pipe',
    });
  const put = (files) => {
    for (const [path, content] of Object.entries(files)) {
      mkdirSync(dirname(join(repo, path)), { recursive: true });
      writeFileSync(join(repo, path), content);
    }
  };
  const commit = (who, date, subject, files) => {
    put(files);
    git(who, date, 'add', '--', ...Object.keys(files));
    git(who, date, 'commit', '-q', '-m', subject);
  };

  git('Ada', '2026-11-02T10:00:00+01:00', 'init', '-q', '-b', 'main');
  // A submodule, which the collectors pass over: its entry in the tree is a commit, not a blob.
  git(
    'Ada',
    '2026-11-02T10:00:00+01:00',
    'update-index',
    '--add',
    '--cacheinfo',
    `160000,${'1'.repeat(40)},vendor/sub`,
  );
  commit('Ada', '2026-11-02T10:00:00+01:00', 'feat(core): start the core', {
    'Cargo.toml': CARGO_TOML,
    'Cargo.lock': CARGO_LOCK,
    'crates/core/Cargo.toml': CORE_TOML,
    'crates/core/src/lib.rs': '//! Core\n\npub fn a() {}\n\n#[test]\nfn t() {}\n',
    'wiki/Feature-Catalog.md': CATALOG(' '),
    'po/sway-things.pot': POT('One'),
    'data/icon.png': Buffer.from([0x89, 0x50, 0x4e, 0x47, 0, 1, 2, 3]),
  });
  commit('Bob', '2026-11-03T11:00:00+01:00', 'fix(core)!: count right', {
    'crates/core/src/lib.rs': '//! Core\n\npub fn a() {}\npub fn b() {}\n\n#[test]\nfn t() {}\n',
    'crates/core/src/registry/mouse.rs': 'Setting::toggle(\nSetting::choice(\n',
    'po/sway-things.pot': POT('One', 'Two'),
  });
  git('Bob', '2026-11-03T11:00:00+01:00', 'tag', 'v0.1.0');
  git('Ada', '2026-11-10T09:00:00+01:00', 'switch', '-q', '-c', 'topic');
  commit('Ada', '2026-11-10T09:00:00+01:00', 'docs: describe the fixture', {
    'README.md': '# Fixture\n',
    'wiki/Feature-Catalog.md': CATALOG('x'),
  });
  git('Ada', '2026-11-11T09:00:00+01:00', 'switch', '-q', 'main');
  git('Ada', '2026-11-11T09:00:00+01:00', 'merge', '-q', '--no-ff', '-m', 'Merge branch topic', 'topic');
  git('Ada', '2026-11-11T09:00:00+01:00', 'tag', 'v0.2.0');
  commit('Bob', '2026-11-12T10:00:00+01:00', 'feat(mouse): add a third', {
    'crates/core/src/lib.rs': '//! Core\n\npub fn a() {}\npub fn b() {}\npub fn c() {}\n\n#[test]\nfn t() {}\n',
    'crates/core/src/registry/mouse.rs': 'Setting::toggle(\nSetting::choice(\nSetting::text(\n',
  });
  commit('Ada', '2026-11-12T15:00:00+01:00', 'refactor(mouse): tidy', {
    'crates/core/src/lib.rs': '//! Core\n\npub fn a() {}\npub fn b() {}\npub fn d() {}\n\n#[test]\nfn t() {}\n',
    'crates/core/src/registry/mouse.rs': 'Setting::toggle(\nSetting::choice(\nSetting::list(\n',
  });

  const gh = join(bin, 'gh');
  writeFileSync(gh, `#!/usr/bin/env node\n(${standIn})(${JSON.stringify(GITHUB)}, ${JSON.stringify(QUALITY)});\n`);
  chmodSync(gh, 0o755);

  return {
    root,
    repo,
    bin,
    cacheDir: join(root, 'cache'),
    out: join(root, 'out'),
    remove: () => rmSync(root, { recursive: true, force: true }),
  };
}
