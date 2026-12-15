// League builder (laid out as Apex Commentator's): the saved leagues down the side, and the
// league open on tabs: its drivers (roster), classes, points and details. Leagues are built
// from the session you are in, started blank, or imported (Apex Overlays or Apex
// Commentator files). Applied live to every overlay.

import { classBadge } from '../lib/classBadges';
import { h } from '../lib/dom';
import type { ClassRules, DriverOverride, League, LeagueClass, PointsConfig } from '../lib/types';
import { flagEmoji } from '../overlays/common';
import { showFlagCodes } from './flagCodes';
import { fromCommentator, isCommentatorLeague } from './leagueImport';
import type { Page } from './pages';
import { download, save, state, uid, upload } from './state';
import { colourInput } from './colorPicker';
import * as csv from './signupCsv';
import { arrowNav, csvDialog, pickFile, teamsFromFile, teamsOf } from './teams';

let selected = '';

/** A roster's "—" in the Class column: no class at all (as league::NO_CLASS in the app). */
export const NO_CLASS = '-';

/** The league being edited (shared with the Team builder). */
export const selectedLeague = () => selected;
export function selectLeague(id: string) {
  selected = id;
}

const RULES: [keyof ClassRules, string, 'num' | 'text', string][] = [
  ['carNumbers', 'Car numbers', 'text', '1, 7, 42'],
  ['customerIds', 'iRacing customer IDs', 'num', '123456, 234567'],
  ['driverNames', 'Driver names', 'text', 'Max*, *Smith'],
  ['teamNames', 'Team names', 'text', '*Racing Academy*'],
  ['carNames', 'Car names', 'text', 'Porsche 911*, *GT3*'],
  ['carIds', 'iRacing car IDs', 'num', '169, 173'],
  ['iracingClassIds', 'iRacing class IDs', 'num', '4083'],
];

const PALETTE = ['#ff4d6d', '#3fa7ff', '#ffd23f', '#3ddc84', '#b26bff', '#ff8c42', '#2ee6d6', '#f2f4f8'];

const POINT_PRESETS: [string, number[]][] = [
  ['F1 (top 10)', [25, 18, 15, 12, 10, 8, 6, 4, 2, 1]],
  ['F1 sprint (top 8)', [8, 7, 6, 5, 4, 3, 2, 1]],
  ['MotoGP (top 15)', [25, 20, 16, 13, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1]],
  ['IndyCar (top 25)', [50, 40, 35, 32, 30, 28, 26, 24, 22, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5]],
  ['Linear 30 → 1', Array.from({ length: 30 }, (_, i) => 30 - i)],
];

const emptyRules = (): ClassRules => ({ carIds: [], carNames: [], carNumbers: [], customerIds: [], teamNames: [], driverNames: [], iracingClassIds: [], iracingClassNames: [] });
const emptyPoints = (): PointsConfig => ({
  table: [],
  defaultPoints: 0,
  basis: 'class',
  fastestLapBonus: 0,
  poleBonus: 0,
  lapLedBonus: 0,
  mostLapsLedBonus: 0,
  finishBonus: 0,
  systemName: '',
  description: '',
});
const newLeague = (name: string): League => ({
  id: uid('league'),
  name,
  classes: [],
  driverOverrides: [],
  fallback: 'iracing',
  iracingLeagueId: 0,
  seasonId: 0,
  seasonName: '',
  points: emptyPoints(),
  seasonPoints: [],
  importedAt: '',
  stripNameClass: false,
  showUnclassed: false,
  teams: [],
});

function btn(label: string, fn: () => void, cls = '') {
  const b = h('button', cls, label);
  b.onclick = (e) => {
    e.preventDefault();
    fn();
  };
  return b;
}

function labeled(label: string, el: HTMLElement, help?: string) {
  const r = h('label', 'field');
  const l = h('span', 'field-label', label);
  if (help) l.append(h('small', 'help', help));
  r.append(l, el);
  return r;
}

function listInput(value: (string | number)[], kind: 'num' | 'text', placeholder: string, onChange: (v: (string | number)[]) => void) {
  const i = h('input');
  i.value = value.join(', ');
  i.placeholder = placeholder;
  i.oninput = () => {
    const parts = i.value
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    onChange(kind === 'num' ? parts.map(Number).filter(Number.isFinite) : parts);
  };
  return i;
}

/**
 * A league from before 1.5.3 in today's terms (as the app does on load): classes that were only
 * ever drivers' secondary class become plain classes, without their rules (never used) and not
 * anyone's main class (a pick that was never used). True when anything changed.
 */
export function upgradeRoles(l: League): boolean {
  if (!l.classes.some((c) => c.role)) return false;
  const old = new Set(l.classes.filter((c) => c.role === 'secondary').map((c) => c.id));
  for (const c of l.classes) {
    if (c.role === 'secondary') c.rules = emptyRules();
    delete c.role;
  }
  for (const o of l.driverOverrides ?? []) if (old.has(o.classId)) o.classId = '';
  return true;
}

