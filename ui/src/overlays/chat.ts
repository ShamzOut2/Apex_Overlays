// Stream chat: your chat on screen while you drive. From Twitch directly: read-only and
// anonymous (Twitch's chat lets anyone read a channel without logging in), so no account or
// token is needed, just the channel name; messages fade after a while and the overlay hides
// when there is nothing to show; deleted messages and timed-out users vanish as on Twitch. Or
// your Streamlabs chat box (YouTube, Twitch and more, as styled in Streamlabs): its widget page
// shown in the overlay, as OBS shows it. Or a Kick channel: Kick's own pop-out chat, shown in
// the overlay as an OBS browser source shows it (Kick's chat is only for Kick's own pages, so
// its own chat page is the way), its header and message box trimmed off.

import { h, text, toggle } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { Status } from '../lib/types';

/** One line in the chat. */
interface Line {
  id: string;
  user: string;
  name: string;
  color: string;
  badges: string[];
  /** Text and emotes (an emote by its Twitch id). */
  parts: (string | { emote: string; alt: string })[];
  action: boolean;
  /** A sub, raid or cheer; a first message; a highlighted one; one naming a highlight word. */
  kind: 'msg' | 'event' | 'first' | 'highlight' | 'mention';
  event?: string;
}

const BOTS = ['nightbot', 'streamelements', 'streamlabs', 'moobot', 'fossabot', 'wizebot', 'botrixoficial', 'sery_bot', 'soundalerts', 'kofistreambot'];

/** Badges worth showing, as short coloured chips (Twitch's badge pictures need a login). */
const BADGES: Record<string, [string, string]> = {
  broadcaster: ['●', '#e91916'],
  moderator: ['MOD', '#00ad03'],
  vip: ['VIP', '#e005b9'],
  subscriber: ['SUB', '#8205b4'],
  founder: ['SUB', '#8205b4'],
  partner: ['✓', '#9146ff'],
  staff: ['STAFF', '#9146ff'],
};

/** Twitch's escapes in tag values. */
const unescapeTag = (v: string) => v.replace(/\\(.)/g, (_, c: string) => ({ s: ' ', ':': ';', '\\': '\\', r: '\r', n: '\n' })[c] ?? c);

/** One line of Twitch chat (IRC with tags): its tags, who sent it, the command, channel and text. */
export function parseIrc(raw: string) {
  let rest = raw;
  const tags: Record<string, string> = {};
  if (rest.startsWith('@')) {
    const sp = rest.indexOf(' ');
    for (const kv of rest.slice(1, sp).split(';')) {
      const eq = kv.indexOf('=');
      if (eq > 0) tags[kv.slice(0, eq)] = unescapeTag(kv.slice(eq + 1));
      else tags[kv] = '';
    }
    rest = rest.slice(sp + 1);
  }
  let prefix = '';
  if (rest.startsWith(':')) {
    const sp = rest.indexOf(' ');
    prefix = rest.slice(1, sp);
    rest = rest.slice(sp + 1);
  }
  const ti = rest.indexOf(' :');
  const trailing = ti >= 0 ? rest.slice(ti + 2) : '';
  const params = (ti >= 0 ? rest.slice(0, ti) : rest).split(' ').filter(Boolean);
  return { tags, prefix, command: params[0] ?? '', params: params.slice(1), trailing, user: prefix.split('!')[0] };
}

/** The message split into text and emotes, from the "emotes" tag ("25:0-4,12-16/1902:6-10",
 *  positions counted in characters as people see them, not UTF-16 units). */
export function splitEmotes(msg: string, tag: string): Line['parts'] {
  const chars = Array.from(msg);
  const at: { from: number; to: number; id: string }[] = [];
  for (const e of tag ? tag.split('/') : []) {
    const [id, spans] = e.split(':');
    for (const sp of (spans ?? '').split(',')) {
      const [a, b] = sp.split('-').map(Number);
      if (id && Number.isInteger(a) && Number.isInteger(b) && a <= b && b < chars.length) at.push({ from: a, to: b, id });
    }
  }
  at.sort((x, y) => x.from - y.from);
  const out: Line['parts'] = [];
  let i = 0;
  for (const e of at) {
    if (e.from < i) continue;
    if (e.from > i) out.push(chars.slice(i, e.from).join(''));
    out.push({ emote: e.id, alt: chars.slice(e.from, e.to + 1).join('') });
    i = e.to + 1;
  }
  if (i < chars.length) out.push(chars.slice(i).join(''));
  return out;
}

