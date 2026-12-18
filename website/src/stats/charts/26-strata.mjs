// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

import { areas } from '../kinds/areas.mjs';

// A period is offered once the history spans at least two of it; a week always is.
const PERIODS = [
  ['week', 'Week', (day, U) => U.week(day)],
  ['month', 'Month', (day) => day.slice(0, 7)],
  ['quarter', 'Quarter', (day) => `${day.slice(0, 4)}-Q${Math.ceil(Number(day.slice(5, 7)) / 3)}`],
  ['year', 'Year', (day) => day.slice(0, 4)],
];
// The finest period with at most this many layers is shown first.
const MAX_LAYERS = 30;
const TOP_AUTHORS = 7;

export default {
  id: 'strata',
  section: 'visual',
  height: 560,
  wide: true,
  title: 'Strata',
  description:
    'The lines alive at every commit on main, layered by when they were written or by who wrote them. Generated files are left out. Hold Ctrl and scroll to zoom, or drag the slider.',
  // The chart follows this tool, whose method and look it takes over.
  credit: { name: 'strata', href: 'https://github.com/czechbol/strata' },
  data: ['strata'],
  render(ctx) {
    const U = ctx.util;
    const { days, authors, samples } = ctx.data.strata;
    let view = 'age';
    const periods = PERIODS.filter(([, , keyOf], i) => i === 0 || new Set(days.map((d) => keyOf(d, U))).size >= 2);
    const layerCount = (keyOf) => new Set(days.map((d) => keyOf(d, U))).size;
    let period = (periods.find(([, , keyOf]) => layerCount(keyOf) <= MAX_LAYERS) ?? periods.at(-1))[0];

    const layersByAge = () => {
      const periodOf = PERIODS.find(([id]) => id === period)[2];
      const keyOf = days.map((day) => periodOf(day, U));
      const keys = [...new Set(keyOf)].sort();
      const colors = U.blend(U.SERIES[0], U.SERIES[1], keys.length);
      return keys.map((key, i) => ({
        name: key,
        color: colors[i],
        values: samples.map((s) => s.d.reduce((sum, [d, n]) => sum + (keyOf[d] === key ? n : 0), 0)),
      }));
    };

    const layersByAuthor = () => {
      const last = new Map(samples.at(-1).a);
      const order = authors.map((_, i) => i).sort((a, b) => (last.get(b) ?? 0) - (last.get(a) ?? 0));
      const top = order.slice(0, TOP_AUTHORS);
      const rest = new Set(order.slice(TOP_AUTHORS));
      const layers = top.map((a, i) => ({
        name: authors[a],
        color: U.SERIES[i],
        values: samples.map((s) => s.a.find(([x]) => x === a)?.[1] ?? 0),
      }));
      if (rest.size) {
        layers.push({
          name: 'other',
          color: U.OTHER,
          values: samples.map((s) => s.a.reduce((sum, [a, n]) => sum + (rest.has(a) ? n : 0), 0)),
        });
      }
      return layers;
    };

    const draw = () => {
      // The biggest author or the oldest period at the bottom.
      const layers = view === 'age' ? layersByAge() : layersByAuthor();
      ctx.plot(areas, {
        x: samples.map((s) => s.t),
        layers,
        zoom: true,
        head: 'commit',
        // By age, the layers run from blue to orange: the two ends name it.
        legend: view === 'age'
          ? {
            toggle: false,
            items: [
              { name: `oldest, ${layers[0].name}`, color: layers[0].color },
              { name: `newest, ${layers.at(-1).name}`, color: layers.at(-1).color },
            ],
          }
          : undefined,
        tooltip: (j) => ({ sub: samples[j].h }),
      });
    };

    ctx.select([['age', 'By age'], ['author', 'By author']], (v) => {
      view = v;
      periodSelect.disabled = v !== 'age';
      draw();
    });
    const periodSelect = ctx.select(periods.map(([id, label]) => [id, label]), (v) => {
      period = v;
      draw();
    }, period);
    draw();
  },
};