function pointsCard(l: League, rerender: () => void) {
  l.points ??= emptyPoints();
  const p = l.points;
  const c = h('section', 'card');
  c.append(h('h2', '', 'Points system'));
  if (p.systemName || p.description) c.append(h('p', 'dim', `Imported: ${p.systemName}${p.description ? ` — ${p.description}` : ''}`));
  const basis = h('select');
  for (const [v, t] of [
    ['class', 'Class position (multi-class leagues)'],
    ['overall', 'Overall position'],
  ]) {
    const o = h('option', '', t);
    o.value = v;
    basis.append(o);
  }
  basis.value = p.basis || 'class';
  basis.onchange = () => {
    p.basis = basis.value as PointsConfig['basis'];
    save();
  };
  const num = (value: number, set: (v: number) => void) => {
    const i = h('input');
    i.type = 'number';
    i.step = '0.5';
    i.value = String(value);
    i.oninput = () => {
      set(parseFloat(i.value) || 0);
      save();
    };
    return i;
  };
  const scope = 'in the class (or overall, matching the setting above)';
  c.append(
    labeled('Points are scored by', basis, 'Leagues differ: some score by class finishing position, some overall'),
    h('h3', '', 'Bonus points (optional)'),
    labeled('Fastest lap', num(p.fastestLapBonus ?? 0, (v) => (p.fastestLapBonus = v)), `Fastest lap ${scope}`),
    labeled('Pole position', num(p.poleBonus ?? 0, (v) => (p.poleBonus = v)), `Qualifying P1 ${scope}`),
    labeled('Led a lap', num(p.lapLedBonus ?? 0, (v) => (p.lapLedBonus = v)), `Leading ${scope} across the line at least once`),
    labeled('Most laps led', num(p.mostLapsLedBonus ?? 0, (v) => (p.mostLapsLedBonus = v)), `Most laps led ${scope}`),
    labeled('Every finisher', num(p.finishBonus ?? 0, (v) => (p.finishBonus = v)), 'Participation points added for every classified driver'),
    labeled('Positions beyond the table', num(p.defaultPoints, (v) => (p.defaultPoints = v)), 'Points for positions after the last one listed below'),
    h('h3', '', 'Points per position'),
  );
  const table = h('div', 'points-table');
  p.table.forEach((v, i) => {
    const cell = h('label', '', `P${i + 1}`);
    cell.append(num(v, (x) => (p.table[i] = x)));
    table.append(cell);
  });
  const presets = h('select');
  presets.append(h('option', '', 'Load a preset…'));
  for (const [name] of POINT_PRESETS) presets.append(h('option', '', name));
  presets.onchange = () => {
    const preset = POINT_PRESETS.find(([n]) => n === presets.value);
    if (preset) {
      p.table = [...preset[1]];
      save();
      rerender();
    }
  };
  const paste = h('input');
  paste.placeholder = 'or paste: 25-18-15-12-10…';
  paste.onchange = () => {
    const nums = paste.value
      .split(/[^0-9.]+/)
      .filter(Boolean)
      .map(Number)
      .filter(Number.isFinite);
    if (nums.length) {
      p.table = nums;
      save();
      rerender();
    }
  };
  const bar = h('div', 'toolbar');
  bar.append(
    btn('Add position', () => {
      p.table.push(Math.max(0, (p.table[p.table.length - 1] ?? 1) - 1));
      save();
      rerender();
    }),
    btn('Remove last', () => {
      p.table.pop();
      save();
      rerender();
    }),
    presets,
    paste,
  );
  c.append(table, bar, h('p', 'dim small', 'Add the “League points” and “Championship total” columns to the Relative or Standings overlay to see live points.'));
  if (l.seasonPoints?.length) {
    c.append(h('h3', '', `Championship standings ${l.seasonName ? `(${l.seasonName})` : ''}`));
    // Scored per class: a table per class (by each driver's class in the roster).
    const classOf = new Map(l.driverOverrides.map((d) => [d.customerId, d.classId]));
    const mains = l.classes;
    const groups = p.basis === 'class' && mains.length ? [...mains.map((k) => ({ name: k.name, id: k.id })), { name: 'Other', id: '' }] : [{ name: '', id: null }];
    for (const g of groups) {
      const rows = l.seasonPoints.filter((e) => g.id === null || (classOf.get(e.customerId) ?? '') === g.id || (g.id === '' && !mains.some((k) => k.id === classOf.get(e.customerId))));
      if (!rows.length) continue;
      const top = rows.sort((a, b) => b.points - a.points).slice(0, 10);
      const t = h('table', 'drivers');
      t.append(...top.map((e, i) => {
        const tr = h('tr');
        tr.append(h('td', '', String(e.position || i + 1)), h('td', '', e.name), h('td', '', String(e.points)));
        return tr;
      }));
      if (g.name) c.append(h('p', 'small', g.name));
      c.append(t);
    }
  }
  return c;
}

/** Drivers of the session in progress (name, number, customer ID, flag). */
function sessionRows() {
  return (state.standings?.classes.flatMap((c) => c.rows) ?? []).sort((a, b) => a.position - b.position);
}

/** "(P) Max Power" → "Max Power": the class tags some leagues put in names (as `strip_name_class` in the app). */
function stripNameClass(name: string): string {
  let out = '';
  let depth = 0;
  for (const ch of name) {
    if (ch === '(') depth++;
    else if (ch === ')' && depth > 0) depth--;
    else if (depth === 0) out += ch;
  }
  out = out.split(/\s+/).filter(Boolean).join(' ');
  return out || name.trim();
}

/**
 * With "Remove Driver Class in Name" on: the class tag comes out of each name, and the
 * display name (nickname) is filled with the full name, so overlays show it cleanly. A
 * nickname of the driver's own is kept, just without a tag. Returns whether anything changed.
 */
function applyStripNames(l: League): boolean {
  let changed = false;
  for (const o of l.driverOverrides) {
    const name = stripNameClass(o.name ?? '');
    const nick = o.displayName ? stripNameClass(o.displayName) : name;
    if (name !== o.name || nick !== o.displayName) {
      o.name = name;
      o.displayName = nick;
      changed = true;
    }
  }
  return changed;
}

