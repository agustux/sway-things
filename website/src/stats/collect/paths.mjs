// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// What a tracked path is: generated or binary, its kind and its area, and the parts of a commit subject.

/** Files a tool writes: lock files, the translation template, man pages, completions and the golden fixtures. */
export const GENERATED =
  /(^|\/)(Cargo\.lock|package-lock\.json)$|^po\/.*\.pot$|^data\/(man|completions)\/|^ci\/integration\//;
export const BINARY = /\.(png|jpe?g|webp|gif|ico|woff2?|ttf|otf|pdf|avif)$/i;

/** The kind of a tracked file, for the stacked charts: code, tests, docs, tooling, other or generated. */
export function category(path) {
  if (GENERATED.test(path)) {
    return 'generated';
  }
  if (path.endsWith('.md')) {
    return 'docs';
  }
  if (path.endsWith('.rs')) {
    const name = path.slice(path.lastIndexOf('/') + 1);
    if (path.includes('/tests/') || name === 'tests.rs' || name === 'test.rs' || name.endsWith('_tests.rs')) {
      return 'tests';
    }
    return 'code';
  }
  if (/^(\.github\/|scripts\/|ci\/|tools\/|justfile)/.test(path)) {
    return 'tooling';
  }
  return 'other';
}

/** The top-level area of a path: the crate for crates/, else the first directory, (root) for a file at the top. */
export function area(path) {
  const parts = path.split('/');
  if (parts[0] === 'crates' && parts.length > 2) {
    return parts[1];
  }
  return parts.length > 1 ? parts[0] : '(root)';
}

const CONVENTIONAL = /^(?<type>[a-z]+)(\((?<scope>[^)]*)\))?(?<bang>!)?: /;

/** The type, scope and breaking mark of a Conventional Commits subject; nulls when it isn't one. */
export function conventional(subject) {
  const match = CONVENTIONAL.exec(subject);
  return {
    type: match ? match.groups.type : null,
    scope: (match && match.groups.scope) || null,
    breaking: Boolean(match && match.groups.bang),
  };
}

/** Lines of a text: newlines, as `wc -l` counts them. */
export function lineCount(text) {
  let n = 0;
  for (let i = text.indexOf('\n'); i >= 0; i = text.indexOf('\n', i + 1)) {
    n++;
  }
  return n;
}