/** A name's colour that reads on a dark overlay: Twitch's own (dark ones lightened), else one
 *  picked from the name so it stays the same. */
function nameColor(color: string, login: string): string {
  const PALETTE = ['#ff6b6b', '#4da3ff', '#3ddc84', '#ffb020', '#c58bff', '#ff7ac6', '#3fd0d4', '#ffd166', '#a0e46b', '#ff9e5e'];
  const m = /^#([0-9a-f]{6})$/i.exec(color);
  if (!m) {
    let hsh = 0;
    for (const c of login) hsh = (hsh * 31 + c.charCodeAt(0)) >>> 0;
    return PALETTE[hsh % PALETTE.length];
  }
  const n = parseInt(m[1], 16);
  const lum = (0.2126 * ((n >> 16) & 255) + 0.7152 * ((n >> 8) & 255) + 0.0722 * (n & 255)) / 255;
  return lum < 0.45 ? `color-mix(in srgb, ${color} ${Math.round(40 + lum * 80)}%, white)` : color;
}

const SAMPLE: Line[] = [
  { id: 's1', user: 'apexfan', name: 'ApexFan', color: '#4da3ff', badges: ['subscriber'], parts: ['That pass into turn 1 was clean'], action: false, kind: 'msg' },
  { id: 's2', user: 'pitwall_pete', name: 'PitWall_Pete', color: '#3ddc84', badges: ['moderator'], parts: ['Box this lap, rain is coming'], action: false, kind: 'msg' },
  { id: 's3', user: 'newviewer', name: 'NewViewer', color: '#ffb020', badges: [], parts: ['First time here, love the overlays'], action: false, kind: 'first' },
  { id: 's4', user: 'racefan', name: 'RaceFan', color: '#c58bff', badges: [], parts: [], action: false, kind: 'event', event: 'RaceFan subscribed for 6 months!' },
];

/** The current build of each chat overlay (it is built again when its settings change), and
 *  its Twitch connection: a new build (another channel, or another source) closes the old one
 *  at once. */
const builds = new Map<string, number>();
const sockets = new Map<string, WebSocket>();

/** A highlight word found in a message as a whole word ("ash" not in "crash"). */
export function hasWord(text: string, word: string): boolean {
  const w = word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return new RegExp(`(?:^|[^\\p{L}\\p{N}_])${w}(?:$|[^\\p{L}\\p{N}_])`, 'iu').test(text);
}