/** A league built from the session you are in: its iRacing classes and league ID. */
function fromSession(): League | null {
  const st = state.standings;
  if (!st?.classes.length) return null;
  const l = newLeague(state.session?.leagueId ? `League ${state.session.leagueId}` : `${state.session?.trackName ?? 'Session'} league`);
  l.iracingLeagueId = state.session?.leagueId ?? 0;
  st.classes.forEach((c, i) => {
    const irClass = /^ir(\d+)$/.exec(c.id);
    const carIds = [...new Set(c.rows.map((r) => r.carId))];
    l.classes.push({
      id: uid('c'),
      name: c.name,
      color: c.color && c.color !== '#ffffff' ? c.color : PALETTE[i % PALETTE.length],
      rules: { ...emptyRules(), iracingClassIds: irClass ? [Number(irClass[1])] : [], iracingClassNames: irClass && c.name ? [c.name] : [], carIds: irClass ? [] : carIds },
    });
  });
  // Roster: every driver with their name, number and class.
  st.classes.forEach((c, i) => {
    for (const r of c.rows) {
      l.driverOverrides.push({ customerId: r.userId, name: r.name, carNumber: r.number, classId: l.classes[i].id, displayName: '', teamName: '', country: '', hidden: false });
    }
  });
  l.points.basis = l.classes.length > 1 ? 'class' : 'overall';
  return l;
}

// -- classes ---------------------------------------------------------------------------------

function classCard(l: League, c: LeagueClass, i: number, rerender: () => void) {
  c.rules.iracingClassNames ??= [];
  const el = h('div', 'lb-class');
  el.style.setProperty('--class', c.color);
  const bar = h('div', 'lb-class-bar');
  const barName = h('span', '', c.name || 'Unnamed class');
  // Its badge, as the overlays show it (one made from its name when there is none of its own).
  const badge = h('img', 'lb-class-badge') as HTMLImageElement;
  badge.alt = '';
  const drawBadge = () => {
    const url = c.name.trim() ? classBadge(c.name, `lg${c.id}`, c.color, [], 'match', drawBadge) : null;
    badge.hidden = !url;
    if (url && badge.getAttribute('src') !== url) badge.src = url;
  };
  bar.append(badge, barName);
  drawBadge();
  const row = h('div', 'lb-class-row');
  const name = h('input') as HTMLInputElement;
  name.value = c.name;
  name.placeholder = 'Class name';
  name.oninput = () => {
    c.name = name.value;
    barName.textContent = c.name || 'Unnamed class';
    drawBadge();
    save();
  };
  const colour = colourInput(c.color, (hex) => {
    c.color = hex;
    el.style.setProperty('--class', hex);
    drawBadge();
    save();
  }, { title: 'Class colour' });
  const ir = listInput(c.rules.iracingClassNames, 'text', 'e.g. GT3, LMP2', (v) => {
    c.rules.iracingClassNames = v as string[];
    save();
  });
  ir.title = 'Their iRacing car class, as the session names it; * is a wildcard. A tag in front of a driver’s name, like (P), also picks the class it names';
  const move = (d: number) => () => {
    const [x] = l.classes.splice(i, 1);
    l.classes.splice(i + d, 0, x);
    save();
    rerender();
  };
  const up = btn('▲', move(-1), 'mini');
  const down = btn('▼', move(1), 'mini');
  up.disabled = i === 0;
  down.disabled = i === l.classes.length - 1;
  const remove = btn('✕', () => {
    if (!confirm(`Remove the class ${c.name || '(unnamed)'}? Drivers picked for it go back to Auto.`)) return;
    for (const o of l.driverOverrides) {
      if (o.classId === c.id) o.classId = '';
      if (o.class2Id === c.id) o.class2Id = '';
    }
    l.classes.splice(i, 1);
    save();
    rerender();
  }, 'mini danger');
  row.append(h('span', 'lb-k', 'Name'), name, h('span', 'lb-k', 'Colour'), colour, h('span', 'lb-k', 'iRacing classes'), ir, up, down, remove);
  // The other ways a car can be put in the class.
  const more = h('details', 'lb-rules');
  const used = RULES.filter(([k]) => (c.rules[k] as unknown[] | undefined)?.length).length;
  more.append(h('summary', '', `More ways to match drivers${used ? ` (${used} in use)` : ''}: car numbers, customer IDs, names, teams, cars`));
  const grid = h('div', 'rules');
  for (const [key, label, kind, ph] of RULES) {
    grid.append(
      labeled(
        label,
        listInput(c.rules[key] as (string | number)[], kind, ph, (v) => {
          (c.rules[key] as (string | number)[]) = v;
          save();
        }),
      ),
    );
  }
  more.append(grid);
  el.append(bar, row, more);
  return el;
}

function check(label: string, on: boolean, set: (v: boolean) => void, title = '') {
  const l = h('label', 'inline lb-check');
  const b = h('input') as HTMLInputElement;
  b.type = 'checkbox';
  b.checked = on;
  b.onchange = () => set(b.checked);
  if (title) l.title = title;
  l.append(b, ` ${label}`);
  return l;
}

function classesTab(l: League, rerender: () => void) {
  const box = h('div', 'lb-tab');
  const fallback = h('select') as HTMLSelectElement;
  for (const [v, t] of [
    ['iracing', 'Keep their iRacing class'],
    ['other', 'Put them in an “Other” class'],
  ]) {
    const o = h('option', '', t);
    o.value = v;
    fallback.append(o);
  }
  fallback.value = l.fallback || 'iracing';
  fallback.onchange = () => {
    l.fallback = fallback.value as League['fallback'];
    save();
  };
  const intro = h('div', 'lb-help');
  intro.innerHTML =
    '<b>Classes</b> are what the overlays show: each gets its own colour. A driver’s class is the one picked for them on the Drivers tab, else the class a tag in front of their name names (<i>(P) Dave Price</i> is Pro), else the first class whose <i>iRacing classes</i> (or other rules) match their car.<br><b>2nd classes</b> (a Rookie Cup, a Pro-Am trophy) are picked per driver on the Drivers tab, from the same classes: overlays can show them and colour numbers by them.';
  const opts = h('div', 'lb-opts');
  opts.append(
    check(
      'Hide the class tag in front of names on the overlays, e.g. (P) Dave Price',
      !!l.stripNameClass,
      (v) => {
        l.stripNameClass = v;
        if (v) applyStripNames(l);
        save();
        rerender();
      },
      'The overlays show “Dave Price”. The tag still puts the driver in its class',
    ),
    check('Drivers with no class (— and no 2nd class, e.g. a safety car) on no overlay', !l.showUnclassed, (v) => {
      l.showUnclassed = !v;
      save();
    }),
  );
  const fb = h('label', 'inline lb-check');
  fb.append('Cars matching no class: ', fallback);
  opts.append(fb);
  box.append(intro, opts);
  l.classes.forEach((c, i) => box.append(classCard(l, c, i, rerender)));
  if (!l.classes.length) box.append(h('p', 'dim', 'No classes yet: every car keeps its iRacing class. Add one, or build the league from a session to get one per iRacing class.'));
  box.append(
    btn('+ Add class', () => {
      l.classes.push({ id: uid('c'), name: `Class ${l.classes.length + 1}`, color: PALETTE[l.classes.length % PALETTE.length], rules: emptyRules() });
      save();
      rerender();
    }),
  );
  return box;
}

