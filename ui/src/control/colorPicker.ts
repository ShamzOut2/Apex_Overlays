// The app's own colour picker: a swatch that opens a panel with a colour square, a hue bar, a
// hex box, the eyedropper (where the browser has one) and recent colours. The browser's own
// `<input type="color">` hands off to the system's picker, which in the desktop app (WebView2
// on Windows) does not always open or hand the colour back.

import { h } from '../lib/dom';

type Hsv = [number, number, number];

/** "#abc", "abc", "#aabbcc" → "#aabbcc"; null when it is not a colour. */
export function normHex(v: string): string | null {
  let s = v.trim().replace(/^#/, '').toLowerCase();
  if (/^[0-9a-f]{3}$/.test(s)) s = s.replace(/./g, (c) => c + c);
  return /^[0-9a-f]{6}$/.test(s) ? `#${s}` : null;
}

function toHsv(hex: string): Hsv {
  const n = parseInt(hex.slice(1), 16);
  const r = ((n >> 16) & 255) / 255;
  const g = ((n >> 8) & 255) / 255;
  const b = (n & 255) / 255;
  const max = Math.max(r, g, b);
  const d = max - Math.min(r, g, b);
  let hue = 0;
  if (d) hue = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [((hue * 60) + 360) % 360, max ? d / max : 0, max];
}

function toHex([hue, s, v]: Hsv): string {
  const f = (n: number) => {
    const k = (n + hue / 60) % 6;
    return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255);
  };
  return `#${[f(5), f(3), f(1)].map((x) => x.toString(16).padStart(2, '0')).join('')}`;
}

const PRESETS = ['#ff3d57', '#ff8c42', '#ffd23f', '#3ddc84', '#2ee6d6', '#3fa7ff', '#3d5afe', '#b26bff', '#ff5fd2', '#ffffff', '#9aa3b5', '#0b0e13'];
const RECENT_KEY = 'apex.recentColours';

function recent(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(RECENT_KEY) ?? '[]');
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string' && !!normHex(x)).slice(0, 12) : [];
  } catch {
    return [];
  }
}

function remember(hex: string) {
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify([hex, ...recent().filter((x) => x !== hex)].slice(0, 12)));
  } catch {
    /* private window: no recent colours */
  }
}

/** The panel open now (one at a time). */
let openPanel: { close: () => void } | null = null;

export interface ColourInput extends HTMLElement {
  /** Show another colour (without telling the owner). */
  setValue(v: string): void;
}

/**
 * A colour swatch that opens the picker. `onChange(hex, done)` is called as the colour moves
 * (done false) and once more when the panel closes on a new colour (done true): pages that
 * redraw on a change should act only on `done`.
 */
