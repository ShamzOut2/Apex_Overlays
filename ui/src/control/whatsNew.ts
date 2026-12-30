// "What's new": the screen shown the first time a new version of the app opens, the NEW marks
// on what came in it, and "Show me the changes": a short tour that goes to each key change in
// the app and points it out.

import { h, text } from '../lib/dom';
import { releaseNotes } from './releaseNotes';
import { save, state } from './state';

/** A key change to point out: where it is (the page and the element), and what to say. */
export interface TourStop {
  /** The app version it came in (stops for versions you already had are left out). */
  since: string;
  /** The page it is on (its #id), and what to point at there; with nothing to point at, the
   *  tip shows in the middle of the page. */
  page: string;
  target?: string;
  /** Pointed at instead when `target` is not there (e.g. not connected to Garage 61 yet). */
  fallback?: string;
  title: string;
  text: string;
}

/** The key changes, newest version first. */
export const STOPS: TourStop[] = [
  {
    since: '2.3.2',
    page: 'planner',
    title: 'Plan your race',
    text: 'New: the Stint planner. Plan a race before it starts (drivers, stint lengths, fuel and tyres at each stop) and the app lays it out. In the race the Stint planner overlay works the plan out again from your real laps and fuel, the race engineer calls the stops from it, and the “Next stop as planned” pit button sets them up in iRacing.',
  },
  {
    since: '2.3.1',
    page: 'overlays',
    title: 'Stream chat',
    text: 'New overlay: Stream chat (in Stream & tools). Your Twitch chat on screen while you drive, from just your channel name, no login. Messages fade after a while and it hides when chat is quiet; deleted messages and timeouts vanish as on Twitch, and subs, raids, cheers and first-time chatters stand out.',
  },
  {
    since: '2.3.0',
    page: 'history',
    title: 'Race history, goals, traffic and a race engineer',
    text: 'Every session you drive is saved here with a debrief: position and lap times lap by lap, incidents, fuel, and your actual iRating and SR change once the next session loads. Set practice goals for a car and track here too. New overlays: Practice goals; Traffic, which tells you where the next faster class car will catch you; Strategy calls; and Race engineer, a voice on the radio (eight natural voices, offline) for traffic, rejoins, incidents, drivers worth knowing about, coaching, fuel, tyres and stops, and you can ask it questions by button or out loud.',
  },
  {
    since: '2.2.1',
    page: 'overlays',
    target: '.layout-menu summary',
    title: 'Layouts for your car',
    text: 'Layouts → 🏎 on a layout: the car classes it is for (GT3, GT4, TCR and more, as many as you like), or particular cars. Getting into one of those cars switches to it, with the session types (P Q W R) too if you tick them: a GT3 race layout, a TCR one, one for qualifying in any car.',
  },
  {
    since: '2.2.0',
    page: 'general',
    target: '.field[data-key="overlayWindows"]',
    title: 'One window for all your overlays',
    text: 'Your overlays now share one see-through window on each monitor, each exactly where you put it: less for Windows to draw and less memory. Moving, resizing and edit mode work as before. General → Performance → Overlay windows switches back to a window for each.',
  },
  {
    since: '2.0.9',
    page: 'theme',
    target: '.field[data-key="design"]',
    title: 'Three designs for the data overlays',
    text: 'Theme → Design: Classic, Modern (pit wall) or Professional (tiles), for the standings, relative, fuel calculator and the other data overlays at once. Standings and Relative can keep a look of their own under Layout → Look.',
  },
  {
    since: '2.0.8',
    page: 'general',
    title: 'Less drawing work while you drive',
    text: 'Driver inputs, Input graph and Track map have a Smoothness setting: redraw 30, 20 or 15 times a second for less CPU. Monitoring → While you drive shows the difference after a stint.',
  },
  {
    since: '2.0.6',
    page: 'general',
    target: '.cost-list',
    title: 'Lighter overlays, and which one costs what',
    text: 'The overlays wake up less: each window is sent only as many updates as it draws, hidden overlays get their data once a second, and overlays that hide when you leave the car no longer take the 60 Hz car data just to know when. General → Performance → Monitoring now lists each overlay’s own work, busiest first, so you can see where the CPU goes.',
  },
  {
    since: '2.0.3',
    page: 'overlays',
    title: 'Track maps, checked against iRacing’s',
    text: 'Turn numbers sit on the right stretch of track (checked on every layout), lettered turns show as iRacing writes them (Road Atlanta’s T10a and T10b), and the pit lane is one clear lane with PIT IN, PIT OUT and, where iRacing has one, the exit road to the blue line.',
  },
  {
    since: '2.0.3',
    page: 'overlays',
    title: 'Fuel and Garage 61 fixes',
    text: 'The race fuel average now uses the race’s own laps (practice laps made it read high), and Garage 61 waits when Garage 61 asks instead of hitting its rate limit. The Garage 61 overlay now opens.',
  },
  {
    since: '2.0.2',
    page: 'overlays',
    target: '.add-btn',
    title: 'Three new overlays for racing',
    text: 'Dive-bomb alert warns while you brake if the car behind can’t stop behind you. Pre-race check looks over your fuel and settings on the grid against your last race in the car. Start practice times every start: reaction, launch, 0–100 and places gained. All under Add overlay, marked NEW.',
  },
  {
    since: '2.0.2',
    page: 'overlays',
    title: 'How consistent you are, on the track map',
    text: 'Track map → Consistency → Colour the track by how consistent you are: green where you drive a stretch the same every lap, red where you don’t, from your last clean laps. The red parts are the corners to work on.',
  },
  {
    since: '2.0.1',
    page: 'overlays',
    target: '.ov-list',
    title: 'Your overlays, grouped',
    text: 'The overlay list now groups your overlays by what they are for (timing, driving, track, car and strategy, Garage 61), with an icon each, how many are on, and a search once you have a few.',
  },
  {
    since: '2.0.1',
    page: 'overlays',
    target: '.add-btn',
    title: 'Two new Garage 61 overlays',
    text: 'Braking points counts down to where the Garage 61 reference lap brakes (3, 2, 1, BRAKE) with its gear and speed in the corner. Speed trace draws your speed round the lap against the reference lap’s. Both are under Add overlay → Garage 61, marked NEW.',
  },
  {
    since: '2.0.1',
    page: 'garage61',
    target: '.g61-picks',
    fallback: 'a[href="#garage61"]',
    title: 'Pick the lap to drive against',
    text: 'Every lap of your Garage 61 analyses in the car and track you drive, each with Drive against. The lap you pick becomes the delta, ghost car, braking points and reference pedals.',
  },
  {
    since: '2.0.1',
    page: 'garage61',
    target: '.field[data-key="ghostToIracing"]',
    title: 'The reference lap in iRacing too',
    text: 'Puts the reference lap into iRacing’s lap files, so iRacing’s own delta can compare with it (in iRacing: Options → Split time delta → the G61 lap). Your own best lap file is left alone.',
  },
  {
    since: '2.0.1',
    page: 'overlays',
    title: 'Garage 61 in more overlays',
    text: 'The delta bar can compare with your Garage 61 best, your teams’ best or your analysis lap, the data box has Garage 61 fields, and the Garage 61 overlay has a new design. Look for NEW beside the settings that came in this version.',
  },
];