// -- drivers ---------------------------------------------------------------------------------

type SortKey = 'name' | 'custId' | 'number' | 'nick' | 'flag' | 'team' | 'class' | 'class2';
const SORT_KEY = 'apex.rosterSort';
function loadSort(): { key: SortKey; dir: 1 | -1 } | null {
  try {
    const v = JSON.parse(localStorage.getItem(SORT_KEY) ?? 'null');
    return v && typeof v.key === 'string' && (v.dir === 1 || v.dir === -1) ? v : null;
  } catch {
    return null;
  }
}
function storeSort(v: { key: SortKey; dir: 1 | -1 } | null) {
  try {
    localStorage.setItem(SORT_KEY, JSON.stringify(v));
  } catch {
    /* not kept */
  }
}

/** The roster in the order shown: as sorted (numbers as numbers, blanks last), else as added. */
function sortedRoster(l: League): number[] {
  const order = l.driverOverrides.map((_, i) => i);
  const s = loadSort();
  if (!s) return order;
  const cls = (id: string | undefined) => (id === NO_CLASS ? '—' : (l.classes.find((c) => c.id === id)?.name ?? ''));
  const val = (o: DriverOverride): string | number => {
    switch (s.key) {
      case 'name':
        return o.name;
      case 'custId':
        return o.customerId || '';
      case 'number':
        return o.carNumber === '' ? '' : Number.isFinite(Number(o.carNumber)) ? Number(o.carNumber) : o.carNumber;
      case 'nick':
        return o.displayName;
      case 'flag':
        return o.country;
      case 'team':
        return o.teamName;
      case 'class':
        return cls(o.classId);
      case 'class2':
        return cls(o.class2Id);
    }
  };
  return order.sort((a, b) => {
    const x = val(l.driverOverrides[a]);
    const y = val(l.driverOverrides[b]);
    if (x === '' && y !== '') return 1;
    if (y === '' && x !== '') return -1;
    if (typeof x === 'number' && typeof y === 'number') return (x - y) * s.dir;
    return String(x).localeCompare(String(y), undefined, { numeric: true, sensitivity: 'base' }) * s.dir;
  });
}

function blankDriver(): DriverOverride {
  return { customerId: 0, name: '', carNumber: '', classId: '', class2Id: '', displayName: '', teamName: '', country: '', hidden: false };
}

/** Anyone new in the session in progress, and blanks filled in for those already listed. */
function addFromSession(l: League): number | null {
  const rows = sessionRows();
  if (!rows.length) return null;
  let added = 0;
  for (const r of rows) {
    const existing = l.driverOverrides.find((o) => o.customerId === r.userId);
    if (existing) {
      existing.name ||= r.name;
      existing.carNumber ||= r.number;
      continue;
    }
    l.driverOverrides.push({ ...blankDriver(), customerId: r.userId, name: r.name, carNumber: r.number });
    added++;
  }
  if (l.stripNameClass) applyStripNames(l);
  return added;
}

// The roster as a spreadsheet (this app's own columns), out and back in.
const ROSTER_COLS = ['customer_id', 'name', 'car_number', 'nickname', 'team', 'country', 'class', 'class2', 'hidden'];

