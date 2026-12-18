// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Every chart of /stats/, one module each, and the sections they go in. To drop a chart, delete its import and its
// file. The page shows the sections in this order and the charts of a section in the order of the list.

import kpis from './00-kpis.mjs';
import commitTypes from './04-commit-types.mjs';
import scopes from './05-scopes.mjs';
import releases from './06-releases.mjs';
import commitSize from './14-commit-size.mjs';

export const sections = [
  ['overview', 'Overview'],
  ['activity', 'Activity'],
  ['codebase', 'Codebase'],
  ['project', 'Project'],
  ['quality', 'Pull Requests and CI'],
  ['visual', 'Maps'],
];

export const charts = [
  kpis,
  commitTypes,
  scopes,
  releases,
  commitSize,
];
