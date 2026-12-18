// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Git for the collectors: commands run with argument arrays, blobs read through one `git cat-file --batch`.

import { execFile, spawn } from 'node:child_process';
import { promisify } from 'node:util';

const run = promisify(execFile);

/** Runs git in `repo` and returns its standard output. */
export async function git(repo, ...args) {
  const { stdout } = await run('git', ['-C', repo, ...args], { maxBuffer: 1 << 30, encoding: 'utf8' });
  return stdout;
}

/**
 * Reads the blobs `shas` through one `git cat-file --batch` and calls `onBlob(sha, buffer)` for each, in order. A
 * missing blob comes as an empty buffer.
 */
export function readBlobs(repo, shas, onBlob) {
  return new Promise((resolve, reject) => {
    const child = spawn('git', ['-C', repo, 'cat-file', '--batch'], { stdio: ['pipe', 'pipe', 'inherit'] });
    let pending = Buffer.alloc(0);
    let index = 0;
    child.stdout.on('data', (chunk) => {
      pending = Buffer.concat([pending, chunk]);
      for (;;) {
        const newline = pending.indexOf(10);
        if (newline < 0) {
          return;
        }
        const header = pending.subarray(0, newline).toString().split(' ');
        if (header[1] === 'missing' || header.length < 3) {
          onBlob(shas[index++], Buffer.alloc(0));
          pending = pending.subarray(newline + 1);
          continue;
        }
        const size = Number(header[2]);
        if (pending.length < newline + 1 + size + 1) {
          return;
        }
        onBlob(shas[index++], pending.subarray(newline + 1, newline + 1 + size));
        pending = pending.subarray(newline + 1 + size + 1);
      }
    });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code !== 0) {
        reject(new Error(`git cat-file exited with ${code}`));
      } else if (index !== shas.length) {
        reject(new Error(`git cat-file returned ${index} of ${shas.length} blobs`));
      } else {
        resolve();
      }
    });
    child.stdin.end(shas.map((sha) => `${sha}\n`).join(''));
  });
}

/** Runs `task` on every item with at most `limit` at a time, and returns the results in order. */
export async function pool(items, limit, task) {
  const results = new Array(items.length);
  let next = 0;
  const worker = async () => {
    while (next < items.length) {
      const i = next++;
      results[i] = await task(items[i]);
    }
  };
  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, worker));
  return results;
}
