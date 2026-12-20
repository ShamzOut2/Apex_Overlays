import { h, show } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { Pit, Status } from '../lib/types';

/** Where the setup screen is, in per cent of the game's screen (left, top, width, height):
 *  the larger of iRacing's garage and Le Mans Ultimate's setup screen, so one area covers
 *  both. Adjustable (Area: your own), as a game's UI scale moves it. */
const SETUP_AREA = [2, 7, 96, 86];

/** Covers the setup menu while the garage (setup) screen is up, so a stream does not show your
 *  setup: the window over the game (or the browser source over the game capture in OBS), the
 *  cover over the setup menu's part of it. */
export const garageCover: OverlayDef = {
  kind: 'garageCover',
  cpu: 'low',
  fill: true,
  name: 'Garage cover',
  description:
    'Hides your setup on stream: covers the setup menu while the garage (setup) screen is up, with your message or your own picture (a setup sponsor’s, say). Size the window over the game, or add it over the game capture in OBS.',
  topics: ['pit', 'status'],
  // Only whether you are in the garage: 5 times a second is soon enough.
  rates: { pit: 5 },
  size: [1920, 1080],
  commonDefaults: { hideWhenNotDriving: false },
  settings: [
    {
      key: 'area',
      label: 'Covers',
      type: 'select',
      default: 'setup',
      options: [
        ['setup', 'The setup menu (iRacing’s or Le Mans Ultimate’s, whichever is larger)'],
        ['full', 'The whole window'],
        ['custom', 'An area you set'],
      ],
      group: 'Area',
      help: 'Size the window to the game’s screen (or the browser source to the game capture in OBS): the cover goes over the setup menu’s part of it. While moving overlays it shows with its outline, to line it up with the garage screen open',
    },
    { key: 'areaLeft', when: (v) => v.area === 'custom', label: 'From the left', type: 'number', default: SETUP_AREA[0], min: 0, max: 100, step: 0.5, unit: '%', group: 'Area' },
    { key: 'areaTop', when: (v) => v.area === 'custom', label: 'From the top', type: 'number', default: SETUP_AREA[1], min: 0, max: 100, step: 0.5, unit: '%', group: 'Area' },
    { key: 'areaWidth', when: (v) => v.area === 'custom', label: 'Width', type: 'number', default: SETUP_AREA[2], min: 5, max: 100, step: 0.5, unit: '%', group: 'Area' },
    { key: 'areaHeight', when: (v) => v.area === 'custom', label: 'Height', type: 'number', default: SETUP_AREA[3], min: 5, max: 100, step: 0.5, unit: '%', group: 'Area' },
    { key: 'picture', label: 'Your picture', type: 'image', default: '', group: 'Look', help: 'Shown in the cover instead of the message: a setup sponsor’s artwork, your channel’s. Any size: it is made larger or smaller to fit' },
    {
      key: 'fit',
      label: 'Picture fits',
      type: 'select',
      default: 'contain',
      options: [
        ['contain', 'Whole picture, as large as fits (the background around it)'],
        ['cover', 'Filling the cover (its edges cut off as needed)'],
      ],
      group: 'Look',
    },
    { key: 'image', label: 'Or a picture’s web address', type: 'text', default: '', group: 'Look', help: 'https://… — used when no picture is chosen above' },
    { key: 'title', label: 'Message', type: 'text', default: 'Setup hidden', group: 'Look', help: 'Shown without a picture' },
    { key: 'subtitle', label: 'Under it', type: 'text', default: 'Back on track shortly', group: 'Look' },
    { key: 'showLogo', label: 'Apex Overlays logo', type: 'bool', default: true, group: 'Look' },
    { key: 'background', label: 'Background', type: 'color', default: '#0b0d12', group: 'Look' },
    { key: 'accent', label: 'Accent', type: 'color', default: '#a855f7', group: 'Look' },
    { key: 'opacity', label: 'Opacity', type: 'number', default: 100, min: 50, max: 100, unit: '%', group: 'Look', help: 'Below 100% the game shows through a little: keep it high for a setup to stay unreadable' },
    { key: 'linger', label: 'Keep covering after the garage closes', type: 'number', default: 1, min: 0, max: 10, step: 0.5, unit: 's', group: 'Behaviour', help: 'So a flick between screens never shows a frame of the setup' },
  ],
  create(root, ctx) {
    const s = ctx.settings;
    const preview = new URLSearchParams(location.search).has('preview');
    root.classList.add('gcover');
    root.style.setProperty('--gc-bg', s.background as string);
    root.style.setProperty('--gc-accent', s.accent as string);
    root.style.setProperty('--gc-opacity', String((s.opacity as number) / 100));

    // The covered area, in per cent of the window.
    const area = s.area === 'full' ? [0, 0, 100, 100] : s.area === 'custom' ? [s.areaLeft, s.areaTop, s.areaWidth, s.areaHeight].map(Number) : SETUP_AREA;
    const card = h('div', 'gc-card');
    card.style.left = `${area[0]}%`;
    card.style.top = `${area[1]}%`;
    card.style.width = `${Math.min(area[2], 100 - area[0])}%`;
    card.style.height = `${Math.min(area[3], 100 - area[1])}%`;

    const file = (s.picture as string).trim();
    const url = file ? `/team-logos/${encodeURIComponent(file)}` : /^https?:\/\//i.test((s.image as string).trim()) ? (s.image as string).trim() : '';
    if (url) {
      // Any size: scaled up or down to the cover (whole, or filling it).
      const img = h('img', `gc-image ${s.fit === 'cover' ? 'fill' : 'whole'}`);
      img.src = url;
      img.alt = '';
      card.append(img);
    } else {
      if (s.showLogo) {
        const logo = h('img', 'gc-logo');
        logo.src = '/assets/brand/apex-overlays-icon-256.png';
        logo.alt = '';
        card.append(logo);
      } else {
        const lock = h('div', 'gc-lock');
        lock.innerHTML =
          '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="4.5" y="10.5" width="15" height="10" rx="2"/><path d="M8 10.5V7.5a4 4 0 0 1 8 0v3"/></svg>';
        card.append(lock);
      }
      card.append(h('div', 'gc-title', s.title as string), h('div', 'gc-sub', s.subtitle as string));
    }
    const label = h('div', 'gc-edit', 'Garage cover: line this up with the setup menu (open the garage to see it)');
    card.append(label);
    root.append(card);

    let garage = false;
    let connected = false;
    let editing = false;
    let closedAt = 0;
    let timer = 0;
    const render = () => {
      const lingering = !garage && closedAt > 0 && performance.now() - closedAt < (s.linger as number) * 1000;
      const on = (connected && (garage || lingering)) || editing || preview;
      root.classList.toggle('auto-hidden', !on);
      root.classList.toggle('gc-editing', editing && !garage);
      show(card, on);
      if (lingering && !timer) {
        timer = window.setTimeout(() => {
          timer = 0;
          render();
        }, (s.linger as number) * 1000 + 50);
      }
    };
    render();
    return {
      update(topic, data) {
        if (topic === 'status') {
          const st = data as Status;
          editing = !!st.editMode;
          connected = !!st.connected;
          if (!connected) garage = false;
        } else if (topic === 'pit') {
          const g = !!(data as Pit).garage;
          if (garage && !g) closedAt = performance.now();
          garage = g;
        }
        render();
      },
    };
  },
};
