// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// The script of /stats/. The page already has a card per chart (src/pages/stats.astro). When a card scrolls into view,
// this loads ECharts once, the card's data files once each, and draws the chart. A chart describes its data to a
// chart kind (src/stats/kinds/), which makes the figure: the ECharts option, its table, its legend and a note. The
// legend, the note, the views and the switch to the table are HTML in the card's head. When the color scheme changes,
// every drawn chart is drawn again in the new colors.

import { charts } from './charts/index.mjs';
import { colors, theme } from './theme.mjs';
import { makeUtil } from './util.mjs';

const root = document.querySelector('.stats');
const dataUrl = '/stats/data/';
const cache = new Map();
const collected = new Set(JSON.parse(root.dataset.files ?? '[]'));

/** A data file, fetched once; null when it is missing. */
function load(name) {
  if (!collected.has(name)) {
    return Promise.resolve(null);
  }
  if (!cache.has(name)) {
    cache.set(
      name,
      fetch(`${dataUrl}${name}.json`)
        .then((response) => (response.ok ? response.json() : null))
        .catch(() => null),
    );
  }
  return cache.get(name);
}

let echarts;
let scheme = 0;
let util;

async function prepare() {
  echarts ??= await import('./echarts.mjs');
  if (!util) {
    // Canvas text uses the font as it is when drawn.
    await document.fonts.ready;
    const c = colors(root);
    scheme++;
    echarts.registerTheme(`stats-${scheme}`, theme(c));
    util = makeUtil(c, load);
  }
}

// The options every chart gets: the generated description for screen readers.
const base = (option) => ({ animationDuration: 500, aria: { enabled: true }, ...option });

let groups = 0;

/** A segmented control of short choices: native radio buttons in a fieldset, each over its label. */
function segmented(label, options, initial, onChange) {
  const group = document.createElement('fieldset');
  group.className = 'segmented';
  const legend = document.createElement('legend');
  legend.className = 'visually-hidden';
  legend.textContent = label;
  group.append(legend);
  const name = `stats-view-${++groups}`;
  for (const [value, text] of options) {
    const choice = document.createElement('label');
    const input = document.createElement('input');
    input.type = 'radio';
    input.name = name;
    input.value = value;
    input.checked = value === initial;
    choice.append(input, text);
    group.append(choice);
  }
  group.addEventListener('change', (event) => onChange(event.target.value));
  return {
    element: group,
    get disabled() {
      return group.disabled;
    },
    set disabled(value) {
      group.disabled = value;
    },
  };
}

/** A drop-down for choices too many or too long for a segmented control. */
function dropdown(label, options, initial, onChange) {
  const select = document.createElement('select');
  select.setAttribute('aria-label', label);
  for (const [value, text] of options) {
    select.add(new Option(text, value));
  }
  select.value = initial;
  select.addEventListener('change', () => onChange(select.value));
  return {
    element: select,
    get disabled() {
      return select.disabled;
    },
    set disabled(value) {
      select.disabled = value;
    },
  };
}

// Up to this many choices of this many characters in all fit a segmented control.
const SEGMENTS = 4;
const SEGMENT_CHARS = 30;

const drawn = new Map();

// Below this width, a plot is drawn compact: shorter labels, fewer of them.
const COMPACT = 480;
const isCompact = (card) => card.querySelector('.plot').clientWidth < COMPACT;

/** The table of a figure, as HTML. */
function tableElement({ head, rows }) {
  const element = document.createElement('table');
  const row = (cells, tag) => {
    const tr = document.createElement('tr');
    for (const text of cells) {
      const td = document.createElement(tag);
      td.textContent = text;
      tr.append(td);
    }
    return tr;
  };
  element.createTHead().append(row(head, 'th'));
  element.createTBody().append(...rows.map((cells) => row(cells, 'td')));
  return element;
}

/** Shows the card's chart or its table, as the switch in its head says. */
function showAs(card) {
  const state = drawn.get(card);
  const table = card.querySelector('.table');
  if (!table) {
    return;
  }
  const asTable = card.querySelector('.show-as input:checked')?.value === 'table';
  const shown = asTable && Boolean(state?.figure);
  table.hidden = !shown;
  card.querySelector('.plot').hidden = shown;
  table.replaceChildren(...(shown ? [tableElement(state.figure.table)] : []));
}

