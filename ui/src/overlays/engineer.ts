// Race engineer: spoken callouts of what the app works out, so you need not look away from
// the track: traffic, where you would rejoin if you stopped now, drivers worth knowing about,
// the corner your last lap lost most in, fuel saving, the weather, stops and driver changes,
// undercuts, incident hot spots and goals. Spoken with Windows' voices (the browser's speech),
// names said as you choose, with your own spellings for any it says wrong. A subtitle shows
// while it speaks; the rest of the time the overlay is hidden and not drawn.

import { h, text, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { EngCar, Engineer, GoalsLive, Player, Session, Status, Traffic } from '../lib/types';

const NUMBERS = ['zero', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten'];

/** "T7 Fuchsröhre" → "turn 7, Fuchsröhre" (the voice reads numbers well; "T7" it spells). */
const corner = (c: string) => c.replace(/^T(\d+[a-z]?(?:-\d+[a-z]?)?)\s*/i, (_, n: string) => `turn ${n.replace('-', ' to ')}${c.length > n.length + 1 ? ', ' : ''}`).trim();

const tenths = (s: number) => {
  const t = Math.round(Math.abs(s) * 10);
  if (t < 10) return `${NUMBERS[t] ?? t} tenth${t === 1 ? '' : 's'}`;
  return `${(Math.abs(s)).toFixed(1)} seconds`;
};
const secs = (s: number) => (s < 60 ? `${Math.round(s)} seconds` : `${Math.floor(s / 60)} minute${s >= 120 ? 's' : ''} ${Math.round(s % 60)}`);

export const engineer: OverlayDef = {
  kind: 'engineer',
  since: '2.2.2',
  cpu: 'low',
  name: 'Race engineer (voice)',
  description:
    'Your race engineer on the radio: traffic, where you would rejoin if you pitted now, drivers worth knowing about (they dived on you before, they go off a lot), the corner your last lap lost most in, fuel saving, tyre calls in the rain, stops, driver changes and undercuts, spoken with Windows’ voices. Names said the way you set. A subtitle shows while it speaks.',
  topics: ['engineer', 'traffic', 'goals', 'session', 'player', 'status'],
  rates: { player: 10 },
  size: [460, 70],
  commonDefaults: { hideWhenNotDriving: true },
  settings: [
    { key: 'voice', label: 'Voice (part of its name)', type: 'text', default: '', placeholder: 'e.g. Ryan, Sonia, Guy', group: 'Voice', help: 'One of the voices installed in Windows (Settings → Time & language → Speech adds more). Empty: Windows’ default' },
    { key: 'rate', label: 'Speed', type: 'number', default: 1.1, min: 0.6, max: 1.8, step: 0.05, group: 'Voice' },
    { key: 'volume', label: 'Volume', type: 'number', default: 90, min: 10, max: 100, step: 5, unit: '%', group: 'Voice' },
    {
      key: 'names',
      label: 'Say drivers as',
      type: 'select',
      default: 'last',
      options: [
        ['last', 'Last name (Vanthoor)'],
        ['full', 'Full name (Laurens Vanthoor)'],
        ['first', 'First name (Laurens)'],
        ['number', 'Car number (car 6)'],
      ],
      group: 'Voice',
    },
    {
      key: 'pronounce',
      label: 'How to say names',
      type: 'text',
      multiline: true,
      default: '',
      placeholder: 'Vanthoor = Van-tor\nHülkenberg = Hool-ken-bairg',
      group: 'Voice',
      help: 'One a line: the name (or part of it) = how it sounds. Spell it the way you would say it',
    },
    { key: 'quietBraking', label: 'Wait while I brake', type: 'bool', default: true, group: 'Voice', help: 'Holds a message while you are braking hard, and says it once you are off the brakes' },
    { key: 'subtitle', label: 'Show what it says', type: 'bool', default: true, group: 'Voice' },
    { key: 'sayTraffic', label: 'Faster cars catching me', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayRejoin', label: 'Where I would rejoin (before a stop and on pit road)', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayOpponents', label: 'Drivers worth knowing about', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayCoach', label: 'The corner my last lap lost most in', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayFuel', label: 'Fuel saving', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayWeather', label: 'Tyre calls in the rain', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayStint', label: 'Stops and driver changes', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayUndercut', label: 'Undercuts', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayRisk', label: 'Where it goes wrong at this track (at the start)', type: 'bool', default: true, group: 'Callouts' },
    { key: 'sayGoals', label: 'Practice goals reached', type: 'bool', default: true, group: 'Callouts' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    root.classList.add('engineer', 'auto-hidden');
    const icon = h('span', 'en-icon');
    icon.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 14v-3a8 8 0 0 1 16 0v3"/><rect x="2" y="13" width="4" height="7" rx="1.5"/><rect x="18" y="13" width="4" height="7" rx="1.5"/></svg>';
    const line = h('span', 'en-line');
    root.append(icon, line);

    // How names are said: your own spellings first, then the style chosen.
    const spellings: [RegExp, string][] = String(s.pronounce ?? '')
      .split('\n')
      .map((l) => l.split('='))
      .filter((p) => p.length === 2 && p[0].trim() && p[1].trim())
      .map(([a, b]) => [new RegExp(`\\b${a.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\b`, 'gi'), b.trim()]);
    const say = (c: EngCar | { name: string; number: string }) => {
      const parts = c.name.replace(/\s*\(.*\)$/, '').trim().split(/\s+/);
      let n = s.names === 'full' ? parts.join(' ') : s.names === 'first' ? parts[0] : s.names === 'number' ? `car ${c.number}` : (parts.at(-1) ?? c.name);
      if (s.names !== 'number') for (const [re, to] of spellings) n = n.replace(re, to);
      return n;
    };

    // The radio: one message at a time, the most important first, none said twice in a row.
    let voice: SpeechSynthesisVoice | null = null;
    const pickVoice = () => {
      const want = String(s.voice ?? '').trim().toLowerCase();
      const all = speechSynthesis.getVoices();
      voice = (want && all.find((v) => v.name.toLowerCase().includes(want))) || all.find((v) => v.default) || all[0] || null;
    };
    pickVoice();
    speechSynthesis.onvoiceschanged = pickVoice;
    const queue: { text: string; prio: number }[] = [];
    let speaking = false;
    let braking = false;
    let hideTimer = 0;
    const lastSaid = new Map<string, number>();
    const next = () => {
      if (speaking || braking || !queue.length) return;
      queue.sort((a, b) => b.prio - a.prio);
      const m = queue.shift()!;
      const u = new SpeechSynthesisUtterance(m.text);
      if (voice) u.voice = voice;
      u.rate = Number(s.rate) || 1.1;
      u.volume = (Number(s.volume) || 90) / 100;
      speaking = true;
      if (s.subtitle !== false) {
        text(line, m.text);
        toggle(root, 'auto-hidden', false);
      }
      let finished = false;
      const done = () => {
        if (finished) return;
        finished = true;
        clearTimeout(guard);
        speaking = false;
        clearTimeout(hideTimer);
        hideTimer = window.setTimeout(() => toggle(root, 'auto-hidden', true), 2500);
        next();
      };
      u.onend = done;
      u.onerror = done;
      // Should the end never be reported (no audio device, the voice going away), the radio is
      // not left silent: done after about as long as the message takes to say.
      const guard = window.setTimeout(done, 3000 + m.text.length * 90 / (Number(s.rate) || 1.1));
      speechSynthesis.speak(u);
    };
    /** Says something unless the same kind was said in the last `gap` seconds. */
    const radio = (kind: string, msg: string, prio = 1, gap = 30) => {
      const now = performance.now() / 1000;
      if ((lastSaid.get(kind) ?? -1e9) > now - gap) return;
      lastSaid.set(kind, now);
      // Old low-priority news is dropped rather than read out late.
      if (queue.length > 3) queue.splice(0, queue.length, ...queue.filter((q) => q.prio >= 2));
      queue.push({ text: msg, prio });
      next();
    };

    let editing = false;
    let lap = -1;
    let inPits = false;
    let weatherCall = '';
    let changeDue = false;
    let riskSaid = false;
    const toldAbout = new Set<number>();
    let goalsMet: { lap: boolean; consistency: boolean; clean: boolean } | null = null;

    const onEngineer = (d: Engineer) => {
      if (!d.connected) return;
      const newLap = d.lap !== lap;
      const first = lap < 0;
      lap = d.lap;
      // At the start of a race: where it goes wrong here.
      if (s.sayRisk !== false && !riskSaid && d.race && d.risk.length) {
        riskSaid = true;
        radio('risk', `Careful at ${d.risk.slice(0, 2).map((r) => corner(r[0])).join(' and ')}. That is where it goes wrong here most.`, 1, 600);
      }
      // Drivers worth knowing about, once each per session, as they come close.
      if (s.sayOpponents !== false) {
        for (const o of d.opponents) {
          if (Math.abs(o.gap) > 1.5 || toldAbout.has(o.idx)) continue;
          toldAbout.add(o.idx);
          radio(`opp${o.idx}`, `${o.gap < 0 ? 'Behind you' : 'Ahead'}, ${say(o)}. ${o.notes[0][0].toUpperCase()}${o.notes[0].slice(1)}.`, 2, 5);
        }
      }
      if (newLap && !first) {
        // The corner the lap lost most in.
        if (s.sayCoach !== false && d.coach.corner && d.coach.loss >= 0.15) radio('coach', `Lost ${tenths(d.coach.loss)} at ${corner(d.coach.corner)}.`, 1, 60);
        // Fuel saving, every few laps while it is needed.
        if (s.sayFuel !== false && d.fuelSave && d.fuelSave.liftPerLap >= 0.1) {
          const where = d.fuelSave.corners.slice(0, 2).map(corner).join(' and ');
          radio('fuel', `Fuel. Save ${d.fuelSave.savePerLap.toFixed(2)} litres a lap. Lift ${d.fuelSave.liftPerLap.toFixed(1)} seconds a lap, into ${where}.`, 2, 180);
        }
        // A stop next lap: where you would come out.
        if (s.sayStint !== false && d.stint.nextStopLap != null && d.stint.nextStopLap - d.lap === 1) radio('box', 'Box next lap.', 3, 120);
        if (s.sayRejoin !== false && d.stint.nextStopLap != null && d.stint.nextStopLap - d.lap <= 1) rejoin(d, 'If you box now');
        // Undercuts.
        if (s.sayUndercut !== false) {
          const u = d.undercut.find((x) => x.kind === 'undercut' && x.car && x.margin > 0);
          if (u?.car) radio('undercut', `Undercut on ${say(u.car)} is on. Pit now and you come out about ${tenths(u.margin)} ahead.`, 2, 300);
          const c = d.undercut.find((x) => x.kind === 'cover' && x.car && x.margin < 0);
          if (c?.car) radio('cover', `${say(c.car)} could undercut you if they pit first.`, 1, 300);
        }
      }
      // Driver changes.
      if (s.sayStint !== false && d.stint.changeDue && !changeDue) radio('swap', `Driver change at the next stop${d.stint.nextDriver ? `. ${d.stint.nextDriver} is next` : ''}.`, 3, 300);
      changeDue = d.stint.changeDue;
      // Tyre calls.
      if (s.sayWeather !== false && d.weather.call && d.weather.call !== weatherCall) {
        const msg = { wets: 'Track is wet. Box for wets.', slicks: 'Track is dry enough. Box for slicks.', wetsSoon: 'Rain is coming in. Wets soon.', slicksSoon: 'Track is drying. Slicks soon.' }[d.weather.call];
        radio('weather', msg, 3, 90);
      }
      weatherCall = d.weather.call;
      latest = d;
    };
    let latest: Engineer | null = null;

    const rejoin = (d: Engineer, lead: string) => {
      const r = d.rejoin;
      if (r.at == null) return;
      const near = r.around[0];
      let msg = `${lead}, you rejoin ${near ? `${near.gap > 0 ? 'behind' : 'ahead of'} ${say(near)}${near.className ? ` in the ${near.className}` : ''}` : 'in clear air'}${r.corner ? `, at ${corner(r.corner)}` : ''}.`;
      if (r.faster) msg += ` ${r.faster[0].className} ${say(r.faster[0])} reaches you ${secs(r.faster[1])} later.`;
      radio('rejoin', msg, 2, 45);
    };

    return {
      update(topic, data) {
        if (topic === 'status') {
          const was = editing;
          editing = !!(data as Status).editMode;
          // Moving overlays: a radio check, to hear the voice and its settings.
          if (editing && !was) {
            pickVoice();
            radio('check', `Radio check. ${say({ name: 'Laurens Vanthoor', number: '6' })} is your test name.`, 5, 5);
          }
          return;
        }
        if (topic === 'player') {
          const p = data as Player;
          const was = braking;
          braking = s.quietBraking !== false && p.brake > 0.3;
          if (was && !braking) next();
          // On pit road: where you will come out.
          const pits = !!(p as Player & { onPitRoad?: boolean }).onPitRoad;
          if (pits && !inPits && latest && s.sayRejoin !== false) rejoin(latest, 'Coming out');
          inPits = pits;
          return;
        }
        if (topic === 'session') {
          if (!(data as Session).connected) {
            lap = -1;
            riskSaid = false;
            toldAbout.clear();
          }
          return;
        }
        if (topic === 'traffic' && s.sayTraffic !== false) {
          const c = (data as Traffic).cars.find((x) => x.behind && x.meetIn <= 12);
          if (c) radio(`traffic${c.idx}`, `${c.className} ${say(c)} behind, with you in ${secs(c.meetIn)}${c.corner ? `, at ${corner(c.corner)}` : ''}.`, 2, 40);
          return;
        }
        if (topic === 'goals' && s.sayGoals !== false) {
          const g = data as GoalsLive;
          // Met before this window opened: not news.
          if (g.set && goalsMet) {
            if (g.lapMet && !goalsMet.lap) radio('goalLap', 'Goal. That is your target lap time.', 2, 5);
            if (g.consistencyMet && !goalsMet.consistency) radio('goalCons', 'Goal. Consistency target reached.', 2, 5);
            if (g.cleanMet && !goalsMet.clean) radio('goalClean', `Goal. ${g.cleanLaps} clean laps in a row.`, 2, 5);
          }
          goalsMet = g.set ? { lap: g.lapMet, consistency: g.consistencyMet, clean: g.cleanMet } : null;
          return;
        }
        if (topic === 'engineer' && !editing) onEngineer(data as Engineer);
      },
    };
  },
};