export function colourInput(value: string, onChange: (hex: string, done: boolean) => void, opts: { title?: string; fallback?: string } = {}): ColourInput {
  let cur = normHex(value) ?? normHex(opts.fallback ?? '') ?? '#ffffff';
  const btn = h('button', 'colour-swatch') as HTMLButtonElement & ColourInput;
  btn.type = 'button';
  if (opts.title) btn.title = opts.title;
  const paint = () => {
    btn.style.setProperty('--swatch', cur);
    btn.dataset.value = cur;
  };
  paint();
  btn.setValue = (v: string) => {
    cur = normHex(v) ?? cur;
    paint();
  };
  btn.onclick = (e) => {
    e.preventDefault();
    open();
  };

  function open() {
    openPanel?.close();
    const start = cur;
    let hsv = toHsv(cur);
    const panel = h('div', 'colour-panel');
    const sv = h('div', 'cp-sv');
    const svThumb = h('div', 'cp-thumb');
    sv.append(svThumb);
    const hue = h('div', 'cp-hue');
    const hueThumb = h('div', 'cp-hthumb');
    hue.append(hueThumb);
    const row = h('div', 'cp-row');
    const preview = h('span', 'cp-preview');
    const hex = h('input', 'cp-hex') as HTMLInputElement;
    hex.spellcheck = false;
    hex.maxLength = 7;
    row.append(preview, hex);
    if ('EyeDropper' in window) {
      const drop = h('button', 'cp-drop', '⌖') as HTMLButtonElement;
      drop.type = 'button';
      drop.title = 'Pick a colour from the screen';
      drop.onclick = async () => {
        try {
          const Ctor = (window as unknown as { EyeDropper: new () => { open: () => Promise<{ sRGBHex: string }> } }).EyeDropper;
          const r = await new Ctor().open();
          const v = normHex(r.sRGBHex);
          if (v) set(toHsv(v), true);
        } catch {
          /* cancelled */
        }
      };
      row.append(drop);
    }
    const swatches = h('div', 'cp-swatches');
    const swatch = (c: string) => {
      const s = h('button', 'cp-sw') as HTMLButtonElement;
      s.type = 'button';
      s.title = c;
      s.style.background = c;
      s.onclick = () => set(toHsv(c), true);
      return s;
    };
    swatches.append(...PRESETS.map(swatch));
    const rec = recent().filter((c) => !PRESETS.includes(c));
    const recentRow = h('div', 'cp-swatches');
    recentRow.append(...rec.map(swatch));
    const done = h('button', 'primary cp-done', 'Done') as HTMLButtonElement;
    done.type = 'button';
    const cancel = h('button', 'cp-cancel', 'Cancel') as HTMLButtonElement;
    cancel.type = 'button';
    const foot = h('div', 'cp-foot');
    foot.append(cancel, done);
    panel.append(sv, hue, row, swatches);
    if (rec.length) panel.append(h('div', 'cp-label', 'Recent'), recentRow);
    panel.append(foot);

    const draw = () => {
      const pure = toHex([hsv[0], 1, 1]);
      sv.style.background = `linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, ${pure})`;
      svThumb.style.left = `${hsv[1] * 100}%`;
      svThumb.style.top = `${(1 - hsv[2]) * 100}%`;
      hueThumb.style.left = `${(hsv[0] / 360) * 100}%`;
      preview.style.background = cur;
      if (document.activeElement !== hex) hex.value = cur;
    };
    function set(v: Hsv, fromOutside = false) {
      hsv = v;
      cur = toHex(hsv);
      if (fromOutside) hex.value = cur;
      paint();
      draw();
      onChange(cur, false);
    }
    const drag = (el: HTMLElement, at: (x: number, y: number) => void) => {
      el.addEventListener('pointerdown', (e) => {
        e.preventDefault();
        el.setPointerCapture(e.pointerId);
        const move = (ev: PointerEvent) => {
          const r = el.getBoundingClientRect();
          at(Math.min(1, Math.max(0, (ev.clientX - r.left) / r.width)), Math.min(1, Math.max(0, (ev.clientY - r.top) / r.height)));
        };
        move(e);
        el.onpointermove = move;
        el.onpointerup = () => (el.onpointermove = null);
      });
    };
    drag(sv, (x, y) => set([hsv[0], x, 1 - y]));
    drag(hue, (x) => set([Math.min(359.9, x * 360), hsv[1], hsv[2]]));
    hex.oninput = () => {
      const v = normHex(hex.value);
      if (v) set(toHsv(v));
    };
    hex.onkeydown = (e) => {
      if (e.key === 'Enter') close(true);
    };

    const outside = (e: PointerEvent) => {
      if (!panel.contains(e.target as Node) && e.target !== btn) close(true);
    };
    const keys = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.stopPropagation();
        close(false);
      }
    };
    function close(keep: boolean) {
      document.removeEventListener('pointerdown', outside, true);
      document.removeEventListener('keydown', keys, true);
      window.removeEventListener('resize', place);
      panel.remove();
      openPanel = null;
      if (!keep && cur !== start) {
        cur = start;
        paint();
        onChange(cur, true);
        return;
      }
      if (keep && cur !== start) {
        remember(cur);
        onChange(cur, true);
      }
    }
    done.onclick = () => close(true);
    cancel.onclick = () => close(false);
    // Beside the swatch, kept on screen.
    function place() {
      const r = btn.getBoundingClientRect();
      const w = panel.offsetWidth;
      const hh = panel.offsetHeight;
      const left = Math.min(window.innerWidth - w - 8, Math.max(8, r.left));
      const below = r.bottom + 6 + hh < window.innerHeight;
      panel.style.left = `${left}px`;
      panel.style.top = `${below ? r.bottom + 6 : Math.max(8, r.top - hh - 6)}px`;
    }
    document.body.append(panel);
    draw();
    place();
    hex.value = cur;
    document.addEventListener('pointerdown', outside, true);
    document.addEventListener('keydown', keys, true);
    window.addEventListener('resize', place);
    openPanel = { close: () => close(true) };
  }

  return btn;
}
