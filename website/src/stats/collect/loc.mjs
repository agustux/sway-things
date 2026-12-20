// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// loc.json: code, comment and blank lines of the tracked text files at HEAD, per language and per area. A comment line
// is one that starts with its language's comment marker or lies in a block comment; that is close to what tokei counts,
// without its parsers.

import { git, readBlobs } from './git.mjs';
import { BINARY } from './paths.mjs';

const AREAS = [
  'crates/core',
  'crates/gui',
  'crates/cli',
  'crates/architecture',
  'crates/cli-docs',
  'website/src',
  'scripts',
  'wiki',
  'fuzz',
  'data',
  'packaging',
  '.github',
  'ci',
];

const C_LIKE = { line: ['//'], block: ['/*', '*/'] };
const HASH = { line: ['#'] };
const LANGUAGES = [
  [/\.rs$/, 'Rust', C_LIKE],
  [/\.(mjs|js|cjs)$/, 'JavaScript', C_LIKE],
  [/\.ts$/, 'TypeScript', C_LIKE],
  [/\.astro$/, 'Astro', { line: ['//'], block: ['<!--', '-->'] }],
  [/\.css$/, 'CSS', { block: ['/*', '*/'] }],
  [/\.(sh|bash)$/, 'Shell', HASH],
  [/\.py$/, 'Python', HASH],
  [/\.toml$/, 'TOML', HASH],
  [/\.ya?ml$/, 'YAML', HASH],
  [/\.json$/, 'JSON', {}],
  [/\.md$/, 'Markdown', { block: ['<!--', '-->'] }],
  [/\.(html|svg|xml)$|\.(desktop|metainfo\.xml)\.in$/, 'XML and HTML', { block: ['<!--', '-->'] }],
  [/\.(po|pot)$/, 'Gettext', HASH],
  [/\.spec$|^packaging\/debian\//, 'Packaging', HASH],
  [/(^|\/)justfile$/, 'Just', HASH],
  [/(^|\/)(Dockerfile|Containerfile)[^/]*$/, 'Dockerfile', HASH],
  [/\.(1|bash-completion|fish|zsh)$|\/completions\//, 'Man pages and completions', HASH],
];

/** The language of a path and its comment syntax; null for a file of no known language. */
export function language(path) {
  const match = LANGUAGES.find(([pattern]) => pattern.test(path));
  return match ? { name: match[1], syntax: match[2] } : null;
}

/** Code, comment and blank lines of a text in a syntax { line: [markers], block: [open, close] }. */
export function countLines(text, syntax) {
  const counts = { code: 0, comments: 0, blanks: 0 };
  const lines = text.split('\n');
  if (lines.at(-1) === '') {
    lines.pop();
  }
  let inBlock = false;
  for (const raw of lines) {
    const line = raw.trim();
    if (inBlock) {
      counts.comments++;
      inBlock = !line.includes(syntax.block[1]);
    } else if (!line) {
      counts.blanks++;
    } else if (syntax.line?.some((marker) => line.startsWith(marker)) && !line.startsWith('#!')) {
      counts.comments++;
    } else if (syntax.block && line.startsWith(syntax.block[0])) {
      counts.comments++;
      inBlock = !line.slice(syntax.block[0].length).includes(syntax.block[1]);
    } else {
      counts.code++;
    }
  }
  return counts;
}

function add(table, name, counts) {
  const row = table[name] ?? { code: 0, comments: 0, blanks: 0 };
  for (const key of ['code', 'comments', 'blanks']) {
    row[key] += counts[key];
  }
  table[name] = row;
}

export async function collect(repo) {
  const files = [];
  for (const row of (await git(repo, 'ls-tree', '-r', 'HEAD')).split('\n').filter(Boolean)) {
    const tab = row.indexOf('\t');
    const path = row.slice(tab + 1);
    const lang = language(path);
    if (lang && !BINARY.test(path)) {
      files.push({ path, blob: row.slice(0, tab).split(' ')[2], lang });
    }
  }
  const languages = {};
  const areas = Object.fromEntries(AREAS.map((a) => [a, {}]));
  let i = 0;
  await readBlobs(
    repo,
    files.map((f) => f.blob),
    (_, buffer) => {
      const { path, lang } = files[i++];
      const counts = countLines(buffer.toString('utf8'), lang.syntax);
      add(languages, lang.name, counts);
      const a = AREAS.find((prefix) => path.startsWith(`${prefix}/`));
      if (a) {
        add(areas[a], lang.name, counts);
      }
    },
  );
  return {
    languages,
    areas: Object.fromEntries(Object.entries(areas).filter(([, langs]) => Object.keys(langs).length)),
  };
}
