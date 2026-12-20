// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// deps.json: the direct dependencies of the shipped crates and how many crates each pulls in, from the manifests and
// Cargo.lock at HEAD. Cargo.lock doesn't say which kind a dependency is: the manifests tell the normal dependencies of
// the shipped crates apart, below them the build dependencies count too.

import { parse } from 'smol-toml';

import { git } from './git.mjs';

const SHIPPED = { 'sway-things-core': 'crates/core', 'sway-things-cli': 'crates/cli', 'sway-things-gui': 'crates/gui' };

/** The package names of the normal dependencies a manifest declares, renames resolved, the platform ones included. */
export function normalDependencies(manifest, workspace) {
  const tables = [manifest.dependencies ?? {}];
  for (const target of Object.values(manifest.target ?? {})) {
    tables.push(target.dependencies ?? {});
  }
  const names = new Set();
  for (const table of tables) {
    for (const [key, spec] of Object.entries(table)) {
      const inherited = typeof spec === 'object' && spec.workspace ? workspace[key] : undefined;
      const package_ = (typeof spec === 'object' && spec.package)
        || (typeof inherited === 'object' && inherited.package)
        || key;
      names.add(package_);
    }
  }
  return names;
}

/** The packages of a Cargo.lock as a graph: id → { name, member, deps: [id] }. Members are those without a source. */
export function lockGraph(lock) {
  const packages = lock.package ?? [];
  const byName = new Map();
  for (const p of packages) {
    byName.set(p.name, [...(byName.get(p.name) ?? []), p]);
  }
  const id = (p) => `${p.name}@${p.version}`;
  // A dependency is "name", or "name version" when several versions are locked, maybe followed by its source.
  const resolve = (entry) => {
    const [name, version] = entry.split(' ');
    const candidates = byName.get(name) ?? [];
    const p = version ? candidates.find((c) => c.version === version) : candidates[0];
    return p ? id(p) : null;
  };
  const graph = new Map();
  for (const p of packages) {
    graph.set(id(p), {
      name: p.name,
      member: !p.source,
      deps: (p.dependencies ?? []).map(resolve).filter(Boolean),
    });
  }
  return graph;
}

function closure(graph, root) {
  const seen = new Set();
  const stack = [root];
  while (stack.length) {
    for (const dep of graph.get(stack.pop())?.deps ?? []) {
      if (!seen.has(dep)) {
        seen.add(dep);
        stack.push(dep);
      }
    }
  }
  return seen;
}

export async function collect(repo) {
  const show = async (path) => parse(await git(repo, 'show', `HEAD:${path}`));
  const workspace = (await show('Cargo.toml')).workspace?.dependencies ?? {};
  const graph = lockGraph(await show('Cargo.lock'));
  const members = new Set([...graph].filter(([, p]) => p.member).map(([id]) => id));
  const outside = (ids) => [...ids].filter((id) => !members.has(id));

  const direct = new Map();
  const shipped = [];
  for (const [name, dir] of Object.entries(SHIPPED)) {
    const root = [...members].find((id) => graph.get(id).name === name);
    if (!root) {
      continue;
    }
    shipped.push(root);
    const normal = normalDependencies(await show(`${dir}/Cargo.toml`), workspace);
    for (const dep of graph.get(root).deps) {
      if (!members.has(dep) && normal.has(graph.get(dep).name)) {
        direct.set(dep, [...(direct.get(dep) ?? []), name]);
      }
    }
  }

  const total = new Set();
  for (const dep of direct.keys()) {
    total.add(dep);
    for (const below of outside(closure(graph, dep))) {
      total.add(below);
    }
  }
  const rows = [...direct].map(([dep, users]) => ({
    name: graph.get(dep).name,
    transitive: outside(closure(graph, dep)).length,
    users: users.sort(),
  }));
  rows.sort((a, b) => b.transitive - a.transitive || a.name.localeCompare(b.name));
  return { direct: rows, total: total.size, inLock: graph.size - members.size };
}