/** Version numbers ("2.0.1" → [2, 0, 1]). */
const parse = (v: string) => v.replace(/^v/i, '').split('.').map((x) => Number(x) || 0);
/** a > b, number by number. */
export function newer(a: string, b: string): boolean {
  const x = parse(a);
  const y = parse(b);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const d = (x[i] ?? 0) - (y[i] ?? 0);
    if (d) return d > 0;
  }
  return false;
}

/** The version this one was updated from (before "What's new" was kept, 2.0.0). */
const from = () => state.config?.whatsNew?.from || '2.0.0';
const current = () => state.status?.version ?? '';

/** Whether something that came in `since` is new to you: after the version you came from,
 *  and in this one (not in a version still to come). */
export function isNew(since: string | undefined): boolean {
  if (!since || !current()) return false;
  return newer(since, from()) && !newer(since, current());
}

/** The NEW mark, with what it means. */
export function newBadge(since: string | undefined, what = 'This'): HTMLElement[] {
  if (!isNew(since)) return [];
  const b = h('span', 'new-badge', 'NEW');
  b.title = `${what} is new in version ${current()}`;
  return [b];
}

/** This version's key changes (the tour's stops). */
const stopsNow = () => STOPS.filter((s) => isNew(s.since));

// --- The tour -------------------------------------------------------------------------------