/** Fills the card's legend and note from a figure. A legend of the same series keeps its buttons, and so the focus. */
function key(card, state) {
  const legend = card.querySelector('.legend');
  const note = card.querySelector('.note');
  const items = state.figure?.legend?.items ?? [];
  const toggle = Boolean(state.figure?.legend?.toggle);
  const same = legend.dataset.names === JSON.stringify([toggle, ...items.map((item) => [item.name, item.color])]);
  if (!same) {
    legend.dataset.names = JSON.stringify([toggle, ...items.map((item) => [item.name, item.color])]);
    legend.replaceChildren(
      ...items.map((item) => {
        const element = document.createElement(toggle ? 'button' : 'span');
        element.className = 'key';
        element.style.setProperty('--key', item.color);
        element.append(document.createElement('i'), item.name);
        if (toggle) {
          element.type = 'button';
          element.addEventListener('click', () => {
            const off = state.hidden.has(item.name);
            // The last series shown stays.
            if (!off && items.every((other) => other === item || state.hidden.has(other.name))) {
              return;
            }
            state.hidden[off ? 'delete' : 'add'](item.name);
            replot(card, state, true);
          });
        }
        return element;
      }),
    );
  }
  if (toggle) {
    legend.querySelectorAll('.key').forEach((element, i) => {
      element.setAttribute('aria-pressed', String(!state.hidden.has(items[i].name)));
    });
  }
  note.textContent = state.figure?.note ?? '';
}

/** Draws the card's last figure again, as its spec and the legend say; a redraw for a new width doesn't animate. */
function replot(card, state, keepAxes, still = false) {
  const { kind, spec } = state.last;
  state.compact = isCompact(card);
  state.figure = kind(util, spec, state.hidden, { compact: state.compact });
  const option = { ...base(state.figure.option), ...(still ? { animation: false } : {}) };
  state.instance.setOption(option, keepAxes ? { replaceMerge: ['series', 'dataZoom'] } : true);
  key(card, state);
  showAs(card);
}

async function draw(card) {
  const def = charts.find((chart) => chart.id === card.id);
  if (!def) {
    return;
  }
  await prepare();
  const old = drawn.get(card);
  old?.instance?.dispose();
  const plot = card.querySelector('.plot');
  const views = card.querySelector('.views');
  const buttons = card.querySelectorAll('.show-as, .save-png');
  views.replaceChildren();
  plot.classList.remove('empty');
  plot.replaceChildren();
  // What the reader switched off stays off when the chart is drawn again.
  const state = { instance: null, figure: null, last: null, hidden: old?.hidden ?? new Set() };
  drawn.set(card, state);
  // The legend's buttons belong to the state they switch.
  delete card.querySelector('.legend').dataset.names;
  key(card, state);
  showAs(card);
  buttons.forEach((button) => (button.disabled = true));

  const data = {};
  for (const name of def.data) {
    data[name] = await load(name);
  }
  const empty = (text) => {
    state.instance?.dispose();
    state.instance = null;
    state.figure = null;
    key(card, state);
    showAs(card);
    buttons.forEach((button) => (button.disabled = true));
    plot.classList.add('empty');
    plot.textContent = text;
  };
  const missing = def.data.filter((name) => !data[name]);
  if (missing.length) {
    empty(
      missing.some((name) => name === 'github' || name === 'quality')
        ? 'No GitHub data was collected for this copy of the site'
        : 'No data was collected for this copy of the site',
    );
    return;
  }

  const ctx = {
    el: plot,
    data,
    util,
    load,
    /** Draws the chart: the kind makes the figure from the spec. */
    plot(kind, spec) {
      // A view with data after one without: the note goes before the chart comes back.
      if (plot.classList.contains('empty')) {
        plot.classList.remove('empty');
        plot.replaceChildren();
      }
      state.instance ??= echarts.init(plot, `stats-${scheme}`, { renderer: 'canvas' });
      state.last = { kind, spec };
      replot(card, state, false);
      buttons.forEach((button) => (button.disabled = false));
      return state.instance;
    },
    /** A choice in the card's head; onChange(value) runs on every change. */
    select(options, onChange, initial = options[0][0]) {
      const label = `${def.title}: view`;
      const short = options.length <= SEGMENTS && options.reduce((n, [, text]) => n + text.length, 0) <= SEGMENT_CHARS;
      const control = (short ? segmented : dropdown)(label, options, initial, onChange);
      views.append(control.element);
      return control;
    },
    empty,
  };
  try {
    await def.render(ctx);
  } catch (error) {
    console.error(def.id, error);
    empty('This chart couldn’t be drawn');
  }
}

