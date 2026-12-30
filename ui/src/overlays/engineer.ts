// Race engineer: spoken callouts of what the app works out, so you need not look away from
// the track: traffic, where you would rejoin if you stopped now, drivers worth knowing about,
// the corner your last lap lost most in, fuel saving, the weather, stops and driver changes,
// undercuts, incident hot spots and goals. Spoken with Windows' voices (the browser's speech),
// names said as you choose, with your own spellings for any it says wrong. A subtitle shows
// while it speaks; the rest of the time the overlay is hidden and not drawn.

import { h, text, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import { parseSpellings, speakName } from '../lib/speakName';
import type { EngCar, Engineer, GoalsLive, Player, Session, Status, Traffic } from '../lib/types';

/** A lap time as said aloud: "1 19.7" (the voice reads "1:19.683" badly). */
const lapSaid = (t: number) => (t >= 60 ? `${Math.floor(t / 60)} ${(t % 60).toFixed(1).padStart(4, '0')}` : t.toFixed(1));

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
    'Your race engineer on the radio, telling you your incidents and who with, and you can ask it questions (a hotkey or wheel button for each, or push to talk and ask out loud: Settings → Hotkeys → Race engineer): traffic, where you would rejoin if you pitted now, drivers worth knowing about (they dived on you before, they go off a lot), the corner your last lap lost most in, fuel saving, tyre calls in the rain, stops, driver changes and undercuts, spoken with Windows’ voices. Names said the way you set. A subtitle shows while it speaks.',
  topics: ['engineer', 'traffic', 'goals', 'session', 'player', 'status', 'ask'],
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
    {
      key: 'language',
      label: 'Language',
      type: 'select',
      default: 'clean',
      options: [
        ['clean', 'Clean'],
        ['mild', 'A bit salty (damn, bloody hell)'],
        ['full', 'Swears like a pit wall (strong language)'],
      ],
      group: 'Voice',
      help: 'How the engineer reacts to incidents, contact, lost time and the rain. Strong language is off unless you choose it',
    },
    { key: 'quietBraking', label: 'Wait while I brake', type: 'bool', default: true, group: 'Voice', help: 'Holds a message while you are braking hard, and says it once you are off the brakes' },
    { key: 'subtitle', label: 'Show what it says', type: 'bool', default: true, group: 'Voice' },
    { key: 'sayIncidents', label: 'My incidents, and who with (“4x, contact with Moreau”)', type: 'bool', default: true, group: 'Callouts' },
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

    // How names are said: tidied up (lib/speakName), your own spellings, the style chosen.
    const spellings = parseSpellings(String(s.pronounce ?? ''));
    const say = (c: EngCar | { name: string; number: string }) => speakName(c.name, c.number, String(s.names ?? 'last'), spellings);

    // Language: clean, or a bit (or a lot) saltier, as you set.
    const SALT: Record<string, Record<string, string[]>> = {
      mild: {
        incident: ['Bloody hell.', 'Damn.', 'Oh, come on.'],
        contact: ['Ugh, really?', 'Bloody hell.', 'Come on, mate.'],
        loss: ['Damn.', 'Bugger.'],
        rain: ['Here we go.', 'Bloody typical.'],
        short: ['Damn it.'],
        dive: ['Watch this clown.', 'Careful with this one.'],
        good: ['Get in!', 'Lovely.'],
      },
      full: {
        incident: ['Fuck.', 'Shit.', 'For fuck’s sake.'],
        contact: ['Fucking hell.', 'What the fuck was that.', 'Jesus Christ.'],
        loss: ['Shit.', 'Fuck me.', 'Bollocks.'],
        rain: ['Oh, for fuck’s sake.', 'Shit weather.'],
        short: ['Shit.', 'Fuck.'],
        dive: ['This idiot again.', 'Watch this fucking clown.'],
        good: ['Fuck yes!', 'Get in, you beauty!'],
      },
    };
    let saltN = 0;
    /** A word for the moment, or nothing with clean language (or now and then, so it stays
     *  a surprise). */
    const salt = (k: string) => {
      const lines = SALT[String(s.language ?? 'clean')]?.[k];
      if (!lines?.length || saltN++ % 3 === 2) return '';
      return `${lines[Math.floor(Math.random() * lines.length)]} `;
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
    let lastText = '';
    const next = () => {
      if (speaking || braking || !queue.length) return;
      queue.sort((a, b) => b.prio - a.prio);
      const m = queue.shift()!;
      if (m.prio < 5) lastText = m.text;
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
    let incidentSeen = -1;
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
      // Your incidents: how many points, what it was and who with.
      if (d.incident && d.incident.n !== incidentSeen) {
        const i = d.incident;
        if (incidentSeen >= 0 && s.sayIncidents !== false) {
          const where = i.corner ? ` at ${corner(i.corner)}` : '';
          const who = i.with ? say(i.with) : '';
          const what =
            i.kind === 'contact'
              ? `${salt('contact')}${i.points}x. Contact with ${who}${where}.`
              : i.kind === 'controlNear'
                ? `${salt('incident')}${i.points}x, loss of control${where}, with ${who} close.`
                : i.kind === 'control'
                  ? `${salt('incident')}${i.points}x, loss of control${where}.`
                  : i.kind === 'offTrack'
                    ? `${i.points}x, off track${where}.`
                    : `${salt('incident')}${i.points}x${where}.`;
          const limit = d.facts.incidentLimit;
          const total = ` You're on ${i.total}${limit ? `, limit ${limit}` : ''}.${limit && limit - i.total <= 4 ? ' Careful now.' : ''}`;
          radio(`inc${i.n}`, what + total, 4, 0);
        }
        incidentSeen = i.n;
      }
      // Drivers worth knowing about, once each per session, as they come close.
      if (s.sayOpponents !== false) {
        for (const o of d.opponents) {
          if (Math.abs(o.gap) > 1.5 || toldAbout.has(o.idx)) continue;
          toldAbout.add(o.idx);
          radio(`opp${o.idx}`, `${o.gap < 0 ? 'Behind you' : 'Ahead'}, ${say(o)}. ${o.notes[0][0].toUpperCase()}${o.notes[0].slice(1)}.${o.notes[0].includes('dived') ? ` ${salt('dive')}` : ''}`, 2, 5);
        }
      }
      if (newLap && !first) {
        // The corner the lap lost most in.
        if (s.sayCoach !== false && d.coach.corner && d.coach.loss >= 0.15) radio('coach', `${d.coach.loss >= 0.5 ? salt('loss') : ''}Lost ${tenths(d.coach.loss)} at ${corner(d.coach.corner)}.`, 1, 60);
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
        radio('weather', `${d.weather.call.startsWith('wets') ? salt('rain') : ''}${msg}`, 3, 90);
      }
      weatherCall = d.weather.call;
      latest = d;
    };
    let latest: Engineer | null = null;
    let session: Session | null = null;
    let traffic: Traffic | null = null;
    let goalsNow: GoalsLive | null = null;

    const rejoin = (d: Engineer, lead: string) => {
      const r = d.rejoin;
      if (r.at == null) return;
      const near = r.around[0];
      let msg = `${lead}, you rejoin ${near ? `${near.gap > 0 ? 'behind' : 'ahead of'} ${say(near)}${near.className ? ` in the ${near.className}` : ''}` : 'in clear air'}${r.corner ? `, at ${corner(r.corner)}` : ''}.`;
      if (r.faster) msg += ` ${r.faster[0].className} ${say(r.faster[0])} reaches you ${secs(r.faster[1])} later.`;
      radio('rejoin', msg, 2, 45);
    };

    /** Answers a question (a button, or a phrase heard by push to talk). */
    const answer = (q: string) => {
      const d = latest;
      const f = d?.facts;
      const reply = (msg: string) => radio(`ask${performance.now()}`, msg, 4, 0);
      if (q === 'listening') {
        if (s.subtitle !== false) {
          text(line, 'Listening…');
          toggle(root, 'auto-hidden', false);
        }
        return;
      }
      if (q === 'unheard') return reply('Say again?');
      if (q === 'noVoice') return reply('I can only hear you in the desktop app on Windows. Use the question buttons instead.');
      if (q === 'repeat') return reply(lastText || 'Nothing to repeat.');
      if (!d || !f || !d.connected) return reply('No session yet.');
      const gapSaid = (g: number) => `${Math.abs(g) < 1 ? tenths(g) : `${Math.abs(g).toFixed(1)} seconds`}`;
      const trendSaid = (t: number | null, ahead: boolean) => {
        if (t == null || Math.abs(t) < 0.05) return '';
        // Ahead: a positive trend is the gap growing (losing); behind, the car closing.
        const closing = ahead ? t < 0 : t > 0;
        return `, ${closing ? 'closing' : 'dropping back'} ${tenths(t)} a lap`;
      };
      switch (q) {
        case 'position':
          return reply(`P${f.classPosition}${f.classCars > 1 ? ` in class, of ${f.classCars}` : ''}${f.position && f.position !== f.classPosition ? `. P${f.position} overall` : ''}.`);
        case 'gaps':
          return reply([f.ahead ? `Ahead, ${say(f.ahead)}, ${gapSaid(f.ahead.gap)}${trendSaid(f.aheadTrend, true)}.` : 'Nobody ahead in class.', f.behind ? `Behind, ${say(f.behind)}, ${gapSaid(f.behind.gap)}${trendSaid(f.behindTrend, false)}.` : 'Nobody behind in class.'].join(' '));
        case 'ahead':
        case 'behind': {
          const c = q === 'ahead' ? f.ahead : f.behind;
          if (!c) return reply(`Nobody ${q} in class.`);
          return reply(`${q === 'ahead' ? 'Ahead' : 'Behind'}, ${say(c)}, number ${c.number}, ${gapSaid(c.gap)}.${c.notes.length ? ` ${c.notes[0][0].toUpperCase()}${c.notes[0].slice(1)}.` : ''}`);
        }
        case 'fuel': {
          if (f.fuelLaps == null) return reply('Fuel figures need a lap or two first.');
          let m = `${f.fuelLaps.toFixed(1)} laps of fuel.`;
          if (f.fuelAtFinish != null) m += f.fuelAtFinish >= 0 ? ` You make the finish with ${f.fuelAtFinish.toFixed(1)} litres spare.` : ` Short by ${(-f.fuelAtFinish).toFixed(1)} litres to the finish.`;
          if (d.fuelSave) m += ` Save ${d.fuelSave.savePerLap.toFixed(2)} a lap, or add ${f.fuelToAdd?.toFixed(0) ?? 'more'} at the stop.`;
          return reply(m);
        }
        case 'laps': {
          const parts = [] as string[];
          if (f.timeLeft != null) parts.push(`${Math.floor(f.timeLeft / 60)} minutes left`);
          if (f.lapsLeft != null) parts.push(`about ${Math.ceil(f.lapsLeft)} laps`);
          return reply(parts.length ? `${parts.join(', ')}.` : 'I do not know how long is left.');
        }
        case 'lastLap':
          return reply(f.lastLap ? `Last lap ${lapSaid(f.lastLap)}${f.bestLap && f.lastLap > f.bestLap ? `, ${tenths(f.lastLap - f.bestLap)} off your best` : f.bestLap && f.lastLap <= f.bestLap ? ', your best' : ''}.` : 'No lap time yet.');
        case 'best':
          return reply(f.bestLap ? `Best lap ${lapSaid(f.bestLap)}.` : 'No lap time yet.');
        case 'pit':
          if (!d.stint.available) return reply('Pit figures need a lap or two of fuel use first.');
          if (!d.stint.stops) return reply('No more stops needed. Fuel to the end.');
          return reply(`${d.stint.stops === 1 ? 'One stop' : `${d.stint.stops} stops`} to go.${d.stint.nextStopLap != null ? ` Box on lap ${d.stint.nextStopLap}, in ${Math.max(0, d.stint.nextStopLap - d.lap)} laps.` : ''}${d.stint.nextDriver ? ` ${d.stint.nextDriver} is next in the car.` : ''}`);
        case 'rejoin':
          lastSaid.delete('rejoin');
          return d.rejoin.at == null ? reply('I cannot work out the rejoin yet.') : rejoin(d, 'If you box now');
        case 'weather': {
          const w = session;
          const call = { wets: ' Box for wets.', slicks: ' Box for slicks.', wetsSoon: ' Wets soon.', slicksSoon: ' Slicks soon.', '': '' }[d.weather.call];
          return reply(w ? `Track ${w.wetnessLabel.toLowerCase()}, ${w.weatherTrend}. ${w.precipitation > 0 ? `Rain ${Math.round(w.precipitation * 100)} percent.` : 'No rain.'} Track ${Math.round(w.trackTemp)} degrees.${call}` : `Track ${d.weather.trend}.${call}`);
        }
        case 'incidents':
          return reply(`${f.incidents} incident${f.incidents === 1 ? '' : 's'}${f.incidentLimit ? `, the limit is ${f.incidentLimit}` : ''}.`);
        case 'traffic': {
          const c = traffic?.cars.find((x) => x.behind);
          const a = traffic?.cars.find((x) => !x.behind);
          return reply(c ? `${c.className} ${say(c)} reaches you in ${secs(c.meetIn)}${c.corner ? `, at ${corner(c.corner)}` : ''}.${a ? ` You catch ${a.className} ${say(a)} in ${secs(a.meetIn)}.` : ''}` : a ? `No faster cars close. You catch ${a.className} ${say(a)} in ${secs(a.meetIn)}.` : 'No traffic close.');
        }
        case 'undercut': {
          const u = d.undercut.find((x) => x.kind === 'undercut' && x.car);
          const c = d.undercut.find((x) => x.kind === 'cover' && x.car);
          return reply(u?.car ? `Pit now and you come out about ${tenths(u.margin)} ${u.margin >= 0 ? 'ahead of' : 'behind'} ${say(u.car)}.` : c?.car ? `No undercut for you. ${say(c.car)} could undercut you if they pit first.` : 'No undercut on right now.');
        }
        case 'coach':
          return reply(d.coach.corner ? `Your last lap lost most at ${corner(d.coach.corner)}, ${tenths(d.coach.loss)} on your best.` : 'Nothing big. That lap was close to your best everywhere.');
        case 'goals': {
          const g = goalsNow;
          if (!g?.set) return reply('No goals set for this car and track.');
          const parts = [] as string[];
          if (g.lap != null) parts.push(g.lapMet ? 'lap time goal done' : g.best != null ? `${tenths(g.best - g.lap)} off your lap time goal` : 'no lap time yet');
          if (g.consistency != null) parts.push(g.consistencyMet ? 'consistency done' : g.spread != null ? `spread ${g.spread.toFixed(2)}, target ${g.consistency.toFixed(2)}` : 'consistency needs three clean laps');
          if (g.cleanLaps != null) parts.push(g.cleanMet ? 'clean laps done' : `${g.streak} of ${g.cleanLaps} clean laps`);
          return reply(`${parts.join('. ')}.`);
        }
      }
    };
    let askSeen = -1;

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
        if (topic === 'ask') {
          // A question: answered when new (one sent before this window opened is not news).
          const a = data as { q: string; at: number; n: number };
          if (a.n !== askSeen && Date.now() - a.at < 10000) answer(a.q);
          askSeen = a.n;
          return;
        }
        if (topic === 'session') {
          session = data as Session;
          if (!(data as Session).connected) {
            lap = -1;
            riskSaid = false;
            toldAbout.clear();
          }
          return;
        }
        if (topic === 'traffic') traffic = data as Traffic;
        if (topic === 'traffic' && s.sayTraffic !== false) {
          const c = (data as Traffic).cars.find((x) => x.behind && x.meetIn <= 12);
          if (c) radio(`traffic${c.idx}`, `${c.className} ${say(c)} behind, with you in ${secs(c.meetIn)}${c.corner ? `, at ${corner(c.corner)}` : ''}.`, 2, 40);
          return;
        }
        if (topic === 'goals') goalsNow = data as GoalsLive;
        if (topic === 'goals' && s.sayGoals !== false) {
          const g = data as GoalsLive;
          // Met before this window opened: not news.
          if (g.set && goalsMet) {
            if (g.lapMet && !goalsMet.lap) radio('goalLap', `${salt('good')}Goal. That is your target lap time.`, 2, 5);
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
