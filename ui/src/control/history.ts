// Race history: every session you drive, kept as a report (crates/core/src/engine/debrief.rs),
// and your practice goals for each car and track. The list, then a session's debrief: how your
// position and lap times went lap by lap, incidents and pit laps, fuel, and your iRating and SR
// change, estimated at the line and actual once the next session loads.

import { h, text } from '../lib/dom';
import * as f from '../lib/format';
import type { HistoryReport, HistorySummary } from '../lib/types';
import { button, card, type Page } from './pages';
import { save, state } from './state';

let open = '';
let query = '';

/** "1:58.4" or "118.4" typed: seconds. */
function parseTime(v: string): number | null {
  const t = v.trim();
  if (!t) return null;
  const m = /^(?:(\d+):)?(\d+(?:\.\d+)?)$/.exec(t);
  if (!m) return null;
  return (m[1] ? parseInt(m[1], 10) * 60 : 0) + parseFloat(m[2]);
}

const date = (s: number) => new Date(s * 1000).toLocaleString(undefined, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
const signedNum = (v: number | null | undefined, digits = 0) => (v == null ? '–' : `${v > 0 ? '+' : v < 0 ? '−' : '±'}${Math.abs(v).toFixed(digits)}`);

/** Practice goals for the car and track you are in, and the others you have set. */
function goalsCard(rerender: () => void): HTMLElement {
  const cfg = state.config!;
  cfg.goals ??= [];
  const sess = state.session;
  const car = sess?.connected ? (sess.playerCar ?? '') : '';
  const trackId = sess?.connected ? sess.trackId : 0;
  const track = sess ? `${sess.trackName} ${sess.trackConfig ?? ''}`.trim() : '';
  const c = card('Practice goals');
  c.append(h('p', 'dim', 'Goals for a car at a track: a lap time to beat, how consistent your clean laps are (the spread of the last five), and clean laps in a row. The Practice goals overlay shows how you are doing; each session’s report says which you met.'));
  if (car && trackId) {
    let g = cfg.goals.find((x) => x.trackId === trackId && x.car.toLowerCase() === car.toLowerCase());
    const form = h('div', 'goal-form');
    form.append(h('div', 'goal-for', `${car} · ${track}`));
    const input = (label: string, value: string, placeholder: string, onSet: (v: string) => boolean) => {
      const wrap = h('label', 'goal-field');
      const i = h('input') as HTMLInputElement;
      i.value = value;
      i.placeholder = placeholder;
      i.onchange = () => {
        g ??= { car, trackId, track };
        if (!cfg.goals!.includes(g)) cfg.goals!.push(g);
        if (!onSet(i.value)) i.classList.add('bad');
        else i.classList.remove('bad');
        cfg.goals = cfg.goals!.filter((x) => x.lap != null || x.consistency != null || x.cleanLaps != null);
        save(true);
      };
      wrap.append(h('span', '', label), i);
      return wrap;
    };
    form.append(
      input('Lap time', g?.lap != null ? f.lapTime(g.lap) : '', 'e.g. 2:17.500', (v) => {
        const t = parseTime(v);
        g!.lap = t;
        return !v.trim() || t != null;
      }),
      input('Consistency (±s)', g?.consistency != null ? String(Math.round(g.consistency * 100) / 100) : '', 'e.g. 0.3', (v) => {
        const t = v.trim() ? parseFloat(v) : null;
        g!.consistency = t != null && t > 0 ? t : null;
        return !v.trim() || (t != null && t > 0);
      }),
      input('Clean laps in a row', g?.cleanLaps != null ? String(g.cleanLaps) : '', 'e.g. 10', (v) => {
        const t = v.trim() ? parseInt(v, 10) : null;
        g!.cleanLaps = t != null && t > 0 ? t : null;
        return !v.trim() || (t != null && t > 0);
      }),
    );
    c.append(form);
  } else c.append(h('p', 'dim small', 'Get into a car in the game to set goals for it at this track.'));
  const others = cfg.goals.filter((x) => !(x.trackId === trackId && x.car.toLowerCase() === car.toLowerCase()));
  if (others.length) {
    const list = h('div', 'goal-list');
    for (const g of others) {
      const parts = [g.lap != null ? `lap ${f.lapTime(g.lap)}` : '', g.consistency != null ? `±${g.consistency.toFixed(2)}s` : '', g.cleanLaps != null ? `${g.cleanLaps} clean` : ''].filter(Boolean);
      const row = h('div', 'goal-item');
      row.append(
        h('span', '', `${g.car} · ${g.track}`),
        h('span', 'dim', parts.join(' · ')),
        button(
          '✕',
          () => {
            cfg.goals = cfg.goals!.filter((x) => x !== g);
            save(true);
            rerender();
          },
          'mini subtle',
        ),
      );
      list.append(row);
    }
    c.append(h('h3', '', 'Other cars and tracks'), list);
  }
  return c;
}

/** A line chart of one value per lap (SVG), `invert`: smaller is higher (positions). */
function chart(title: string, laps: number[], values: (number | null)[], opts: { invert?: boolean; fmt: (v: number) => string; marks?: { lap: number; kind: string; tip: string }[] }): HTMLElement {
  const box = h('div', 'hist-chart');
  box.append(h('div', 'hist-chart-title', title));
  const pts = values.map((v, i) => (v == null ? null : ([laps[i], v] as [number, number]))).filter((p): p is [number, number] => !!p);
  if (pts.length < 2) {
    box.append(h('p', 'dim small', 'Not enough laps.'));
    return box;
  }
  const W = 640, H = 150, P = 26;
  const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]);
  const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
  let [y0, y1] = [Math.min(...ys), Math.max(...ys)];
  if (y1 - y0 < 1e-6) [y0, y1] = [y0 - 1, y1 + 1];
  const X = (x: number) => P + ((x - x0) / Math.max(1, x1 - x0)) * (W - 2 * P);
  const Y = (y: number) => (opts.invert ? P / 2 + ((y - y0) / (y1 - y0)) * (H - P) : H - P / 2 - ((y - y0) / (y1 - y0)) * (H - P));
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
  svg.setAttribute('class', 'hist-svg');
  const el = (tag: string, a: Record<string, string | number>) => {
    const e = document.createElementNS(ns, tag);
    for (const k in a) e.setAttribute(k, String(a[k]));
    svg.append(e);
    return e;
  };
  // The top and bottom values as guides.
  for (const y of [y0, y1]) {
    el('line', { x1: P, x2: W - P, y1: Y(y), y2: Y(y), class: 'hist-grid' });
    const t = el('text', { x: 2, y: Y(y) + 4, class: 'hist-axis' });
    t.textContent = opts.fmt(y);
  }
  for (const m of opts.marks ?? []) {
    const r = el('rect', { x: X(m.lap) - 3, y: P / 4, width: 6, height: H - P / 2, class: `hist-mark ${m.kind}` });
    const tt = document.createElementNS(ns, 'title');
    tt.textContent = m.tip;
    r.append(tt);
  }
  el('polyline', { points: pts.map((p) => `${X(p[0])},${Y(p[1])}`).join(' '), class: 'hist-line' });
  for (const p of pts) {
    const c = el('circle', { cx: X(p[0]), cy: Y(p[1]), r: 2.6, class: 'hist-dot' });
    const tt = document.createElementNS(ns, 'title');
    tt.textContent = `Lap ${p[0]}: ${opts.fmt(p[1])}`;
    c.append(tt);
  }
  box.append(svg);
  return box;
}

