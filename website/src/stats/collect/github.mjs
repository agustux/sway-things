// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// github.json: the pull requests, issues and recent workflow runs of the repository, through the GitHub CLI. In CI, gh
// reads its token from GH_TOKEN.

import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const run = promisify(execFile);

async function gh(repo, ...args) {
  const { stdout } = await run('gh', args, { cwd: repo, maxBuffer: 1 << 28, encoding: 'utf8' });
  return JSON.parse(stdout);
}

export async function collect(repo) {
  const [prs, issues, runs] = await Promise.all([
    gh(
      repo,
      'pr',
      'list',
      '--state',
      'all',
      '--limit',
      '5000',
      '--json',
      'number,title,createdAt,mergedAt,closedAt,additions,deletions,changedFiles,author',
    ),
    gh(
      repo,
      'issue',
      'list',
      '--state',
      'all',
      '--limit',
      '5000',
      '--json',
      'number,title,createdAt,closedAt,labels,author,stateReason',
    ),
    gh(repo, 'run', 'list', '--limit', '1500', '--json', 'workflowName,createdAt,updatedAt,startedAt,conclusion,event'),
  ]);
  return {
    prs: prs.map((p) => ({ ...p, author: p.author?.login ?? null })),
    issues: issues.map((i) => ({ ...i, labels: i.labels.map((l) => l.name), author: i.author?.login ?? null })),
    runs,
  };
}