function csvCell(v: string) {
  return /[",\n]/.test(v) ? `"${v.replace(/"/g, '""')}"` : v;
}

function rosterCsv(l: League): string {
  const cls = (id: string | undefined) => (id === NO_CLASS ? '-' : (l.classes.find((c) => c.id === id)?.name ?? ''));
  const lines = [ROSTER_COLS.join(',')];
  for (const o of l.driverOverrides) {
    lines.push([o.customerId ? String(o.customerId) : '', o.name, o.carNumber, o.displayName, o.teamName, o.country, cls(o.classId), cls(o.class2Id), o.hidden ? 'yes' : ''].map(csvCell).join(','));
  }
  return `${lines.join('\r\n')}\r\n`;
}

function importRosterCsv(l: League, text: string): string {
  const { headers, rows } = csv.read(text);
  const col = (name: string) => headers.findIndex((x) => x.trim().toLowerCase().replace(/[\s#]+/g, '_') === name);
  const at = Object.fromEntries(ROSTER_COLS.map((c) => [c, col(c)])) as Record<string, number>;
  if (at.customer_id < 0 && at.name < 0) throw new Error('This is not a roster from this app (it needs a customer_id or a name column). For a league’s own sheet, use “Import a sign-up sheet (CSV)”.');
  const get = (r: string[], c: string) => (at[c] >= 0 ? (r[at[c]] ?? '').trim() : null);
  let added = 0;
  let updated = 0;
  let classes = 0;
  const classId = (name: string | null): string | null => {
    if (name == null) return null;
    if (!name) return '';
    if (name === '-' || name === '—') return NO_CLASS;
    let c = l.classes.find((k) => k.name.trim().toLowerCase() === name.toLowerCase());
    if (!c) {
      c = { id: uid('c'), name, color: PALETTE[l.classes.length % PALETTE.length], rules: emptyRules() };
      l.classes.push(c);
      classes++;
    }
    return c.id;
  };
  for (const r of rows) {
    const id = parseInt(get(r, 'customer_id') ?? '', 10) || 0;
    const name = get(r, 'name') ?? '';
    if (!id && !name) continue;
    let o = (id ? l.driverOverrides.find((x) => x.customerId === id) : undefined) ?? (name ? l.driverOverrides.find((x) => !x.customerId && x.name.toLowerCase() === name.toLowerCase()) : undefined);
    if (!o) {
      o = { ...blankDriver(), customerId: id, name };
      l.driverOverrides.push(o);
      added++;
    } else updated++;
    const set = (c: string, f: (v: string) => void) => {
      const v = get(r, c);
      if (v != null) f(v);
    };
    set('name', (v) => v && (o.name = v));
    set('car_number', (v) => (o.carNumber = v));
    set('nickname', (v) => (o.displayName = v));
    set('team', (v) => (o.teamName = v));
    set('country', (v) => (o.country = v.toUpperCase()));
    set('hidden', (v) => (o.hidden = /^(y|yes|true|1|x)$/i.test(v)));
    const c1 = classId(get(r, 'class'));
    if (c1 != null) o.classId = c1;
    const c2 = classId(get(r, 'class2'));
    if (c2 != null) o.class2Id = c2 === NO_CLASS ? '' : c2;
  }
  return `${added} added, ${updated} updated${classes ? `, ${classes} new class${classes === 1 ? '' : 'es'}` : ''}.`;
}

function driversTab(l: League, rerender: () => void) {
  const box = h('div', 'lb-tab');
  box.append(h('p', 'lb-help', 'Nicknames, teams, flags and numbers show for these drivers on the overlays. Drivers are matched by iRacing customer ID. Click a column heading to sort (again for Z to A, a third time for the order they were added). Arrow keys move between the boxes.'));
  if (l.stripNameClass && applyStripNames(l)) save();
  const sort = loadSort();
  const table = h('table', 'drivers roster lb-roster');
  const head = h('tr');
  const th = (label: string, key: SortKey | null, tip = '') => {
    const t = h('th', key ? 'sortable' : '', label);
    if (tip) t.title = tip;
    if (key) {
      if (sort?.key === key) t.append(h('span', 'sort-dir', sort.dir === 1 ? ' ▲' : ' ▼'));
      t.onclick = () => {
        const s = loadSort();
        storeSort(s?.key !== key ? { key, dir: 1 } : s.dir === 1 ? { key, dir: -1 } : null);
        rerender();
      };
    }
    head.append(t);
  };
  th('Driver', 'name', 'Their iRacing name');
  th('Cust ID', 'custId');
  th('Car #', 'number', 'League car number: replaces the number on the overlays');
  th('Nickname', 'nick', 'Shown instead of their name on the overlays');
  th('Flag', 'flag', 'Country code (GB, DE, US…): replaces their iRacing flag');
  th('Team', 'team');
  th('Class', 'class', 'Auto: by name tag or the class rules (iRacing class). —: no class');
  th('2nd class', 'class2', 'A class across the main ones: a Rookie Cup, a Pro-Am trophy');
  th('Hide', null, 'Leave this driver off every overlay (spectators, a safety car)');
  th('', null);
  table.append(head);
  const live = new Map(sessionRows().map((r) => [r.userId, r]));
  const classOpts = (sel: HTMLSelectElement, extra: [string, string][]) => {
    for (const [v, t] of extra) {
      const o = h('option', '', t);
      o.value = v;
      sel.append(o);
    }
    for (const k of l.classes) {
      const o = h('option', '', k.name || '(unnamed)');
      o.value = k.id;
      sel.append(o);
    }
  };
  for (const i of sortedRoster(l)) {
    const o = l.driverOverrides[i];
    o.class2Id ??= '';
    const tr = h('tr');
    const cell = (el: HTMLElement) => {
      const td = h('td');
      td.append(el);
      tr.append(td);
    };
    const input = (value: string, set: (v: string) => void, placeholder = '', cls = '') => {
      const el = h('input', cls) as HTMLInputElement;
      el.value = value;
      el.placeholder = placeholder;
      el.oninput = () => {
        set(el.value);
        save();
      };
      return el;
    };
    const r = live.get(o.customerId);
    cell(input(o.name, (v) => (o.name = v), 'Name', 'lb-w-name'));
    cell(input(o.customerId ? String(o.customerId) : '', (v) => (o.customerId = parseInt(v, 10) || 0), 'ID', 'lb-w-id'));
    cell(input(o.carNumber, (v) => (o.carNumber = v.trim()), r?.number ?? '#', 'lb-w-num'));
    cell(input(o.displayName, (v) => (o.displayName = v), 'Nickname', 'lb-w-nick'));
    cell(input(o.country, (v) => (o.country = v.trim().toUpperCase()), r?.country ? `${flagEmoji(r.country)} ${r.country}` : 'GB', 'lb-w-flag'));
    const team = input(o.teamName, (v) => (o.teamName = v), 'Team', 'lb-w-team');
    team.setAttribute('list', 'league-teams');
    cell(team);
    const cls = h('select') as HTMLSelectElement;
    classOpts(cls, [
      ['', 'Auto'],
      [NO_CLASS, '— (no class)'],
    ]);
    cls.value = o.classId === NO_CLASS || l.classes.some((k) => k.id === o.classId) ? o.classId : '';
    cls.onchange = () => {
      o.classId = cls.value;
      save();
    };
    cell(cls);
    const cls2 = h('select') as HTMLSelectElement;
    classOpts(cls2, [['', '—']]);
    cls2.value = l.classes.some((k) => k.id === o.class2Id) ? o.class2Id! : '';
    cls2.onchange = () => {
      o.class2Id = cls2.value;
      save();
    };
    cell(cls2);
    const hide = h('input') as HTMLInputElement;
    hide.type = 'checkbox';
    hide.checked = o.hidden;
    hide.onchange = () => {
      o.hidden = hide.checked;
      save();
    };
    cell(hide);
    cell(
      btn('✕', () => {
        l.driverOverrides.splice(i, 1);
        save();
        rerender();
      }, 'mini'),
    );
    table.append(tr);
  }
  const teams = h('datalist');
  teams.id = 'league-teams';
  for (const t of teamsOf(l)) teams.append(h('option', '', t.name));
  arrowNav(table);
  const note = h('p', 'small dim lb-note');
  const say = (msg: string) => (note.textContent = msg);
  const bar = h('div', 'toolbar lb-foot');
  bar.append(
    btn('+ Add driver', () => {
      l.driverOverrides.push(blankDriver());
      save();
      rerender();
    }),
    btn('Add drivers from session', () => {
      const n = addFromSession(l);
      if (n == null) return alert('Join a session (or run the simulator) first.');
      save();
      rerender();
      if (!n) alert('Everyone in this session is already on the roster.');
    }),
    btn('⤒ Import a sign-up sheet (CSV)…', () =>
      csvDialog(l, (msg) => {
        save();
        rerender();
        alert(msg);
      }),
    ),
    btn('Flag codes', showFlagCodes),
    h('span', 'spacer'),
    btn('⤓ Roster (CSV)', () => {
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([rosterCsv(l)], { type: 'text/csv' }));
      a.download = `${l.name || 'league'} roster.csv`;
      a.click();
      URL.revokeObjectURL(a.href);
    }),
    btn('⤒ Import roster (CSV)…', async () => {
      const f = await pickFile('.csv,text/csv');
      if (!f) return;
      try {
        const msg = importRosterCsv(l, await f.text());
        save();
        rerender();
        alert(msg);
      } catch (e) {
        alert((e as Error).message);
      }
    }),
  );
  if (l.driverOverrides.length) {
    bar.append(
      btn('Clear roster', () => {
        if (!confirm('Remove every driver from this league?')) return;
        l.driverOverrides = [];
        save();
        rerender();
      }, 'danger'),
    );
  }
  box.append(l.driverOverrides.length ? table : h('p', 'dim', 'No drivers yet: add them from the session you are in, from a sign-up sheet, or by hand.'), teams, bar, note);
  void say;
  return box;
}

// -- league info -------------------------------------------------------------------------------

function infoTab(l: League) {
  const box = h('div', 'lb-tab lb-info');
  const leagueId = h('input') as HTMLInputElement;
  leagueId.type = 'number';
  leagueId.placeholder = 'optional';
  leagueId.value = l.iracingLeagueId ? String(l.iracingLeagueId) : '';
  leagueId.oninput = () => {
    l.iracingLeagueId = parseInt(leagueId.value, 10) || 0;
    save();
  };
  const season = h('input') as HTMLInputElement;
  season.placeholder = 'e.g. Season 3';
  season.value = l.seasonName ?? '';
  season.oninput = () => {
    l.seasonName = season.value;
    save();
  };
  box.append(
    labeled('iRacing league ID', leagueId, 'With “Use leagues: automatically”, this league is used in that iRacing league’s sessions'),
    labeled('Season', season),
    l.importedAt ? h('p', 'dim small', `Last imported from iRacing ${new Date(Number(l.importedAt) * 1000).toLocaleString()}`) : h('span'),
  );
  return box;
}

// -- import: as a new league, or in place of one ---------------------------------------------------

function importChoice(incoming: League, onDone: (target: League | null) => void) {
  const cfg = state.config!;
  const back = h('div', 'modal-back');
  const dlg = h('div', 'modal lb-import');
  const pick = h('select') as HTMLSelectElement;
  for (const x of cfg.leagues) {
    const o = h('option', '', x.name || '(unnamed)');
    o.value = x.id;
    pick.append(o);
  }
  const same = cfg.leagues.find((x) => (incoming.iracingLeagueId && x.iracingLeagueId === incoming.iracingLeagueId) || x.name.trim().toLowerCase() === incoming.name.trim().toLowerCase());
  if (same) pick.value = same.id;
  const close = () => back.remove();
  const asNew = btn('As a new league', () => {
    close();
    onDone(null);
  }, 'primary');
  const replace = btn('Replace', () => {
    const t = cfg.leagues.find((x) => x.id === pick.value);
    close();
    if (t) onDone(t);
  });
  const row = h('div', 'toolbar');
  row.append(h('span', '', 'Replace a league here:'), pick, replace);
  dlg.append(
    h('h2', '', `Import ${incoming.name || 'league'}`),
    h('p', 'dim', `${incoming.driverOverrides.length} drivers, ${incoming.classes.length} classes${incoming.teams?.length ? `, ${incoming.teams.length} teams` : ''}. Add it as a new league, or put its classes, drivers, teams and points in place of one you have.`),
    asNew,
  );
  if (cfg.leagues.length) dlg.append(row);
  dlg.append(btn('Cancel', close));
  back.onclick = (e) => e.target === back && close();
  back.append(dlg);
  document.body.append(back);
}

// -- the page --------------------------------------------------------------------------------------

type Tab = 'drivers' | 'classes' | 'points' | 'info';
const TAB_KEY = 'apex.leagueTab';
function loadTab(): Tab {
  try {
    const t = localStorage.getItem(TAB_KEY);
    return t === 'classes' || t === 'points' || t === 'info' ? t : 'drivers';
  } catch {
    return 'drivers';
  }
}

/** The league the overlays use now (by the mode, and the session's iRacing league). */
function inUse(): League | undefined {
  const cfg = state.config!;
  if (cfg.leagueMode === 'always') return cfg.leagues.find((x) => x.id === cfg.activeLeague);
  const sid = state.session?.leagueId ?? 0;
  return sid > 0 ? cfg.leagues.find((x) => x.iracingLeagueId === sid) : undefined;
}

export const leaguesPage: Page = {
  id: 'leagues',
  title: 'League builder',
  render(el) {
    const cfg = state.config!;
    const rerender = () => this.render(el);
    cfg.leagueMode ??= 'auto';
    // Leagues from before 1.5.3 (secondary classes) work as before, with plain classes.
    if (cfg.leagues.map(upgradeRoles).some(Boolean)) save();
    if (!cfg.leagues.some((l) => l.id === selected)) selected = cfg.activeLeague ?? cfg.leagues[0]?.id ?? '';
    const add = (l: League) => {
      cfg.leagues.push(l);
      selected = l.id;
      save();
      rerender();
    };
    const active = inUse();

    // Left: new leagues and the saved ones.
    const side = h('aside', 'lb-side');
    const nameIn = h('input') as HTMLInputElement;
    nameIn.placeholder = 'Name (from current session)';
    const build = btn('Build', () => {
      const l = fromSession();
      if (!l) return alert('Join a session first: its drivers and classes are used.');
      if (nameIn.value.trim()) l.name = nameIn.value.trim();
      add(l);
    }, 'primary');
    nameIn.onkeydown = (e) => e.key === 'Enter' && build.click();
    const buildRow = h('div', 'lb-row');
    buildRow.append(nameIn, build);
    const newRow = h('div', 'lb-row');
    newRow.append(
      btn('+ Blank league', () => add(newLeague('My league'))),
      btn('⤒ Import league…', async () => {
        let file: unknown;
        try {
          file = await upload();
        } catch {
          return alert('That file could not be read (it is not a JSON file).');
        }
        let incoming: League;
        if (isCommentatorLeague(file)) {
          const teams = await teamsFromFile({ teams: (file.league as { teams?: [] }).teams, images: (file as { images?: Record<string, string> }).images }).catch(() => []);
          incoming = { ...fromCommentator(file, newLeague(file.league.name || 'Imported league')), teams };
        } else {
          const l = file as League;
          if (!l || !Array.isArray(l.classes)) return alert('That file is not a league export (from Apex Overlays or Apex Commentator).');
          incoming = { ...newLeague(l.name), ...l, id: uid('league') };
          upgradeRoles(incoming);
        }
        importChoice(incoming, (target) => {
          if (!target) return add(incoming);
          const keep = { id: target.id, teams: target.teams };
          Object.assign(target, incoming, { id: keep.id });
          // Teams kept in step with other leagues stay linked.
          target.teams = (incoming.teams ?? []).map((t) => ({ ...t, shared: keep.teams?.find((x) => x.name.toLowerCase() === t.name.toLowerCase())?.shared ?? [] }));
          selected = target.id;
          save();
          rerender();
        });
      }),
    );
    side.append(
      h('div', 'lb-side-h', 'New league'),
      h('p', 'lb-side-p', 'From the drivers in the session you are in, or start blank and add them by hand.'),
      buildRow,
      newRow,
      h('p', 'lb-side-p', 'Import: a league exported from Apex Overlays or Apex Commentator, from this PC or another.'),
      h('div', 'lb-side-h', 'Saved leagues'),
    );
    for (const l of cfg.leagues) {
      const item = h('div', `lb-item${l.id === selected ? ' sel' : ''}`);
      const title = h('div', 'lb-item-name', l.name || '(unnamed league)');
      if (l === active) title.append(h('span', 'lb-badge', 'Active'));
      const meta = h('div', 'lb-item-meta', `${l.driverOverrides?.length ?? 0} drivers · ${l.classes.length} classes`);
      const tools = h('div', 'lb-item-tools');
      tools.append(
        Object.assign(
          btn('⧉', () => {
            const copy: League = JSON.parse(JSON.stringify(l));
            copy.id = uid('league');
            copy.name = `${l.name || 'League'} (copy)`;
            copy.teams = (copy.teams ?? []).map((t) => ({ ...t, shared: [] }));
            add(copy);
          }, 'mini'),
          { title: 'Duplicate: drivers, classes, teams and points, to change for a new season' },
        ),
        Object.assign(
          btn('✕', () => {
            if (!confirm(`Delete ${l.name || 'this league'}? This cannot be undone (export it first to keep a copy).`)) return;
            cfg.leagues = cfg.leagues.filter((x) => x !== l);
            if (cfg.activeLeague === l.id) cfg.activeLeague = null;
            save();
            rerender();
          }, 'mini'),
          { title: 'Delete' },
        ),
      );
      item.append(title, meta, tools);
      item.onclick = (e) => {
        if ((e.target as HTMLElement).closest('button')) return;
        selected = l.id;
        rerender();
      };
      side.append(item);
    }
    if (!cfg.leagues.length) side.append(h('p', 'lb-side-p', 'None yet.'));
    // Which league the overlays use.
    const mode = h('select') as HTMLSelectElement;
    for (const [v, t] of [
      ['auto', 'Automatically, by the session’s iRacing league'],
      ['always', 'Always the active league'],
    ]) {
      const o = h('option', '', t);
      o.value = v;
      mode.append(o);
    }
    mode.value = cfg.leagueMode;
    mode.onchange = () => {
      cfg.leagueMode = mode.value as 'auto' | 'always';
      save(true);
      rerender();
    };
    const sess = state.session;
    const sid = sess?.leagueId ?? 0;
    let now: string;
    if (cfg.leagueMode === 'always') now = active ? `The overlays use ${active.name || 'the active league'} in every session.` : 'No league is active: the overlays show iRacing’s classes.';
    else if (!sess?.connected) now = 'Not in a session.';
    else if (!sid) now = 'This session is not a league session, so no league is used.';
    else if (active) now = `This session is iRacing league ${sid}: using ${active.name || 'that league'}.`;
    else now = `This session is iRacing league ${sid}, but no league here has that ID: none is used.`;
    side.append(h('div', 'lb-side-h', 'Use leagues'), mode, h('p', 'lb-side-p', now));

    const l = cfg.leagues.find((x) => x.id === selected);
    const main = h('section', 'card lb-main');
    if (!l) {
      main.append(h('h2', '', 'League builder'), h('p', 'dim', 'Build a league from the session you are in, start a blank one, or import one (from Apex Overlays or Apex Commentator). Its classes, drivers, teams and points are used by every overlay.'));
      el.replaceChildren(wrap(side, main));
      return;
    }
    l.driverOverrides ??= [];
    // Header: name, use in overlays, copy from another league, export.
    const head = h('div', 'lb-head');
    const name = h('input', 'lb-name') as HTMLInputElement;
    name.value = l.name;
    name.placeholder = 'League name';
    name.oninput = () => {
      l.name = name.value;
      save();
    };
    const on = cfg.leagueMode === 'always' && cfg.activeLeague === l.id;
    const use = btn(on ? '✓ Active in overlays' : 'Use in overlays', () => {
      if (on) {
        cfg.activeLeague = null;
        cfg.leagueMode = 'auto';
      } else {
        cfg.activeLeague = l.id;
        cfg.leagueMode = 'always';
      }
      save(true);
      rerender();
    }, on ? 'lb-on' : '');
    use.title = on ? 'Every session uses this league. Click to go back to choosing by the session’s iRacing league' : 'Use this league in every session';
    const copyFrom = h('select', 'lb-copy') as HTMLSelectElement;
    copyFrom.append(Object.assign(h('option', '', '⇆ Copy from…'), { value: '' }));
    for (const x of cfg.leagues.filter((x) => x !== l)) {
      const o = h('option', '', x.name || '(unnamed)');
      o.value = x.id;
      copyFrom.append(o);
    }
    copyFrom.title = 'Copy the classes and the points system from another league';
    copyFrom.disabled = cfg.leagues.length < 2;
    copyFrom.onchange = () => {
      const src = cfg.leagues.find((x) => x.id === copyFrom.value);
      copyFrom.value = '';
      if (!src || !confirm(`Copy the classes and points system of ${src.name || 'that league'} into ${l.name || 'this league'}? Its own classes and points are replaced; drivers picked for a class go back to Auto unless the copy has a class of the same name.`)) return;
      const byName = new Map(l.classes.map((c) => [c.id, c.name.toLowerCase()]));
      l.classes = JSON.parse(JSON.stringify(src.classes)).map((c: LeagueClass) => ({ ...c, id: uid('c') }));
      const idOf = (old: string | undefined) => {
        if (!old || old === NO_CLASS) return old ?? '';
        const n = byName.get(old);
        return l.classes.find((c) => c.name.toLowerCase() === n)?.id ?? '';
      };
      for (const o of l.driverOverrides) {
        o.classId = idOf(o.classId);
        o.class2Id = idOf(o.class2Id);
      }
      l.points = JSON.parse(JSON.stringify(src.points ?? emptyPoints()));
      l.fallback = src.fallback;
      save();
      rerender();
    };
    // Changes are kept as you go; Save writes them now and says so.
    const saveBtn = btn('Save', () => {
      save(true);
      saveBtn.textContent = 'Saved ✓';
      saveBtn.classList.add('done');
      setTimeout(() => {
        saveBtn.textContent = 'Save';
        saveBtn.classList.remove('done');
      }, 1600);
    }, 'primary lb-save');
    saveBtn.title = 'Save the league now (changes are also saved as you make them)';
    head.append(name, saveBtn, use, copyFrom, btn('⤓ Export league', () => download(`${l.name || 'league'}.json`, l)));
    // Tabs.
    let tab = loadTab();
    const tabs = h('div', 'lb-tabs');
    const body = h('div');
    const setTab = (t: Tab) => {
      tab = t;
      try {
        localStorage.setItem(TAB_KEY, t);
      } catch {
        /* not kept */
      }
      for (const b of tabs.querySelectorAll<HTMLElement>('[data-tab]')) b.classList.toggle('sel', b.dataset.tab === t);
      body.replaceChildren(t === 'drivers' ? driversTab(l, rerender) : t === 'classes' ? classesTab(l, rerender) : t === 'points' ? pointsCard(l, rerender) : infoTab(l));
    };
    const tabBtn = (t: Tab, label: string, n?: number) => {
      const b = h('button', 'lb-tab-btn', label);
      b.dataset.tab = t;
      if (n != null) b.append(h('span', 'lb-count', String(n)));
      b.onclick = (e) => {
        e.preventDefault();
        setTab(t);
      };
      return b;
    };
    tabs.append(
      tabBtn('drivers', 'Drivers', l.driverOverrides.length),
      tabBtn('classes', 'Classes', l.classes.length),
      tabBtn('points', 'Points'),
      tabBtn('info', 'League info'),
      h('span', 'spacer'),
      Object.assign(btn('Teams ↗', () => (location.hash = '#teams')), { title: 'Teams of this league: names, short names, colours, logos and who drives for each' }),
    );
    main.append(head, tabs, body);
    setTab(tab);
    el.replaceChildren(wrap(side, main));
  },
};

function wrap(side: HTMLElement, main: HTMLElement) {
  const w = h('div', 'lb');
  w.append(side, main);
  return w;
}