/** The chart as a PNG, with its title, legend and note above it as on the page. */
async function savePng(card) {
  const state = drawn.get(card);
  if (!state?.instance) {
    return;
  }
  const ratio = 2;
  const image = new Image();
  image.src = state.instance.getDataURL({ type: 'png', pixelRatio: ratio, backgroundColor: util.SURFACE });
  await image.decode();
  const pad = 20 * ratio;
  const font = (size, weight = 400) => `${weight} ${size * ratio}px ${util.FONT}`;
  const canvas = document.createElement('canvas');
  const g = canvas.getContext('2d');
  const width = image.width + 2 * pad;
  // The legend wraps like on the page.
  g.font = font(12);
  const items = state.figure?.legend?.items.filter((item) => !item.hidden) ?? [];
  const rows = [[]];
  let x = 0;
  for (const item of items) {
    const w = (16 + 14) * ratio + g.measureText(item.name).width;
    if (x + w > image.width && rows.at(-1).length) {
      rows.push([]);
      x = 0;
    }
    rows.at(-1).push({ ...item, x });
    x += w;
  }
  const note = state.figure?.note;
  const line = 20 * ratio;
  const head = pad + 24 * ratio + (items.length ? rows.length * line : 0) + (note ? line : 0) + 8 * ratio;
  canvas.width = width;
  canvas.height = head + image.height + pad;
  g.fillStyle = util.SURFACE;
  g.fillRect(0, 0, canvas.width, canvas.height);
  g.textBaseline = 'middle';
  g.fillStyle = util.TEXT;
  g.font = font(16, 600);
  g.fillText(card.querySelector('h3').textContent, pad, pad + 10 * ratio);
  let y = pad + 24 * ratio + line / 2;
  g.font = font(12);
  if (items.length) {
    for (const row of rows) {
      for (const item of row) {
        g.fillStyle = item.color;
        g.beginPath();
        g.roundRect(pad + item.x, y - 5 * ratio, 10 * ratio, 10 * ratio, 3 * ratio);
        g.fill();
        g.fillStyle = util.TEXT2;
        g.fillText(item.name, pad + item.x + 16 * ratio, y);
      }
      y += line;
    }
  }
  if (note) {
    g.fillStyle = util.TEXT2;
    g.fillText(note, pad, y);
  }
  g.drawImage(image, pad, head);
  const link = document.createElement('a');
  link.href = canvas.toDataURL('image/png');
  link.download = `sway-things-${card.id}.png`;
  link.click();
}

for (const card of root.querySelectorAll('.card')) {
  card.querySelector('.show-as')?.addEventListener('change', () => showAs(card));
  card.querySelector('.save-png')?.addEventListener('click', () => savePng(card));
}

for (const plot of root.querySelectorAll('.plot')) {
  new ResizeObserver(() => {
    const card = plot.closest('.card');
    const state = drawn.get(card);
    if (!state?.instance || plot.hidden) {
      return;
    }
    state.instance.resize();
    // Across the width where the labels change, the chart is drawn again.
    if (state.last && isCompact(card) !== state.compact) {
      replot(card, state, false, true);
    }
  }).observe(plot);
}

const observer = new IntersectionObserver((entries) => {
  for (const entry of entries) {
    if (entry.isIntersecting) {
      observer.unobserve(entry.target);
      draw(entry.target);
    }
  }
}, { rootMargin: '400px' });
for (const card of root.querySelectorAll('.card')) {
  observer.observe(card);
}

matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
  util = null;
  for (const card of drawn.keys()) {
    draw(card);
  }
});

load('meta').then((meta) => {
  const out = document.getElementById('stats-meta');
  if (meta && out) {
    const when = new Date(meta.collected).toLocaleString('en', { dateStyle: 'medium', timeStyle: 'short' });
    out.textContent = `Collected ${when} at ${meta.head}`;
  }
});
