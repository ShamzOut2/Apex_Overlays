import { h, show } from '../lib/dom';
import type { OverlayDef } from '../lib/overlay';
import type { Pit, Status } from '../lib/types';

/** Covers the screen while the garage (setup) screen is up, so a stream does not show your
 *  setup: put it over the game in OBS (or on screen) where the setup would show. */
export const garageCover: OverlayDef = {
  kind: 'garageCover',
  fill: true,
  name: 'Garage cover',
  description: 'Hides your setup on stream: covers the screen while the garage (setup) screen is up, with your message. Size it over the game in OBS, or over the whole screen.',
  topics: ['pit', 'status'],
  size: [1280, 720],
  commonDefaults: { hideWhenNotDriving: false },
  settings: [
    { key: 'title', label: 'Message', type: 'text', default: 'Setup hidden', group: 'Look' },
    { key: 'subtitle', label: 'Under it', type: 'text', default: 'Back on track shortly', group: 'Look' },
    { key: 'showLogo', label: 'Apex Overlays logo', type: 'bool', default: true, group: 'Look' },
    { key: 'image', label: 'Picture instead', type: 'text', default: '', group: 'Look', help: 'A web address (https://…) of a picture to fill the cover with: your channel art, say. Left empty: the message' },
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

    const card = h('div', 'gc-card');
    const pic = (s.image as string).trim();
    if (/^https?:\/\//i.test(pic)) {
      const img = h('img', 'gc-image');
      img.src = pic;
      img.alt = '';
      card.append(img);
    } else {
      if (s.showLogo) {
        const logo = h('img', 'gc-logo');
        logo.src = '/assets/brand/apex-overlays-icon-256.png';
        logo.alt = '';
        card.append(logo);
      }
      const lock = h('div', 'gc-lock');
      lock.innerHTML =
        '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="4.5" y="10.5" width="15" height="10" rx="2"/><path d="M8 10.5V7.5a4 4 0 0 1 8 0v3"/></svg>';
      // A padlock in place of the logo when that is off.
      if (!s.showLogo) card.append(lock);
      card.append(h('div', 'gc-title', s.title as string), h('div', 'gc-sub', s.subtitle as string));
    }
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