export const chat: OverlayDef = {
  kind: 'chat',
  since: '2.3.1',
  cpu: 'low',
  name: 'Stream chat',
  description: 'Your chat on screen while you drive. Twitch: just your channel name, no login; messages fade after a while and the overlay hides when chat is quiet; deleted messages and timed-out users vanish as on Twitch; subs, raids and cheers, first-time chatters and your highlight words stand out. Or your Streamlabs chat box URL, for YouTube chat (and Twitch and more), looking as you set it up in Streamlabs. Or a Kick channel, in Kick’s own chat.',
  topics: ['status'],
  size: [380, 260],
  fill: true,
  settings: [
    {
      key: 'source',
      label: 'Chat from',
      type: 'select',
      default: 'twitch',
      options: [
        ['twitch', 'Twitch channel'],
        ['streamlabs', 'Streamlabs chat box (YouTube, Twitch and more)'],
        ['kick', 'Kick channel'],
      ],
      group: 'Chat',
      help: 'Streamlabs: the chat box widget you use in OBS, its look, fading and filters as set in Streamlabs. Kick: Kick’s own chat, as in an OBS browser source. The options below (fading, badges, hiding bots…) are for Twitch',
    },
    {
      key: 'streamlabsUrl',
      when: (v) => v.source === 'streamlabs',
      label: 'Streamlabs chat box URL',
      type: 'text',
      default: '',
      placeholder: 'https://streamlabs.com/widgets/chat-box/v1/…',
      group: 'Chat',
      help: 'Streamlabs → Chat box → the widget URL (as for OBS). It holds a private key: kept on this PC, never in shared layouts, exported overlays or settings backups (paste it again after restoring one)',
    },
    {
      key: 'kickChannel',
      when: (v) => v.source === 'kick',
      label: 'Kick channel',
      type: 'text',
      default: '',
      placeholder: 'your channel name',
      group: 'Chat',
      help: 'The name in your channel’s address (kick.com/name). Shown with Kick’s own chat page, as in OBS: its look, and nothing posted',
    },
    { key: 'kickTrimTop', when: (v) => v.source === 'kick', label: 'Trim off the top', type: 'number', default: 110, min: 0, max: 300, step: 2, unit: 'px', group: 'Chat', help: 'Hides Kick’s chat header and the card under it (top gifters); less if your channel has no card, more for a pinned message (0: show it all)' },
    { key: 'kickTrimBottom', when: (v) => v.source === 'kick', label: 'Trim off the bottom', type: 'number', default: 130, min: 0, max: 300, step: 2, unit: 'px', group: 'Chat', help: 'Hides Kick’s message box, its buttons and the chat mode line (0: show them)' },
    { key: 'channel', when: (v) => v.source === 'twitch' || v.source == null, label: 'Twitch channel', type: 'text', default: '', placeholder: 'your channel name', group: 'Chat', help: 'The name in your channel’s address (twitch.tv/name). Chat is read without logging in: nothing is posted' },
    { key: 'max', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Messages on screen (at most)', type: 'number', default: 12, min: 3, max: 50, step: 1, group: 'Chat' },
    { key: 'fade', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Messages fade after', type: 'number', default: 45, min: 0, max: 600, step: 5, unit: 's', group: 'Chat', help: '0: they stay until newer ones push them out' },
    {
      key: 'order',
      when: (v) => v.source !== 'streamlabs' && v.source !== 'kick',
      label: 'Newest',
      type: 'select',
      default: 'bottom',
      options: [
        ['bottom', 'At the bottom'],
        ['top', 'At the top'],
      ],
      group: 'Chat',
    },
    { key: 'emotes', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Show emotes', type: 'bool', default: true, group: 'What to show', help: 'Twitch emotes as pictures (from Twitch); off: their names as text' },
    { key: 'badges', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Show badges (streamer, mod, VIP, sub)', type: 'bool', default: true, group: 'What to show' },
    { key: 'events', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Subs, raids and cheers', type: 'bool', default: true, group: 'What to show' },
    { key: 'hideCommands', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Hide commands (messages starting with !)', type: 'bool', default: true, group: 'What to show' },
    { key: 'hideBots', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Hide chat bots (Nightbot, StreamElements, Streamlabs…)', type: 'bool', default: true, group: 'What to show' },
    { key: 'hideUsers', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Also hide', type: 'text', default: '', placeholder: 'names, comma separated', group: 'What to show' },
    { key: 'highlight', when: (v) => v.source !== 'streamlabs' && v.source !== 'kick', label: 'Highlight messages with', type: 'text', default: '', placeholder: 'your name, words, comma separated', group: 'What to show', help: 'Messages naming any of these stand out' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    // A new build: the last one's Twitch connection (if any) closes now, whatever the source.
    const build = (builds.get(ctx.id) ?? 0) + 1;
    builds.set(ctx.id, build);
    const current = () => builds.get(ctx.id) === build;
    sockets.get(ctx.id)?.close();
    sockets.delete(ctx.id);
    if (s.source === 'streamlabs') return streamlabs(root, ctx);
    if (s.source === 'kick') return kick(root, ctx);
    root.classList.add('chat');
    const list = h('div', 'ch-list');
    const status = h('div', 'ch-status dim');
    root.append(list, status);
    const newestTop = s.order === 'top';
    toggle(root, 'ch-top', newestTop);
    const typed = String(s.channel ?? '').trim();
    const channel = twitchLogin(typed);
    const max = Math.max(3, Number(s.max) || 12);
    const fade = Math.max(0, Number(s.fade) || 0);
    const words = (v: unknown) =>
      String(v ?? '')
        .split(',')
        .map((x) => x.trim().toLowerCase())
        .filter(Boolean);
    const hidden = new Set([...(s.hideBots !== false ? BOTS : []), ...words(s.hideUsers)]);
    const highlights = words(s.highlight);
    const preview = document.body.classList.contains('preview');
    let editing = false;

    /** Rows on screen, by message id, with who sent them (for timeouts). */
    const rows = new Map<string, { el: HTMLElement; user: string; timer: number }>();

    const visible = () => toggle(root, 'auto-hidden', !editing && !preview && rows.size === 0);

    const remove = (id: string) => {
      const r = rows.get(id);
      if (!r) return;
      clearTimeout(r.timer);
      r.el.remove();
      rows.delete(id);
      visible();
    };

    const render = (l: Line) => {
      const el = h('div', `ch-row ch-${l.kind}${l.action ? ' ch-action' : ''}`);
      if (l.kind === 'event') {
        el.append(h('span', 'ch-event', l.event ?? ''));
        if (!l.parts.length) return el;
        el.append(h('br'));
      }
      if (s.badges !== false) {
        for (const b of l.badges) {
          const def = BADGES[b];
          if (!def) continue;
          const chip = h('span', 'ch-badge', def[0]);
          chip.style.setProperty('--badge', def[1]);
          el.append(chip);
        }
      }
      const name = h('span', 'ch-name', l.name);
      name.style.color = l.color;
      el.append(name, h('span', 'ch-colon', l.action ? ' ' : ': '));
      const msg = h('span', 'ch-msg');
      if (l.action) msg.style.color = l.color;
      for (const p of l.parts) {
        if (typeof p === 'string') msg.append(document.createTextNode(p));
        else if (s.emotes !== false) {
          const img = document.createElement('img');
          img.className = 'ch-emote';
          img.alt = p.alt;
          img.title = p.alt;
          img.loading = 'eager';
          img.referrerPolicy = 'no-referrer';
          img.src = `https://static-cdn.jtvnw.net/emoticons/v2/${encodeURIComponent(p.emote)}/default/dark/2.0`;
          img.onerror = () => img.replaceWith(document.createTextNode(p.alt));
          msg.append(img);
        } else msg.append(document.createTextNode(p.alt));
      }
      el.append(msg);
      return el;
    };

    const add = (l: Line) => {
      if (rows.has(l.id)) return;
      const el = render(l);
      if (newestTop) list.prepend(el);
      else list.append(el);
      const timer = fade > 0 && !editing && !preview ? window.setTimeout(() => remove(l.id), fade * 1000) : 0;
      rows.set(l.id, { el, user: l.user, timer });
      // The oldest go once there are more than fit the setting.
      while (rows.size > max) remove(rows.keys().next().value as string);
      visible();
    };

    const clearAll = () => {
      for (const id of [...rows.keys()]) remove(id);
    };

    const showSample = () => {
      clearAll();
      for (const l of SAMPLE) add(l);
    };

    // Twitch chat, read without logging in.
    let ws: WebSocket | null = null;
    let retry = 1000;
    let pong = 0;
    const say = (msg: string) => {
      text(status, msg);
      toggle(root, 'ch-has-status', !!msg);
    };

    const onLine = (raw: string) => {
      const m = parseIrc(raw);
      switch (m.command) {
        case 'PING':
          ws?.send(`PONG :${m.trailing || 'tmi.twitch.tv'}`);
          return;
        case 'PONG':
          clearTimeout(pong);
          return;
        case '001':
          return;
        case 'JOIN':
          if (m.user.startsWith('justinfan')) {
            retry = 1000;
            say('');
            ctx.log?.(`chat: reading twitch.tv/${channel}`);
          }
          return;
        case 'RECONNECT':
          ws?.close();
          return;
        case 'NOTICE':
          ctx.log?.(`chat: Twitch says "${m.trailing}"`);
          say(m.trailing);
          return;
        case 'CLEARCHAT': {
          // A user timed out or banned: their messages go; no user: the whole chat cleared.
          const who = m.trailing.toLowerCase();
          if (!who) return clearAll();
          for (const [id, r] of [...rows]) if (r.user === who) remove(id);
          return;
        }
        case 'CLEARMSG':
          if (m.tags['target-msg-id']) remove(m.tags['target-msg-id']);
          return;
        case 'USERNOTICE': {
          if (s.events === false) return;
          const kinds = ['sub', 'resub', 'subgift', 'submysterygift', 'raid', 'announcement', 'giftpaidupgrade', 'primepaidupgrade'];
          if (!kinds.includes(m.tags['msg-id'] ?? '')) return;
          const login = (m.tags.login ?? m.user).toLowerCase();
          if (hidden.has(login)) return;
          const msgText = m.trailing;
          add({
            id: m.tags.id || `${Date.now()}-${Math.random()}`,
            user: login,
            name: m.tags['display-name'] || login,
            color: nameColor(m.tags.color ?? '', login),
            badges: badgesOf(m.tags.badges),
            parts: msgText ? splitEmotes(msgText, m.tags.emotes ?? '') : [],
            action: false,
            kind: 'event',
            event: m.tags['system-msg'] || (m.tags['msg-id'] === 'raid' ? `Raid from ${m.tags['msg-param-displayName'] ?? login}` : 'New sub'),
          });
          return;
        }
        case 'PRIVMSG': {
          const login = m.user.toLowerCase();
          let msgText = m.trailing;
          if (hidden.has(login)) return;
          // "/me" messages.
          const action = msgText.startsWith('\u0001ACTION ') && msgText.endsWith('\u0001');
          if (action) msgText = msgText.slice(8, -1);
          if (s.hideCommands !== false && msgText.trimStart().startsWith('!')) return;
          const lower = msgText.toLowerCase();
          const bits = Number(m.tags.bits) || 0;
          const kind: Line['kind'] =
            bits > 0 && s.events !== false
              ? 'event'
              : m.tags['msg-id'] === 'highlighted-message'
                ? 'highlight'
                : highlights.some((w) => hasWord(lower, w))
                  ? 'mention'
                  : m.tags['first-msg'] === '1'
                    ? 'first'
                    : 'msg';
          add({
            id: m.tags.id || `${Date.now()}-${Math.random()}`,
            user: login,
            name: m.tags['display-name'] || m.user,
            color: nameColor(m.tags.color ?? '', login),
            badges: badgesOf(m.tags.badges),
            parts: splitEmotes(msgText, m.tags.emotes ?? ''),
            action,
            kind,
            event: kind === 'event' ? `${m.tags['display-name'] || m.user} cheered ${bits} bit${bits === 1 ? '' : 's'}` : undefined,
          });
          return;
        }
      }
    };

    const badgesOf = (tag: string | undefined) => (tag ? tag.split(',').map((b) => b.split('/')[0]) : []);

    const connect = () => {
      if (!current() || !channel || preview) return;
      say(`Connecting to twitch.tv/${channel}…`);
      const sock = new WebSocket('wss://irc-ws.chat.twitch.tv:443');
      ws = sock;
      sockets.set(ctx.id, sock);
      let keep = 0;
      sock.onopen = () => {
        if (!current()) return sock.close();
        sock.send('CAP REQ :twitch.tv/tags twitch.tv/commands');
        sock.send('PASS SCHMOOPIIE');
        sock.send(`NICK justinfan${10000 + Math.floor(Math.random() * 80000)}`);
        sock.send(`JOIN #${channel}`);
        // A quiet connection is checked now and then: no answer, a new one.
        keep = window.setInterval(() => {
          if (sock.readyState !== WebSocket.OPEN) return;
          sock.send('PING :apex');
          clearTimeout(pong);
          pong = window.setTimeout(() => sock.close(), 10000);
        }, 120000);
      };
      sock.onmessage = (ev) => {
        if (!current()) return sock.close();
        for (const l of String(ev.data).split('\r\n')) if (l) onLine(l);
      };
      sock.onclose = () => {
        clearInterval(keep);
        clearTimeout(pong);
        if (ws === sock) ws = null;
        if (sockets.get(ctx.id) === sock) sockets.delete(ctx.id);
        if (!current()) return;
        say(`Reconnecting to twitch.tv/${channel}…`);
        window.setTimeout(connect, retry);
        retry = Math.min(retry * 2, 30000);
      };
    };

    if (!channel) say(typed ? 'That is not a Twitch channel name (letters, digits and _)' : 'Set your Twitch channel in this overlay’s settings');
    if (preview) showSample();
    connect();
    visible();

    return {
      update(topic, data) {
        if (topic !== 'status') return;
        const was = editing;
        editing = !!(data as Status).editMode;
        if (editing && !was && !rows.size) showSample();
        if (!editing && was) {
          // Out of edit mode: the sample goes, real messages stay (and fade from now).
          for (const l of SAMPLE) remove(l.id);
          if (fade > 0 && !preview) for (const [id, r] of rows) if (!r.timer) r.timer = window.setTimeout(() => remove(id), fade * 1000);
        }
        visible();
      },
    };
  },
};

/** A Twitch login from what was typed (twitch.tv/Name, #name, Name), else '' (Twitch logins
 *  are 1 to 25 letters, digits and _). */
export function twitchLogin(raw: string): string {
  const s = raw.trim().replace(/^.*twitch\.tv\//i, '').replace(/^#/, '').replace(/[/?#].*$/, '').toLowerCase();
  return /^[a-z0-9_]{1,25}$/.test(s) ? s : '';
}

/** A Streamlabs widget URL (https, on streamlabs.com), else null: nothing else is loaded. */
export function streamlabsUrl(raw: unknown): string | null {
  try {
    const u = new URL(String(raw ?? '').trim());
    const host = u.hostname.toLowerCase();
    if (u.protocol !== 'https:' || !(host === 'streamlabs.com' || host.endsWith('.streamlabs.com'))) return null;
    if (!u.pathname.startsWith('/widgets/')) return null;
    return u.toString();
  } catch {
    return null;
  }
}

/** The Streamlabs chat box: its widget page in the overlay (as OBS shows it). */
function streamlabs(root: HTMLElement, ctx: Parameters<OverlayDef['create']>[1]): ReturnType<OverlayDef['create']> {
  const s = ctx.settings;
  root.classList.add('chat', 'ch-streamlabs');
  const preview = document.body.classList.contains('preview');
  const url = streamlabsUrl(s.streamlabsUrl);
  const note = h('div', 'ch-status dim');
  root.append(note);
  if (preview || !url) {
    // The settings preview (built again at every key typed) does not load the widget.
    root.classList.add('ch-has-status');
    text(note, !url ? (String(s.streamlabsUrl ?? '').trim() ? 'That is not a Streamlabs widget URL (https://streamlabs.com/widgets/…)' : 'Paste your Streamlabs chat box URL in this overlay’s settings') : 'Your Streamlabs chat box shows here');
    if (!preview && String(s.streamlabsUrl ?? '').trim()) ctx.log?.('chat: the Streamlabs URL is not a streamlabs.com widget address');
    return { update() {} };
  }
  const frame = document.createElement('iframe');
  frame.className = 'ch-frame';
  frame.src = url;
  frame.title = 'Streamlabs chat box';
  // Its own page, scripts on (the widget runs on them), nothing it may open or navigate to.
  frame.setAttribute('sandbox', 'allow-scripts allow-same-origin');
  frame.referrerPolicy = 'no-referrer';
  frame.setAttribute('allowtransparency', 'true');
  frame.onload = () => ctx.log?.('chat: Streamlabs chat box loaded');
  root.append(frame);
  return { update() {} };
}

/** A Kick channel name (kick.com/Name, Name), else null. */
export function kickSlug(raw: unknown): string | null {
  const t = String(raw ?? '').trim();
  const s = (t.split('kick.com/').pop() ?? '').split(/[/?#]/)[0].trim().toLowerCase();
  return s && s.length <= 64 && /^[a-z0-9_-]+$/.test(s) ? s : null;
}

/** Kick's own pop-out chat in the overlay (as an OBS browser source shows it), its header and
 *  message box trimmed off by moving the page up and making it taller than the overlay. */
function kick(root: HTMLElement, ctx: Parameters<OverlayDef['create']>[1]): ReturnType<OverlayDef['create']> {
  const s = ctx.settings;
  root.classList.add('chat', 'ch-embed');
  const preview = document.body.classList.contains('preview');
  const slug = kickSlug(s.kickChannel);
  const note = h('div', 'ch-status dim');
  root.append(note);
  if (preview || !slug) {
    root.classList.add('ch-has-status');
    text(note, !slug ? (String(s.kickChannel ?? '').trim() ? 'That is not a Kick channel name' : 'Set your Kick channel in this overlay’s settings') : `kick.com/${slug}’s chat shows here`);
    return { update() {} };
  }
  const top = Math.max(0, Number(s.kickTrimTop) || 0);
  const bottom = Math.max(0, Number(s.kickTrimBottom) || 0);
  const clip = h('div', 'ch-clip');
  const frame = document.createElement('iframe');
  frame.className = 'ch-frame';
  frame.src = `https://kick.com/popout/${encodeURIComponent(slug)}/chat`;
  frame.title = `Kick chat: ${slug}`;
  frame.setAttribute('sandbox', 'allow-scripts allow-same-origin');
  frame.referrerPolicy = 'no-referrer';
  // Kick's page reads the keyboard layout (it has a message box): allowed, so it does not fail.
  frame.allow = 'keyboard-map';
  frame.style.top = `-${top}px`;
  frame.style.height = `calc(100% + ${top + bottom}px)`;
  frame.onload = () => ctx.log?.(`chat: Kick chat for ${slug} loaded`);
  clip.append(frame);
  root.append(clip);
  return { update() {} };
}
