// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// Every chart of /stats/, one module each, and the sections they go in. To drop a chart, delete its import and its
// file. The page shows the sections in this order and the charts of a section in the order of the list.

import kpis from './00-kpis.mjs';
import loc from './01-loc.mjs';
import commitTypes from './04-commit-types.mjs';
import scopes from './05-scopes.mjs';
import releases from './06-releases.mjs';
import catalog from './07-catalog.mjs';
import catalogBurnup from './08-catalog-burnup.mjs';
import settingsGrowth from './09-settings-growth.mjs';
import strings from './10-strings.mjs';
import composition from './11-composition.mjs';
import hotspots from './12-hotspots.mjs';
import coupling from './13-coupling.mjs';
import commitSize from './14-commit-size.mjs';
import prLeadTime from './15-pr-lead-time.mjs';
import prsPerWeek from './16-prs-per-week.mjs';
import openIssues from './17-open-issues.mjs';
import ciDuration from './18-ci-duration.mjs';
import ciPassRate from './19-ci-pass-rate.mjs';
import tests from './20-tests.mjs';
import deps from './21-deps.mjs';
import depsGrowth from './22-deps-growth.mjs';
import coverageTrend from './23-coverage-trend.mjs';
import coverageAreas from './24-coverage-areas.mjs';
import coverageFiles from './25-coverage-files.mjs';
import strata from './26-strata.mjs';
import mutants from './27-mutants.mjs';

export const sections = [
  ['overview', 'Overview'],
  ['activity', 'Activity'],
  ['codebase', 'Codebase'],
  ['project', 'Project'],
  ['quality', 'Pull Requests and CI'],
  ['test-quality', 'Tests'],
  ['visual', 'Maps'],
];

export const charts = [
  kpis,
  loc,
  commitTypes,
  scopes,
  releases,
  catalog,
  catalogBurnup,
  settingsGrowth,
  strings,
  composition,
  hotspots,
  coupling,
  commitSize,
  prLeadTime,
  prsPerWeek,
  openIssues,
  ciDuration,
  ciPassRate,
  tests,
  deps,
  depsGrowth,
  coverageTrend,
  coverageAreas,
  coverageFiles,
  strata,
  mutants,
];