let tourEl: HTMLElement | null = null;

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** The element to point at on the page now, once it is drawn (null: none). */
async function find(stop: TourStop): Promise<HTMLElement | null> {
  for (let i = 0; i < 25; i++) {
    const el = (stop.target && document.querySelector<HTMLElement>(stop.target)) || null;
    if (el && el.offsetParent !== null) return el;
    await wait(100);
  }
  return (stop.fallback && document.querySelector<HTMLElement>(stop.fallback)) || null;
}

function endTour() {
  tourEl?.remove();
  tourEl = null;
  document.body.classList.remove('touring');
}

/** Goes to each key change and points it out, one at a time. */
export async function startTour(stops = stopsNow()) {
  endTour();
  if (!stops.length) return;
  const back = h('div', 'tour');
  const spot = h('div', 'tour-spot');
  const tip = h('div', 'tour-tip');
  back.append(spot, tip);
  document.body.append(back);
  document.body.classList.add('touring');
  tourEl = back;
  let i = 0;
  let token = 0;
  const show = async () => {
    const me = ++token;
    const stop = stops[i];
    if (location.hash !== `#${stop.page}`) location.hash = stop.page;
    tip.classList.add('moving');
    const el = await find(stop);
    if (me !== token || !tourEl) return;
    const count = h('span', 'tour-count', `${i + 1} of ${stops.length}`);
    const title = h('h3', '', stop.title);
    const body = h('p', '', stop.text);
    const bar = h('div', 'tour-bar');
    const prev = h('button', 'subtle', 'Back');
    prev.disabled = i === 0;
    prev.onclick = () => {
      i--;
      void show();
    };
    const next = h('button', 'primary', i === stops.length - 1 ? 'Done' : 'Next');
    next.onclick = () => {
      if (i === stops.length - 1) endTour();
      else {
        i++;
        void show();
      }
    };
    const skip = h('button', 'subtle tour-skip', 'End tour');
    skip.onclick = endTour;
    bar.append(skip, prev, next);
    tip.replaceChildren(count, title, body, bar);
    const place = () => {
      if (!el) {
        spot.style.display = 'none';
        tip.style.left = `${Math.max(16, (window.innerWidth - tip.offsetWidth) / 2)}px`;
        tip.style.top = `${Math.max(16, (window.innerHeight - tip.offsetHeight) / 2)}px`;
        return;
      }
      const r = el.getBoundingClientRect();
      const pad = 6;
      spot.style.display = '';
      Object.assign(spot.style, { left: `${r.left - pad}px`, top: `${r.top - pad}px`, width: `${r.width + pad * 2}px`, height: `${r.height + pad * 2}px` });
      // Beside it where there is room (right, then below, then above, then left).
      const tw = tip.offsetWidth;
      const th = tip.offsetHeight;
      const W = window.innerWidth;
      const H = window.innerHeight;
      let x: number;
      let y: number;
      if (r.right + 16 + tw < W) {
        x = r.right + 16;
        y = r.top;
      } else if (r.bottom + 16 + th < H) {
        x = r.left;
        y = r.bottom + 16;
      } else if (r.top - 16 - th > 0) {
        x = r.left;
        y = r.top - 16 - th;
      } else {
        x = r.left - 16 - tw;
        y = r.top;
      }
      tip.style.left = `${Math.min(W - tw - 12, Math.max(12, x))}px`;
      tip.style.top = `${Math.min(H - th - 12, Math.max(12, y))}px`;
    };
    if (el) el.scrollIntoView({ block: 'center', behavior: 'smooth' });
    await wait(el ? 350 : 0);
    if (me !== token) return;
    place();
    tip.classList.remove('moving');
    next.focus();
    back.onkeydown = (e) => {
      if (e.key === 'Escape') endTour();
      if (e.key === 'ArrowRight') next.click();
      if (e.key === 'ArrowLeft' && !prev.disabled) prev.click();
    };
    window.onresize = () => tourEl && place();
  };
  await show();
}