function tile(label: string, value: string, sub = '', cls = '') {
  const t = h('div', `hist-tile ${cls}`);
  t.append(h('div', 'hist-tile-label', label), h('div', 'hist-tile-value', value));
  if (sub) t.append(h('div', 'hist-tile-sub dim', sub));
  return t;
}

async function detail(el: HTMLElement, id: string, back: () => void) {
  const r = (await fetch(`/api/history/${encodeURIComponent(id)}`).then((x) => (x.ok ? x.json() : null)).catch(() => null)) as HistoryReport | null;
  el.replaceChildren();
  const top = h('div', 'toolbar');
  top.append(button('← All sessions', back));
  if (!r) {
    el.append(top, h('p', 'dim', 'That session could not be read.'));
    return;
  }
  top.append(
    button(
      'Delete',
      async () => {
        if (!confirm('Delete this session’s report?')) return;
        await fetch(`/api/history/${encodeURIComponent(id)}`, { method: 'DELETE' });
        back();
      },
      'subtle',
    ),
  );
  const timed = r.laps.filter((l) => l.time > 0);
  const best = timed.length ? Math.min(...timed.map((l) => l.time)) : null;
  const clean = r.laps.filter((l) => l.clean && l.time > 0 && best != null && l.time <= best * 1.07).map((l) => l.time);
  const last5 = clean.slice(-5);
  const mean = last5.reduce((a, b) => a + b, 0) / Math.max(1, last5.length);
  const spread = last5.length >= 3 ? Math.sqrt(last5.reduce((a, t) => a + (t - mean) ** 2, 0) / last5.length) : null;
  const incidents = r.laps.at(-1)?.incidents ?? 0;
  const fuelUsed = r.laps.length >= 2 ? r.laps.slice(1).reduce((a, l, i) => (l.fuel > 0 && r.laps[i].fuel > l.fuel && !l.pit ? a + (r.laps[i].fuel - l.fuel) : a), 0) : 0;
  const counted = r.laps.slice(1).filter((l, i) => l.fuel > 0 && r.laps[i].fuel > l.fuel && !l.pit).length;
  const head = card(`${r.track} · ${r.session}`);
  head.append(h('p', 'dim', `${date(r.date)} · ${r.car}${r.class ? ` (${r.class})` : ''}${r.field ? ` · ${r.field} in class` : ''}${r.sof ? ` · SOF ${r.sof}` : ''}`));
  const tiles = h('div', 'hist-tiles');
  const race = r.session.toLowerCase().includes('race');
  if (race) tiles.append(tile('Finish', r.finishPos ? `P${r.finishPos}` : '–', r.startPos ? `from P${r.startPos} (${signedNum(r.startPos - r.finishPos)})` : '', 'big'));
  tiles.append(
    tile('Best lap', f.lapTime(best), `${timed.length} timed laps`),
    tile('Consistency', spread == null ? '–' : `±${spread.toFixed(2)}s`, 'last five clean laps'),
    tile('Incidents', `${incidents}x`, `${r.laps.filter((l) => l.clean).length} of ${r.laps.length} laps clean`),
    tile('Fuel a lap', counted ? `${(fuelUsed / counted).toFixed(2)} L` : '–', counted ? `over ${counted} laps` : ''),
  );
  if (race && (r.irEstimate != null || r.irActual != null)) tiles.append(tile('iRating', signedNum(r.irActual ?? r.irEstimate), r.irActual != null ? `estimated ${signedNum(r.irEstimate)}` : 'estimate (actual once your next session loads)'));
  if (r.srEstimate != null || r.srActual != null) tiles.append(tile('Safety rating', signedNum(r.srActual ?? r.srEstimate, 2), r.srActual != null ? `estimated ${signedNum(r.srEstimate, 2)}` : 'estimate'));
  if (r.goals) {
    const g = r.goals;
    const parts = [g.lap != null ? `${g.lapMet ? '✓' : '✗'} lap ${f.lapTime(g.lap)}` : '', g.consistency != null ? `${g.consistencyMet ? '✓' : '✗'} ±${g.consistency.toFixed(2)}s` : '', g.cleanLaps != null ? `${g.cleanMet ? '✓' : '✗'} ${g.cleanLaps} clean` : ''].filter(Boolean);
    tiles.append(tile('Goals', `${[g.lapMet, g.consistencyMet, g.cleanMet].filter(Boolean).length} met`, parts.join(' · ')));
  }
  head.append(tiles);
  const laps = r.laps.map((l) => l.lap);
  const marks = r.laps.flatMap((l, i) => {
    const out: { lap: number; kind: string; tip: string }[] = [];
    const before = i > 0 ? r.laps[i - 1].incidents : 0;
    if (l.incidents > before) out.push({ lap: l.lap, kind: 'inc', tip: `Lap ${l.lap}: ${l.incidents - before}x` });
    if (l.pit) out.push({ lap: l.lap, kind: 'pit', tip: `Lap ${l.lap}: pit lane` });
    return out;
  });
  const charts = card('Lap by lap');
  charts.append(h('p', 'dim small', 'Red: a lap with an incident. Blue: a lap through the pit lane.'));
  if (race) charts.append(chart('Position in class', laps, r.laps.map((l) => (l.pos > 0 ? l.pos : null)), { invert: true, fmt: (v) => `P${Math.round(v)}`, marks }));
  // Lap times: laps far off (spins, pit laps) left out so the rest are readable.
  charts.append(chart('Lap time', laps, r.laps.map((l) => (l.time > 0 && best != null && l.time <= best * 1.1 ? l.time : null)), { fmt: (v) => f.lapTime(v), marks }));
  const table = h('table', 'hist-laps');
  table.innerHTML = '<thead><tr><th>Lap</th><th>Time</th><th>Δ best</th><th>Pos</th><th>Inc</th><th>Fuel</th><th></th></tr></thead>';
  const body = h('tbody');
  r.laps.forEach((l, i) => {
    const tr = h('tr', l.clean ? '' : 'dirty');
    const before = i > 0 ? r.laps[i - 1].incidents : 0;
    const cells = [String(l.lap), l.time > 0 ? f.lapTime(l.time) : '–', l.time > 0 && best != null ? (l.time === best ? 'best' : `+${(l.time - best).toFixed(3)}`) : '', l.pos ? `P${l.pos}` : '', l.incidents > before ? `+${l.incidents - before}x` : '', l.fuel > 0 ? l.fuel.toFixed(1) : '', l.pit ? 'PIT' : ''];
    for (const c of cells) tr.append(h('td', '', c));
    body.append(tr);
  });
  table.append(body);
  // Where it goes wrong at this track: off-tracks by anyone and your incidents, round the lap.
  const risk = (await fetch(`/api/risk/${r.trackId}`).then((x) => (x.ok ? x.json() : null)).catch(() => null)) as { offtracks: number[]; mine: number[] } | null;
  if (risk && (risk.offtracks.some((v) => v) || risk.mine.some((v) => v))) {
    const heat = risk.offtracks.map((v, i) => v + 3 * (risk.mine[i] ?? 0));
    const max = Math.max(...heat, 1);
    const strip = h('div', 'risk-strip');
    heat.forEach((v, i) => {
      const cell = h('span', 'risk-cell');
      cell.style.setProperty('--h', String(v / max));
      cell.title = `${i}% of the lap: ${risk.offtracks[i] ?? 0} off-tracks, ${risk.mine[i] ?? 0} of your incidents`;
      strip.append(cell);
    });
    const rc = card('Where it goes wrong here');
    rc.append(h('p', 'dim small', 'Round the lap from the start line: off-tracks by everyone you have raced with here, and your incidents (counted three times). Brighter: more often.'), strip, h('div', 'risk-axis dim small', 'Start / finish → round the lap → start / finish'));
    el.append(top, head, charts, rc);
  } else el.append(top, head, charts);
  const lapsCard = card('Laps');
  lapsCard.append(table);
  el.append(lapsCard);
}

