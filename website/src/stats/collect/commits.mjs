// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// commits.json: one row per commit that isn't a merge, oldest first. releases.json: the tags with their size.

import { git } from './git.mjs';
import { conventional, GENERATED } from './paths.mjs';

const RECORD = '\x1e';
const FIELD = '\x1f';
const EMPTY_TREE = '4b825dc642cb6eb9a060e54bf8d69288fbee4904';

/** The lines added and deleted in `git … --numstat` output, all and without generated files. */
export function numstat(body) {
  const sum = { add: 0, del: 0, addSrc: 0, delSrc: 0, files: 0 };
  for (const line of body.split('\n')) {
    const parts = line.split('\t');
    if (parts.length !== 3) {
      continue;
    }
    // Binary files show "-" for both counts.
    const add = Number(parts[0]) || 0;
    const del = Number(parts[1]) || 0;
    sum.files++;
    sum.add += add;
    sum.del += del;
    if (!GENERATED.test(parts[2])) {
      sum.addSrc += add;
      sum.delSrc += del;
    }
  }
  return sum;
}

/** The rows of `git log --numstat --format=<RECORD>%H<FIELD>%aI<FIELD>%an<FIELD>%s`, oldest first. */
export function parseLog(out) {
  return out
    .split(RECORD)
    .slice(1)
    .map((chunk) => {
      const newline = chunk.indexOf('\n');
      const head = newline < 0 ? chunk : chunk.slice(0, newline);
      const [sha, date, author, subject] = head.split(FIELD);
      const { add, del, addSrc, delSrc, files } = numstat(newline < 0 ? '' : chunk.slice(newline + 1));
      return {
        h: sha.slice(0, 8),
        t: date,
        a: author,
        s: subject,
        ...conventional(subject),
        add,
        del,
        addSrc,
        delSrc,
        files,
      };
    })
    .reverse();
}

export async function collect(repo) {
  const log = await git(
    repo,
    'log',
    '--no-merges',
    '--no-renames',
    '--numstat',
    `--format=${RECORD}%H${FIELD}%aI${FIELD}%an${FIELD}%s`,
  );

  const releases = [];
  const refs = await git(
    repo,
    'for-each-ref',
    'refs/tags',
    '--sort=creatordate',
    '--format=%(refname:short)\t%(creatordate:iso-strict)',
  );
  let previous = null;
  for (const line of refs.split('\n').filter(Boolean)) {
    const [tag, date] = line.split('\t');
    const range = previous ? `${previous}..${tag}` : tag;
    const commits = Number((await git(repo, 'rev-list', '--count', '--no-merges', range)).trim());
    const { addSrc, delSrc } = numstat(await git(repo, 'diff', '--numstat', previous ?? EMPTY_TREE, tag));
    releases.push({ tag, date, commits, add: addSrc, del: delSrc });
    previous = tag;
  }
  return { commits: parseLog(log), releases };
}