// --- The "What's new" screen ----------------------------------------------------------------

/** Marks this version's "What's new" as seen (and keeps the version you came from). */
function markSeen() {
  const cfg = state.config;
  const v = current();
  if (!cfg || !v) return;
  const seen = cfg.whatsNew?.seen ?? '';
  if (seen === v) return;
  cfg.whatsNew = { seen: v, from: seen && newer(v, seen) ? seen : from() };
  save(true, true);
}

/** The "What's new" screen: this version's key changes, "Show me the changes", and all of its
 *  notes. */
export async function showWhatsNew() {
  document.querySelector('.whats-new-back')?.remove();
  const back = h('div', 'modal-back whats-new-back');
  const dlg = h('div', 'modal whats-new');
  const close = () => {
    back.remove();
    markSeen();
  };
  back.onclick = (e) => {
    if (e.target === back) close();
  };
  const v = current();
  const head = h('div', 'wn-head');
  const title = h('div', '');
  title.append(h('span', 'wn-kicker', 'What’s new'), h('h2', '', `Apex Overlays ${v}`));
  const x = h('button', 'subtle', '✕');
  x.onclick = close;
  head.append(title, x);
  const stops = stopsNow();
  const cards = h('div', 'wn-cards');
  for (const s of stops) {
    const c = h('div', 'wn-card');
    c.append(h('b', '', s.title), h('p', 'dim small', s.text));
    cards.append(c);
  }
  const bar = h('div', 'toolbar wn-bar');
  const tour = h('button', 'primary', 'Show me the changes');
  tour.onclick = () => {
    close();
    void startTour(stops);
  };
  const later = h('button', 'subtle', 'Close');
  later.onclick = close;
  if (stops.length) bar.append(tour);
  bar.append(later);
  const all = h('details', 'wn-all');
  all.append(h('summary', '', 'Everything in this version'));
  const notesBox = h('div', 'dim small', 'Loading…');
  all.append(notesBox);
  dlg.append(head, ...(stops.length ? [cards] : []), bar, all);
  back.append(dlg);
  document.body.append(back);
  back.onkeydown = (e) => {
    if (e.key === 'Escape') close();
  };
  tour.focus();
  try {
    const r = await fetch('/api/whats-new');
    const d = (await r.json()) as { version: string; notes: string };
    if (d.notes) notesBox.replaceWith(releaseNotes(d.notes));
    else text(notesBox, 'The notes for this version are not in this build.');
  } catch {
    text(notesBox, 'The notes could not be loaded.');
  }
  if (!stops.length) all.open = true;
}

/** On opening the settings: the "What's new" screen once per new version. */
export function whatsNewOnStart() {
  const v = current();
  const cfg = state.config;
  if (!v || !cfg || cfg.whatsNew?.seen === v) return false;
  // A fresh install (never opened before, no overlays yet): nothing is "new" to someone who has
  // not used it. Noted as seen, quietly; it shows from the next version on.
  if (!cfg.whatsNew?.seen && !cfg.overlays.length && !(cfg.layouts ?? []).length) {
    cfg.whatsNew = { seen: v, from: v };
    save(true, true);
    return false;
  }
  void showWhatsNew();
  return true;
}