/** Progress per car and track over your sessions: your best laps' trend, a realistic best to
 *  aim for, and the goal most likely to help (consistency first while your laps vary a lot). */
function drawProgress(c: HTMLElement, all: HistorySummary[]) {
  c.replaceChildren(c.firstElementChild!);
  const by = new Map<string, HistorySummary[]>();
  for (const s of all) if (s.best) by.set(`${s.car} · ${s.track}`, [...(by.get(`${s.car} · ${s.track}`) ?? []), s]);
  const rows = [...by.entries()].filter(([, l]) => l.length >= 2).sort((a, b) => b[1][0].date - a[1][0].date).slice(0, 8);
  if (!rows.length) {
    c.append(h('p', 'dim small', 'Once you have driven a car at a track in two or more sessions, how your laps are coming on shows here.'));
    return;
  }
  const list = h('div', 'prog-list');
  for (const [name, l] of rows) {
    const bests = l.map((s) => s.best!).reverse(); // oldest first
    const allBest = Math.min(...bests);
    const recent = bests.slice(-3);
    // A realistic best: the middle of your last three sessions' bests, less the gain your
    // last sessions have been making (at most half a percent).
    const mid = [...recent].sort((a, b) => a - b)[Math.floor(recent.length / 2)];
    const gain = bests.length >= 3 ? Math.max(0, Math.min((bests[0] - bests.at(-1)!) / (bests.length - 1), mid * 0.005)) : 0;
    const target = Math.min(mid - gain, allBest + 0.3);
    const trend = bests.length >= 2 ? bests.at(-2)! - bests.at(-1)! : 0;
    const row = h('div', 'prog-row');
    row.append(
      h('span', 'prog-name', name),
      h('span', 'dim', `${l.length} sessions`),
      h('span', '', `best ${f.lapTime(allBest)}`),
      h('span', trend > 0 ? 'good' : trend < 0 ? 'bad' : 'dim', trend ? `${trend > 0 ? '▲' : '▼'} ${Math.abs(trend).toFixed(2)}s last time` : ''),
      h('span', 'prog-target', `aim for ${f.lapTime(target)}`),
    );
    list.append(row);
  }
  c.append(list, h('p', 'dim small', 'Aim for: the middle of your last three sessions’ best laps, less the time you have been finding each session. Set it as a practice goal for that car and track.'));
}

