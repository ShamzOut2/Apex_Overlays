// Race engineer: spoken callouts of what the app works out, so you need not look away from
// the track: traffic, where you would rejoin if you stopped now, drivers worth knowing about,
// the corner your last lap lost most in, fuel saving, the weather, stops and driver changes,
// undercuts, incident hot spots and goals. Spoken with Windows' voices (the browser's speech),
// names said as you choose, with your own spellings for any it says wrong. A subtitle shows
// while it speaks; the rest of the time the overlay is hidden and not drawn.

import { h, text, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import { parseSpellings, speakName } from '../lib/speakName';
import type { EngCar, Engineer, GoalsLive, Player, Session, Status, Traffic, StintPlanLive } from '../lib/types';

/** A lap time as said aloud: "1 19.7" (the voice reads "1:19.683" badly). */
/** Units for what is said: the app's (Settings → Units, the game's when automatic). */
let imperial = false;
const fuelSaid = (litres: number, digits = 1) => (imperial ? `${(litres / 3.785).toFixed(digits)} gallons` : `${litres.toFixed(digits)} litres`);
const tempSaid = (c: number, unit = true) => `${Math.round(imperial ? c * 1.8 + 32 : c)}${unit ? ' degrees' : ''}`;
/** A lap time read out: "1 22.7" (rounded to the tenth first, so 1:59.97 is "2 00.0"). */
const lapSaid = (t: number) => {
  const d = Math.round(t * 10);
  return d >= 600 ? `${Math.floor(d / 600)} ${((d % 600) / 10).toFixed(1).padStart(4, '0')}` : (d / 10).toFixed(1);
};

const NUMBERS = ['zero', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten'];

/** "T7 Fuchsröhre" → "turn 7, Fuchsröhre" (the voice reads numbers well; "T7" it spells). */
const corner = (c: string) => c.replace(/^T(\d+[a-z]?(?:-\d+[a-z]?)?)\s*/i, (_, n: string) => `turn ${n.replace('-', ' to ')}${c.length > n.length + 1 ? ', ' : ''}`).trim();

/** A sentence's first letter in capitals ("turn 4, The Kink, ..." at the start of one). */
const cap = (t: string) => (t ? t[0].toUpperCase() + t.slice(1) : t);

const tenths = (s: number) => {
  const t = Math.round(Math.abs(s) * 10);
  if (t < 10) return `${NUMBERS[t] ?? t} tenth${t === 1 ? '' : 's'}`;
  return `${(t / 10).toFixed(1)} seconds`;
};
/** Seconds read out: "40 seconds", "1 minute 36", "2 minutes" (rounded first: never "1 minute 60"). */
const secs = (v: number) => {
  const r = Math.max(0, Math.round(v));
  if (r < 60) return `${r} second${r === 1 ? '' : 's'}`;
  const m = Math.floor(r / 60);
  const rest = r % 60;
  return `${m} minute${m === 1 ? '' : 's'}${rest ? ` ${rest}` : ''}`;
};

/** Each engineer overlay's current build (it is built again when its settings change): an old
 *  build's background checks stop. */
const builds = new Map<string, number>();

export const engineer: OverlayDef = {
  kind: 'engineer',
  since: '2.3.0',
  cpu: 'low',
  name: 'Race engineer (voice)',
  description:
    'Your race engineer on the radio, telling you your incidents and who with, and you can ask it questions (a hotkey or wheel button for each, or push to talk and ask out loud: Settings → Hotkeys → Race engineer): traffic, where you would rejoin if you pitted now, drivers worth knowing about (they dived on you before, they go off a lot), the corner your last lap lost most in, fuel saving, tyre calls in the rain, stops, driver changes and undercuts, spoken in a natural voice (eight to choose from, offline) or Windows’ own. Names said the way you set. A subtitle shows while it speaks.',
  topics: ['engineer', 'traffic', 'goals', 'session', 'player', 'status', 'ask', 'stintplan'],
  rates: { player: 10 },
  size: [460, 70],
  commonDefaults: { hideWhenNotDriving: true },
  settings: [
    {
      key: 'engine',
      label: 'Voice engine',
      type: 'select',
      default: 'piper',
      options: [
        ['piper', 'Natural voices (Piper, offline)'],
        ['windows', 'Windows’ voices'],
      ],
      group: 'Voice',
      help: 'Natural voices run on your PC, no internet needed once downloaded: the first time a voice is used the app downloads it (about 60 MB, Cori 114 MB) and the voice engine (22 MB). Until then, and should it ever fail, Windows’ voice speaks',
    },
    {
      key: 'piperVoice',
      label: 'Voice',
      type: 'select',
      default: 'northern',
      options: [
        ['northern', 'Northern English (British, male)'],
        ['cori', 'Cori (British, female)'],
        ['jenny', 'Jenny (British and Irish, female)'],
        ['southern', 'Southern English (British, female)'],
        ['norman', 'Norman (American, male)'],
        ['bryce', 'Bryce (American, male)'],
        ['john', 'John (American, male)'],
        ['kristin', 'Kristin (American, female)'],
      ],
      group: 'Voice',
      when: (v) => v.engine !== 'windows',
      help: 'Voices: Northern and Southern English from OpenSLR 83 (Google, CC BY-SA 4.0); Jenny (Dioco); Cori, Kristin, Norman, Bryce and John by Bryce Beattie from LibriVox recordings (public domain). Voice engine: Piper by Michael Hansen (MIT), with eSpeak NG (GPL v3)',
    },
    {
      key: 'delivery',
      label: 'Delivery',
      type: 'select',
      default: 'natural',
      options: [
        ['calm', 'Calm (steady, even)'],
        ['natural', 'Natural'],
        ['lively', 'Lively (more up and down, brisker)'],
      ],
      group: 'Voice',
      when: (v) => v.engine !== 'windows',
      help: 'How much the natural voice varies its pitch and rhythm as it speaks',
    },
    {
      key: 'radioFx',
      label: 'Radio sound',
      type: 'select',
      default: 'radio',
      options: [
        ['radio', 'Team radio (voice band, a little grit, squelch)'],
        ['light', 'Light (a touch of radio, no squelch)'],
        ['off', 'Off (clean)'],
      ],
      group: 'Voice',
      when: (v) => v.engine !== 'windows',
      help: 'Sounds like a real engineer on the radio, and hides the synthetic edge of the voice. Natural voices only (Windows’ own cannot be sent through it)',
    },
    {
      key: 'voiceKind',
      label: 'Voice',
      type: 'select',
      default: 'default',
      options: [
        ['default', 'Windows’ default'],
        ['female', 'Female'],
        ['male', 'Male'],
      ],
      group: 'Voice',
      when: (v) => v.engine === 'windows',
      help: 'A female or male voice from those installed in Windows (Zira, Hazel, Sonia, Aria… or David, George, Ryan, Guy…). Windows Settings → Time & language → Speech adds more',
    },
    { key: 'voice', label: 'A particular voice (part of its name)', type: 'text', default: '', placeholder: 'e.g. Sonia, Hazel, Ryan', group: 'Voice', when: (v) => v.engine === 'windows', help: 'Picks that voice whatever is chosen above. Empty: by the choice above' },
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
    { key: 'sayBriefing', label: 'A briefing before the race (the session and the strategy)', type: 'bool', default: true, group: 'Callouts' },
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
    // Windows' voices by who they sound like (their names are all the browser says of them).
    const FEMALE = /zira|hazel|susan|catherine|linda|heera|aria|jenny|sonia|libby|maisie|natasha|clara|emma|ava|michelle|elizabeth|eva|helena|hedda|katja|julie|hortense|elsa|irina|paulina|haruka|huihui|yaoyao|heami|maria|sabina|female/i;
    const MALE = /david|mark|george|ryan|guy|james|richard|sean|thomas|william|christopher|eric|roger|steffan|brian|andrew|ravi|paul|stefan|pablo|raul|claude|daniel|male/i;
    const pickVoice = () => {
      const want = String(s.voice ?? '').trim().toLowerCase();
      const all = speechSynthesis.getVoices();
      // English first: an English voice reads English callouts best.
      const english = all.filter((v) => v.lang.toLowerCase().startsWith('en'));
      const pool = english.length ? english : all;
      const kind = String(s.voiceKind ?? 'default');
      const byKind = kind === 'female' ? pool.find((v) => FEMALE.test(v.name) && !/\bmale\b/i.test(v.name)) : kind === 'male' ? pool.find((v) => MALE.test(v.name) && !FEMALE.test(v.name)) : undefined;
      voice = (want && all.find((v) => v.name.toLowerCase().includes(want))) || byKind || all.find((v) => v.default) || all[0] || null;
      if (all.length && kind !== 'default' && !byKind && !want) ctx.log?.(`race engineer: no ${kind} voice installed in Windows; using ${voice?.name ?? 'the default'}`);
    };
    pickVoice();
    speechSynthesis.onvoiceschanged = pickVoice;
    const queue: { text: string; prio: number }[] = [];
    let speaking = false;
    let braking = false;
    let hideTimer = 0;
    const lastSaid = new Map<string, number>();
    let lastText = '';
    // Natural voice (Piper): ready once downloaded; until then (or should it fail) Windows'.
    const myGen = (builds.get(ctx.id) ?? 0) + 1;
    builds.set(ctx.id, myGen);
    const piperId = s.engine !== 'windows' ? String(s.piperVoice ?? 'northern') : '';
    let piperReady = false;
    if (piperId) {
      let said = -1;
      const check = async () => {
        if (myGen !== builds.get(ctx.id)) return;
        try {
          const st = (await (await fetch('/api/tts/voices')).json()) as { supported: boolean; engine: { state: string }; voices: { id: string; state: string; progress?: number; error?: string }[] };
          const v = st.voices.find((x) => x.id === piperId);
          if (!st.supported || !v) return ctx.log?.('race engineer: natural voices are not available here; using Windows’ voice');
          if (v.state === 'ready' && st.engine.state === 'ready') {
            piperReady = true;
            // Load the voice now, so the first callout is as quick as the rest.
            void fetch(`/api/tts/speak?voice=${piperId}&style=${delivery}&text=${encodeURIComponent('Ready.')}`).catch(() => undefined);
            return ctx.log?.(`race engineer: natural voice ${piperId} ready`);
          }
          if (v.state === 'failed') return ctx.log?.(`race engineer: could not download voice ${piperId} (${v.error ?? 'unknown'}); using Windows’ voice`);
          if (v.state === 'missing') await fetch(`/api/tts/download/${piperId}`, { method: 'POST' });
          const pct = Math.round((v.progress ?? 0) * 100);
          if (pct >= said + 25) {
            said = pct;
            ctx.log?.(`race engineer: downloading voice ${piperId}, ${pct}%`);
          }
        } catch {
          /* the app is starting or closing: try again */
        }
        window.setTimeout(check, 2000);
      };
      void check();
    }
    let audio: HTMLAudioElement | null = null;

    // The team radio sound: the natural voice through the voice band of a radio (high- and
    // low-passed), a presence lift, a touch of grit and compression, with a squelch (filtered
    // noise) as the key is pressed and released.
    const delivery = ['calm', 'natural', 'lively'].includes(String(s.delivery)) ? String(s.delivery) : 'natural';
    const fxMode = ['radio', 'light', 'off'].includes(String(s.radioFx)) ? String(s.radioFx) : 'radio';
    let actx: AudioContext | null = null;
    let noise: AudioBuffer | null = null;
    const graph = () => {
      if (fxMode === 'off') return null;
      try {
        actx ??= new AudioContext();
        if (actx.state === 'suspended') void actx.resume();
        return actx.state === 'running' ? actx : null;
      } catch {
        return null;
      }
    };
    /** `a` sent through the radio; null to play it as it is (effect off, or no audio graph). */
    const radioChain = (a: HTMLAudioElement, volume: number): { squelch: ((secs: number) => Promise<void>) | null } | null => {
      const c = graph();
      if (!c) return null;
      const heavy = fxMode === 'radio';
      const src = c.createMediaElementSource(a);
      const hp = c.createBiquadFilter();
      hp.type = 'highpass';
      hp.frequency.value = heavy ? 320 : 180;
      const lp = c.createBiquadFilter();
      lp.type = 'lowpass';
      lp.frequency.value = heavy ? 3300 : 5500;
      const presence = c.createBiquadFilter();
      presence.type = 'peaking';
      presence.frequency.value = 1900;
      presence.Q.value = 0.9;
      presence.gain.value = heavy ? 5 : 2;
      const grit = c.createWaveShaper();
      const k = heavy ? 6 : 1.5;
      const curve = new Float32Array(1024);
      for (let i = 0; i < curve.length; i++) {
        const x = (i / (curve.length - 1)) * 2 - 1;
        curve[i] = ((1 + k) * x) / (1 + k * Math.abs(x));
      }
      grit.curve = curve;
      const comp = c.createDynamicsCompressor();
      comp.threshold.value = heavy ? -26 : -18;
      comp.ratio.value = heavy ? 5 : 2.5;
      comp.attack.value = 0.003;
      comp.release.value = 0.2;
      const out = c.createGain();
      // Compression makes it louder: brought back to the clean voice's level (the same Volume).
      out.gain.value = volume * (heavy ? 0.5 : 0.6);
      src.connect(hp).connect(lp).connect(presence).connect(grit).connect(comp).connect(out).connect(c.destination);
      if (!heavy) return { squelch: null };
      const squelch = (secs: number) =>
        new Promise<void>((res) => {
          if (!noise) {
            noise = c.createBuffer(1, Math.round(c.sampleRate * 0.25), c.sampleRate);
            const d = noise.getChannelData(0);
            for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
          }
          const n = c.createBufferSource();
          n.buffer = noise;
          const bp = c.createBiquadFilter();
          bp.type = 'bandpass';
          bp.frequency.value = 2200;
          bp.Q.value = 0.8;
          const g = c.createGain();
          const t = c.currentTime;
          g.gain.setValueAtTime(0, t);
          g.gain.linearRampToValueAtTime(volume * 0.18, t + 0.008);
          g.gain.setValueAtTime(volume * 0.18, t + secs * 0.6);
          g.gain.linearRampToValueAtTime(0, t + secs);
          n.connect(bp).connect(g).connect(c.destination);
          n.onended = () => res();
          n.start(t);
          n.stop(t + secs + 0.01);
          // Never wait on it longer than it lasts (a graph that stops reporting).
          window.setTimeout(res, secs * 1000 + 80);
        });
      return { squelch };
    };
    // Started now, so the first message already has its radio (it may take a moment to run).
    if (piperId) graph();

    const next = () => {
      if (speaking || braking || !queue.length) return;
      queue.sort((a, b) => b.prio - a.prio);
      const m = queue.shift()!;
      if (m.prio < 5) lastText = m.text;
      const rate = Number(s.rate) || 1.1;
      const volume = (Number(s.volume) || 90) / 100;
      speaking = true;
      if (s.subtitle !== false) {
        text(line, m.text);
        toggle(root, 'auto-hidden', false);
      }
      let finished = false;
      let guard = 0;
      const done = () => {
        if (finished) return;
        finished = true;
        clearTimeout(guard);
        speaking = false;
        clearTimeout(hideTimer);
        hideTimer = window.setTimeout(() => toggle(root, 'auto-hidden', true), 2500);
        next();
      };
      // Should the end never be reported (no audio device, the voice going away), the radio is
      // not left silent: done after about as long as the message takes to say.
      const arm = () => {
        clearTimeout(guard);
        guard = window.setTimeout(done, 3000 + (m.text.length * 90) / rate);
      };
      // Windows' voice, once: should the natural voice come late, it is not played as well.
      let fellBack = false;
      const windows = () => {
        if (finished || fellBack) return;
        fellBack = true;
        const u = new SpeechSynthesisUtterance(m.text);
        if (voice) u.voice = voice;
        u.rate = rate;
        u.volume = volume;
        u.onend = done;
        u.onerror = done;
        arm();
        speechSynthesis.speak(u);
      };
      if (!piperId || !piperReady) return windows();
      // The natural voice: the app makes the audio; speed by playing it faster (same pitch).
      guard = window.setTimeout(windows, 4000);
      fetch(`/api/tts/speak?voice=${piperId}&style=${delivery}&text=${encodeURIComponent(m.text)}`)
        .then((r) => (r.ok ? r.blob() : Promise.reject(new Error(`voice ${r.status}`))))
        .then((b) => {
          if (finished || fellBack) return;
          clearTimeout(guard);
          const url = URL.createObjectURL(b);
          const a = new Audio(url);
          audio = a;
          a.preservesPitch = true;
          a.playbackRate = rate;
          // Through the radio (or straight out when it is off or the audio graph is not running).
          const fx = radioChain(a, volume);
          if (!fx) a.volume = volume;
          const end = () => {
            URL.revokeObjectURL(url);
            if (audio === a) audio = null;
            // The squelch as the key is released, then the next message.
            if (fx?.squelch) fx.squelch(0.11).then(done);
            else done();
          };
          a.onended = end;
          a.onerror = end;
          arm();
          const start = () =>
            a.play().catch(() => {
              URL.revokeObjectURL(url);
              clearTimeout(guard);
              windows();
            });
          // The key pressed: a short squelch, then the voice.
          if (fx?.squelch) void fx.squelch(0.07).then(start);
          else void start();
        })
        .catch((e: unknown) => {
          ctx.log?.(`race engineer: natural voice failed (${String(e)}); this one in Windows’ voice`);
          clearTimeout(guard);
          windows();
        });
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
    const toldAbout = new Set<string>();
    let goalsMet: { lap: boolean; consistency: boolean; clean: boolean } | null = null;

    /** One of a few ways to say the same thing (as a person would not say it the same way each
     *  time), never the same one twice in a row. */
    const lastPick = new Map<string, number>();
    const pick = (key: string, ...options: string[]) => {
      let i = Math.floor(Math.random() * options.length);
      if (options.length > 1 && i === lastPick.get(key)) i = (i + 1) % options.length;
      lastPick.set(key, i);
      return options[i];
    };

    const onEngineer = (d: Engineer) => {
      if (!d.connected) return;
      latest = d;
      // A new lap; a lap count going back is a new session (no lesson from the last one).
      const first = lap < 0 || d.lap < lap;
      const newLap = d.lap !== lap;
      lap = d.lap;
      // Before the start of a race (gridding, warm-up, parade laps): the briefing, once.
      const pre = !!session && session.isRace && ['Get in car', 'Warmup', 'Parade laps'].includes(session.sessionState);
      const raceKey = session ? `${session.trackId}|${session.timeTotal}|${session.lapsTotal}` : '';
      if (s.sayBriefing !== false && pre && briefed !== raceKey) {
        briefed = raceKey;
        riskSaid = true;
        radio('briefing', briefing(), 3, 60);
      }
      // At the start of a race: where it goes wrong here.
      if (s.sayRisk !== false && !riskSaid && d.race && d.risk.length) {
        riskSaid = true;
        const where = d.risk.slice(0, 2).map((r) => corner(r[0])).join(' and ');
        radio('risk', pick('risk', `Heads up for lap one. ${cap(where)}, that's where it tends to go wrong here. Keep it clean.`, `Watch ${where} early on, that's where the trouble usually is at this place.`), 1, 600);
      }
      // Your incidents: how many points, what it was and who with.
      if (d.incident && d.incident.n !== incidentSeen) {
        const i = d.incident;
        if (incidentSeen >= 0 && s.sayIncidents !== false) {
          const where = i.corner ? ` at ${corner(i.corner)}` : '';
          const who = i.with ? say(i.with) : '';
          const what =
            i.kind === 'contact'
              ? `${salt('contact')}That's a ${i.points}x, contact with ${who}${where}.`
              : i.kind === 'controlNear'
                ? `${salt('incident')}${i.points}x there, loss of control${where}, with ${who} close by.`
                : i.kind === 'control'
                  ? `${salt('incident')}${i.points}x there, loss of control${where}.`
                  : i.kind === 'offTrack'
                    ? pick('off', `${i.points}x, off track${where}.`, `Off track${where}, that's a ${i.points}x.`)
                    : `${salt('incident')}${i.points}x${where}.`;
          const limit = d.facts.incidentLimit;
          const total = ` You're on ${i.total}${limit ? ` of ${limit}` : ''}.${limit && limit - i.total <= 4 ? " Careful now, we're close to the limit." : ''}`;
          radio(`inc${i.n}`, what + total, 4, 0);
        }
        incidentSeen = i.n;
      }
      // Drivers worth knowing about, once each per session, as they come close.
      if (s.sayOpponents !== false) {
        for (const o of d.opponents) {
          const who = `${o.idx}|${o.name}`;
          if (Math.abs(o.gap) > 1.5 || toldAbout.has(who)) continue;
          toldAbout.add(who);
          radio(`opp${o.idx}`, `Heads up, ${say(o)}'s ${o.gap < 0 ? 'right behind you' : 'just ahead'}. ${o.notes[0][0].toUpperCase()}${o.notes[0].slice(1)}.${o.notes[0].includes('dived') ? ` ${salt('dive')}` : ''}`, 2, 5);
        }
      }
      if (newLap && !first) {
        // The corner the lap lost most in.
        if (s.sayCoach !== false && d.coach.corner && d.coach.loss >= 0.15) radio('coach', `${d.coach.loss >= 0.5 ? salt('loss') : ''}${pick('coach', `You lost ${tenths(d.coach.loss)} at ${corner(d.coach.corner)} that lap.`, `${cap(corner(d.coach.corner))} cost you ${tenths(d.coach.loss)} there.`, `Bit of time at ${corner(d.coach.corner)}, about ${tenths(d.coach.loss)}.`)}`, 1, 60);
        // Fuel saving, every few laps while it can save a stop (what the saving is for).
        if (s.sayFuel !== false && d.race && d.fuelSave && d.fuelSave.liftPerLap >= 0.1) {
          const where = d.fuelSave.corners.slice(0, 2).map(corner).join(' and ');
          const aim = (d.stint.stops ?? 0) <= 1 ? 'to go to the end without stopping' : 'to save a stop';
          radio('fuel', `${pick('fuel', 'Fuel saving now.', 'Okay, we need to save some fuel.')} About ${fuelSaid(d.fuelSave.savePerLap, 2)} a lap ${aim}. Lift and coast ${d.fuelSave.liftPerLap.toFixed(1)} seconds a lap${where ? `, into ${where}` : ''}.`, 2, 180);
        }
        // The lap before a stop (races only): box next lap (with the plan's driver, fuel and
        // tyres when racing to one), and where you would come out.
        const lp = planNow?.active && planNow.live ? planNow.plan : null;
        const toStop = lp ? lp.boxIn : d.stint.nextStopLap != null ? d.stint.nextStopLap - d.lap : null;
        if (d.race && toStop === 1) {
          const boxCall = pick('box', 'Box next lap, box next lap.', 'Okay, box at the end of the next lap.', 'Pit next time round.');
          if (s.sayStint !== false) radio('box', lp ? `${boxCall}${planStopSaid(lp)}` : boxCall, 3, 120);
          if (s.sayRejoin !== false) rejoin(d, 'If you box now');
        }
        // The plan no longer fits (the fuel will not reach the stop, a stop more): said once
        // each time it changes.
        const warning = lp?.built.warnings[0] ?? '';
        if (s.sayStint !== false && warning && warning !== planWarned) radio('planWarn', `Change of plan. ${warning}`, 3, 60);
        planWarned = warning;
        // Undercuts.
        if (s.sayUndercut !== false) {
          const u = d.undercut.find((x) => x.kind === 'undercut' && x.car && x.margin > 0);
          if (u?.car) radio('undercut', `The undercut on ${say(u.car)} is on. Box now and you should come out about ${tenths(u.margin)} ahead.`, 2, 300);
          const c = d.undercut.find((x) => x.kind === 'cover' && x.car && x.margin < 0);
          if (c?.car) radio('cover', `Keep an eye on ${say(c.car)}, they could try the undercut on you.`, 1, 300);
        }
      }
      // Driver changes.
      if (s.sayStint !== false && d.stint.changeDue && !changeDue) radio('swap', `Driver change at the next stop${d.stint.nextDriver ? `, ${d.stint.nextDriver} is in next` : ''}.`, 3, 300);
      changeDue = d.stint.changeDue;
      // Tyre calls.
      if (s.sayWeather !== false && d.weather.call && d.weather.call !== weatherCall) {
        const msg = {
          wets: pick('wets', "Track's gone wet. Box for wets, box for wets.", "It's too wet for slicks now. Box for wets."),
          slicks: pick('slicks', "It's dry enough now. Box for slicks.", 'Track has dried out. Box for slicks.'),
          wetsSoon: pick('wetsSoon', "Rain's on the way. We'll want wets soon.", 'Rain is coming in. Wets soon.'),
          slicksSoon: pick('slicksSoon', "Track's drying. Slicks soon.", "It's drying out. We'll go back to slicks soon."),
        }[d.weather.call];
        radio('weather', `${d.weather.call.startsWith('wets') ? salt('rain') : ''}${msg}`, 3, 90);
      }
      weatherCall = d.weather.call;
    };
    let latest: Engineer | null = null;
    let session: Session | null = null;
    let traffic: Traffic | null = null;
    let goalsNow: GoalsLive | null = null;
    let planNow: StintPlanLive | null = null;
    let planWarned = '';
    /** The plan's next stop said: " Hartmann's in next. We'll put in 84 litres and four new tyres." */
    const planStopSaid = (lp: StintPlanLive['plan']) => {
      const parts: string[] = [];
      const stint = lp.built.stints.find((x) => !x.current);
      if (stint?.driverChange && lp.nextDriver) parts.push(`${say({ name: lp.nextDriver, number: '' })}'s in next.`);
      if (lp.boxFuel != null) parts.push(`We'll put in ${fuelSaid(lp.boxFuel, 0)}${lp.boxTyres ? ' and four new tyres' : ', no tyres'}.`);
      return parts.length ? ` ${parts.join(' ')}` : '';
    };

    const rejoin = (d: Engineer, lead: string, prio = 2) => {
      const r = d.rejoin;
      if (r.at == null) return;
      const near = r.around[0];
      let msg = `${lead}, you'd come out ${near ? `just ${near.gap > 0 ? 'behind' : 'ahead of'} ${say(near)}${near.className ? ` in the ${near.className}` : ''}` : 'in clear air'}${r.corner ? `, around ${corner(r.corner)}` : ''}.`;
      if (r.faster) msg += ` Watch for ${r.faster[0].className} ${say(r.faster[0])}, they'll be on you ${secs(r.faster[1])} later.`;
      radio('rejoin', msg, prio, 45);
    };

    /** Answers a question (a button, or a phrase heard by push to talk). */
    const answer = (q: string) => {
      const d = latest;
      const f = d?.facts;
      const reply = (msg: string) => radio(`ask${performance.now()}`, msg, 4, 0);
      if (q === 'listening') {
        if (s.subtitle !== false && !speaking) {
          text(line, 'Listening…');
          toggle(root, 'auto-hidden', false);
          // No answer coming (no desktop app to listen): not left on screen.
          clearTimeout(hideTimer);
          hideTimer = window.setTimeout(() => !speaking && toggle(root, 'auto-hidden', true), 8000);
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
          if (f.classPosition <= 0) return reply("We don't have a position yet.");
          return reply(`You're P${f.classPosition}${f.classCars > 1 ? ` in class, out of ${f.classCars}` : ''}${f.position && f.position !== f.classPosition ? `, and P${f.position} overall` : ''}.`);
        case 'gaps':
          return reply([f.ahead ? `${say(f.ahead)}'s ahead by ${gapSaid(f.ahead.gap)}${trendSaid(f.aheadTrend, true)}.` : "You're leading the class.", f.behind ? `${say(f.behind)}'s ${gapSaid(f.behind.gap)} behind${trendSaid(f.behindTrend, false)}.` : 'Nobody behind in class.'].join(' '));
        case 'ahead':
        case 'behind': {
          const c = q === 'ahead' ? f.ahead : f.behind;
          if (!c) return reply(q === 'ahead' ? "Nobody ahead, you're leading the class." : 'Nobody behind you in class.');
          return reply(`${q === 'ahead' ? `${say(c)}'s ahead by ${gapSaid(c.gap)}` : `${say(c)}'s ${gapSaid(c.gap)} behind`}.${c.notes.length ? ` ${c.notes[0][0].toUpperCase()}${c.notes[0].slice(1)}.` : ''}`);
        }
        case 'fuel': {
          if (f.fuelLaps == null) return reply("Give me a lap or two for the fuel figures.");
          let m = `You've got ${f.fuelLaps.toFixed(1)} laps of fuel.`;
          if (f.fuelAtFinish != null) m += f.fuelAtFinish >= 0 ? ` That gets you to the finish with ${fuelSaid(f.fuelAtFinish)} spare.` : ` You're ${fuelSaid(-f.fuelAtFinish)} short of the finish.`;
          const add = addAtStop(f);
          if (add != null) m += (d.stint.stops ?? 1) <= 1 ? ` Add about ${fuelSaid(add, 0)} at your stop.` : ` ${d.stint.stops} stops: fill up at each.`;
          if (d.fuelSave) m += ` Or save ${fuelSaid(d.fuelSave.savePerLap, 2)} a lap ${(d.stint.stops ?? 0) <= 1 ? 'and go to the end without stopping' : 'and save a stop'}.`;
          return reply(m);
        }
        case 'laps': {
          const parts = [] as string[];
          if (f.timeLeft != null) parts.push(`${Math.floor(f.timeLeft / 60)} minutes left`);
          if (f.lapsLeft != null) parts.push(`about ${Math.ceil(f.lapsLeft)} laps`);
          return reply(parts.length ? `${parts.join(', ')}.` : "I can't tell how long is left yet.");
        }
        case 'lastLap':
          return reply(f.lastLap ? `Last lap was a ${lapSaid(f.lastLap)}${f.bestLap && f.lastLap > f.bestLap ? `, ${tenths(f.lastLap - f.bestLap)} off your best` : f.bestLap && f.lastLap <= f.bestLap ? ', your best so far. Nice' : ''}.` : 'No lap time yet.');
        case 'best':
          return reply(f.bestLap ? `Your best is a ${lapSaid(f.bestLap)}.` : 'No lap time yet.');
        case 'pit': {
          // Racing to a plan: its next stop as the race now stands.
          const lp = planNow?.active && planNow.live ? planNow.plan : null;
          if (lp) {
            if (lp.boxLap == null) return reply("No more stops, this tank gets you to the flag.");
            if (lp.stopping) return reply(`This is the stop.${planStopSaid(lp)}`);
            const when = lp.boxIn === 0 ? 'Box this lap.' : `Box on lap ${lp.boxLap}, in ${lp.boxIn} lap${lp.boxIn === 1 ? '' : 's'}.`;
            const vsPlan = lp.plannedBoxLap != null && lp.plannedBoxLap !== lp.boxLap ? ` The plan had lap ${lp.plannedBoxLap}.` : '';
            const left = lp.stintsTotal - lp.stint - 1;
            return reply(`${when}${planStopSaid(lp)}${vsPlan} ${left === 1 ? "That's the last stop." : `${left} stops to go.`}`);
          }
          if (!d.stint.available) return reply('Pit figures need a lap or two of fuel use first.');
          if (!d.stint.stops) return reply('No more stops needed. Fuel to the end.');
          return reply(`${d.stint.stops === 1 ? 'One stop' : `${d.stint.stops} stops`} to go.${d.stint.nextStopLap != null ? `${d.stint.nextStopLap - d.lap <= 0 ? ' Box this lap.' : ` Box on lap ${d.stint.nextStopLap}, in ${d.stint.nextStopLap - d.lap} lap${d.stint.nextStopLap - d.lap === 1 ? '' : 's'}.`}` : ''}${d.stint.nextDriver ? ` ${d.stint.nextDriver} is next in the car.` : ''}`);
        }
        case 'rejoin':
          lastSaid.delete('rejoin');
          return d.rejoin.at == null ? reply("I can't work out the rejoin yet.") : rejoin(d, 'If you box now', 4);
        case 'weather': {
          const w = session;
          const call = { wets: ' Box for wets.', slicks: ' Box for slicks.', wetsSoon: ' Wets soon.', slicksSoon: ' Slicks soon.', '': '' }[d.weather.call];
          return reply(w ? `Track ${w.wetnessLabel.toLowerCase()}, ${w.weatherTrend}. ${w.precipitation > 0 ? `Rain ${Math.round(w.precipitation * 100)} percent.` : 'No rain.'} Track ${tempSaid(w.trackTemp)}.${call}` : `Track ${d.weather.trend}.${call}`);
        }
        case 'incidents':
          return reply(`You're on ${f.incidents} incident${f.incidents === 1 ? '' : 's'}${f.incidentLimit ? `, the limit's ${f.incidentLimit}` : ''}.`);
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
        case 'briefing':
          return reply(briefing());
        case 'goals': {
          const g = goalsNow;
          if (!g?.set) return reply('No goals set for this car and track.');
          const parts = [] as string[];
          if (g.lap != null) parts.push(g.lapMet ? 'lap time goal done' : g.best != null ? `${tenths(g.best - g.lap)} off your lap time goal` : 'no clean lap yet');
          if (g.consistency != null) parts.push(g.consistencyMet ? 'consistency done' : g.spread != null ? `spread ${g.spread.toFixed(2)}, target ${g.consistency.toFixed(2)}` : 'consistency needs three clean laps');
          if (g.cleanLaps != null) parts.push(g.cleanMet ? 'clean laps done' : `${g.streak} of ${g.cleanLaps} clean laps`);
          return reply(`${parts.join('. ')}.`);
        }
      }
    };
    let askSeen = -1;

    /** Fuel to add at your next stop (the tank nearly empty by then): what the finish needs,
     *  with a lap to spare, at most a full tank. Not "fuel to add" from the calculator: that is
     *  what fits if you stopped this lap. */
    const addAtStop = (f: Engineer['facts']) => {
      if (f.fuelAtFinish == null || f.fuelAtFinish >= 0 || !f.fuelPerLap) return null;
      const need = -f.fuelAtFinish + f.fuelPerLap;
      return f.tank > 0 ? Math.min(need, f.tank) : need;
    };

    /** Before the race: the session and the plan. */
    const briefing = () => {
      const d = latest;
      const w = session;
      if (!d || !w) return 'No session yet.';
      const f = d.facts;
      const parts: string[] = [];
      const track = `${w.trackName}${w.trackConfig ? `, ${w.trackConfig}` : ''}`;
      const length = w.timeTotal ? `${Math.round(w.timeTotal / 60)} minutes` : w.lapsTotal ? `${w.lapsTotal} laps` : '';
      parts.push(`Race briefing. ${track}${length ? `, ${length}` : ''}${w.estLapsTotal && w.timeTotal ? `, about ${w.estLapsTotal} laps` : ''}.`);
      // The grid position, once the game gives one (before that it reads 0).
      const field = `${f.classCars > 1 ? `${f.classCars} cars in your class` : ''}${w.sof ? `${f.classCars > 1 ? ', ' : ''}strength of field ${Math.round(w.sof / 100) / 10} K` : ''}`;
      if (f.classPosition > 0) parts.push(`You start P${f.classPosition}${f.classCars > 1 ? ` of ${f.classCars} in class` : ''}${w.sof ? `, strength of field ${Math.round(w.sof / 100) / 10} K` : ''}.`);
      else if (field) parts.push(`${field[0].toUpperCase()}${field.slice(1)}.`);
      parts.push(`Air ${tempSaid(w.airTemp, false)}, track ${tempSaid(w.trackTemp)}, ${w.wetnessLabel.toLowerCase()}${w.precipitation > 0 ? `, rain ${Math.round(w.precipitation * 100)} percent` : ''}${w.weatherTrend !== 'stable' ? `, ${w.weatherTrend}` : ''}.`);
      // The plan: the race plan made for it (Stint planner), else fuel a lap, stops and when.
      // (Before the race: the plan as made; once racing the live plan is the pit question's.)
      const made = planNow?.active && !planNow.live ? planNow.plan.built : null;
      if (made?.ok && made.stints.length) {
        const st = made.stints;
        let plan = `Strategy, from the plan ${planNow?.name ? `"${planNow.name}"` : ''}. ${st.length === 1 ? 'One stint, no stops.' : `${st.length} stints, ${st.length - 1} stop${st.length === 2 ? '' : 's'}.`} ${st[0].driverName} starts on ${fuelSaid(st[0].fuel, 0)}.`;
        if (st[1]) plan += ` First stop at the end of lap ${st[1].startLap}${st[1].driverChange ? `, ${st[1].driverName} takes over` : ''}.`;
        if (made.warnings.length) plan += ` Note: ${made.warnings[0]}`;
        if (d.weather.call) plan += { wets: ' And it is wet: start on wets.', slicks: ' Slicks will do.', wetsSoon: ' Rain is coming: be ready to box for wets.', slicksSoon: ' The track is drying: slicks soon.', '': '' }[d.weather.call];
        parts.push(plan);
      } else if (f.fuelPerLap && d.stint.lapsPerStint) {
        const stops = d.stint.stops ?? 0;
        let plan = `Strategy. You use ${fuelSaid(f.fuelPerLap, 2)} a lap, ${Math.floor(d.stint.lapsPerStint)} laps a tank.`;
        if (!stops) plan += ' No stop needed: fuel to the end.';
        else {
          const first = d.stint.nextStopLap;
          const laps: number[] = [];
          if (first != null) for (let k = 0; k < Math.min(stops, 3); k++) laps.push(Math.round(first + k * d.stint.lapsPerStint));
          plan += ` ${stops === 1 ? 'One stop' : `${stops} stops`}${laps.length ? `, around lap ${laps.join(', then lap ')}` : ''}.`;
          const add = addAtStop(f);
          if (add != null) plan += stops === 1 ? ` Add about ${fuelSaid(add, 0)} at the stop.` : ' Fill up at each stop.';
        }
        if (d.weather.call) plan += { wets: ' And it is wet: start on wets.', slicks: ' Slicks will do.', wetsSoon: ' Rain is coming: be ready to box for wets.', slicksSoon: ' The track is drying: slicks soon.', '': '' }[d.weather.call];
        parts.push(plan);
      } else parts.push('Strategy once I have your fuel use: a lap or two will do it.');
      if (d.risk.length) parts.push(`Lap one: careful at ${d.risk.slice(0, 2).map((r) => corner(r[0])).join(' and ')}.`);
      if (w.incidentLimit) parts.push(`Incident limit ${w.incidentLimit}.`);
      parts.push('Good luck.');
      return parts.join(' ');
    };
    let briefed = '';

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
          type Q = { q: string; at: number; n: number };
          const a = data as Q & { recent?: Q[] };
          // The app started again (its count went back): everything from now on is new.
          if (a.n < askSeen) askSeen = -1;
          // Each question not yet answered, in order (several can come in one message).
          for (const x of (a.recent ?? [a]).slice().sort((p, q) => p.n - q.n)) {
            if (x.n > askSeen && Date.now() - x.at < 10000) answer(x.q);
            askSeen = Math.max(askSeen, x.n);
          }
          return;
        }
        if (topic === 'session') {
          session = data as Session;
          imperial = ctx.units === 'imperial';
          if (!(data as Session).connected) {
            briefed = '';
            lap = -1;
            riskSaid = false;
            toldAbout.clear();
          }
          return;
        }
        if (topic === 'traffic') traffic = data as Traffic;
        if (topic === 'traffic' && s.sayTraffic !== false) {
          const c = (data as Traffic).cars.find((x) => x.behind && x.meetIn <= 12);
          if (c) radio(`traffic${c.idx}`, pick('traffic', `${c.className} ${say(c)} coming up behind, they'll be with you in ${secs(c.meetIn)}${c.corner ? `, around ${corner(c.corner)}` : ''}.`, `Faster car coming, ${c.className} ${say(c)}. With you in ${secs(c.meetIn)}${c.corner ? `, around ${corner(c.corner)}` : ''}.`), 2, 40);
          return;
        }
        if (topic === 'stintplan') {
          planNow = data as StintPlanLive;
          return;
        }
        if (topic === 'goals') goalsNow = data as GoalsLive;
        if (topic === 'goals' && s.sayGoals !== false) {
          const g = data as GoalsLive;
          // Met before this window opened: not news.
          if (g.set && goalsMet) {
            if (g.lapMet && !goalsMet.lap) radio('goalLap', `${salt('good')}That's your target lap time. Good job.`, 2, 5);
            if (g.consistencyMet && !goalsMet.consistency) radio('goalCons', "That's the consistency target done. Nice and steady.", 2, 5);
            if (g.cleanMet && !goalsMet.clean) radio('goalClean', `${g.cleanLaps} clean laps in a row. That's the goal.`, 2, 5);
          }
          goalsMet = g.set ? { lap: g.lapMet, consistency: g.consistencyMet, clean: g.cleanMet } : null;
          return;
        }
        if (topic === 'engineer' && !editing) onEngineer(data as Engineer);
      },
    };
  },
};