export const historyPage: Page = {
  id: 'history',
  title: 'Race history',
  render(el) {
    const rerender = () => this.render(el);
    if (open) {
      void detail(el, open, () => {
        open = '';
        rerender();
      });
      return;
    }
    const listCard = card('Your sessions');
    const search = h('input') as HTMLInputElement;
    search.type = 'search';
    search.placeholder = 'Search by track, car or session…';
    search.value = query;
    const list = h('div', 'hist-list');
    listCard.append(h('p', 'dim', 'Every session you drive is saved here, lap by lap, as you go. Click one for its debrief.'), search, list);
    const progress = card('Your progress');
    progress.append(h('p', 'dim small', 'Loading…'));
    el.replaceChildren(goalsCard(rerender), progress, listCard);
    let all: HistorySummary[] = [];
    const draw = () => {
      const q = query.trim().toLowerCase();
      const shown = all.filter((s) => !q || `${s.track} ${s.car} ${s.session} ${s.class}`.toLowerCase().includes(q));
      if (!shown.length) {
        list.replaceChildren(h('p', 'dim small', all.length ? 'No session matches.' : 'Nothing yet: drive a session and it shows here.'));
        return;
      }
      list.replaceChildren(
        ...shown.map((s) => {
          const row = h('button', 'hist-row');
          const race = s.session.toLowerCase().includes('race');
          const cls = h('span', 'hist-class', s.class || '–');
          cls.style.setProperty('--c', s.classColor || '#888');
          const goalsMet = s.goals ? [s.goals.lapMet, s.goals.consistencyMet, s.goals.cleanMet].filter(Boolean).length : 0;
          const goalsSet = s.goals ? [s.goals.lap, s.goals.consistency, s.goals.cleanLaps].filter((x) => x != null).length : 0;
          row.append(
            h('span', 'hist-date dim', date(s.date)),
            h('span', 'hist-track', s.track),
            h('span', 'hist-session', s.session),
            cls,
            h('span', 'hist-car dim', s.car),
            h('span', 'hist-result', race && s.finishPos ? `P${s.startPos || '?'} → P${s.finishPos}` : `${s.laps} laps`),
            h('span', 'hist-best', f.lapTime(s.best)),
            h('span', 'hist-inc', `${s.incidents}x`),
            h('span', 'hist-ir', race ? `${signedNum(s.irActual ?? s.irEstimate)} iR` : ''),
            h('span', 'hist-goals', goalsSet ? `${goalsMet}/${goalsSet} goals` : ''),
          );
          row.onclick = () => {
            open = s.id;
            rerender();
          };
          return row;
        }),
      );
    };
    search.oninput = () => {
      query = search.value;
      draw();
    };
    text(list, 'Loading…');
    void fetch('/api/history')
      .then((r) => r.json())
      .then((d: HistorySummary[]) => {
        all = d;
        draw();
        drawProgress(progress, d);
      })
      .catch(() => text(list, 'The sessions could not be loaded.'));
  },
};
