// Renders forms from a settings schema (see lib/settings.ts).

import { newBadge } from './whatsNew';
import { lmuBadge } from '../lib/badges';
import { h } from '../lib/dom';
import { colourInput, normHex } from './colorPicker';
import type { ColumnSetting, SettingDef, Values } from '../lib/settings';

export type OnChange = (key: string, value: unknown) => void;

/** Equal values; numbers within a hair (the app stores some as 32-bit floats: 6.9 comes back as
 *  6.900000095), so a setting left alone never reads as changed. */
const same = (a: unknown, b: unknown) =>
  typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-6 * Math.max(1, Math.abs(b)) : JSON.stringify(a) === JSON.stringify(b);

/** Lists for text settings that name one (e.g. your Garage 61 teams), filled in by the pages. */
export const CHOICES: Record<string, () => [string, string][]> = {};

const ICONS = {
  grip: '<svg viewBox="0 0 10 14" fill="currentColor" aria-hidden="true"><circle cx="2.5" cy="2.5" r="1.3"/><circle cx="7.5" cy="2.5" r="1.3"/><circle cx="2.5" cy="7" r="1.3"/><circle cx="7.5" cy="7" r="1.3"/><circle cx="2.5" cy="11.5" r="1.3"/><circle cx="7.5" cy="11.5" r="1.3"/></svg>',
  up: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 15 6-6 6 6"/></svg>',
  down: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>',
  remove: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>',
  add: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg>',
  search: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>',
  info: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><circle cx="8" cy="8" r="6.5"/><path d="M8 7.2v4" stroke-linecap="round"/><circle cx="8" cy="4.9" r="0.9" fill="currentColor" stroke="none"/></svg>',
};

/** The one pop-up for every ⓘ: kept on the page itself so a scrolling list cannot clip it. */
let tipEl: HTMLElement | null = null;
function showTip(at: HTMLElement, title: string, body: string) {
  if (!tipEl) {
    tipEl = h('div', 'col-tip');
    tipEl.setAttribute('role', 'tooltip');
    document.body.append(tipEl);
  }
  const t = tipEl;
  t.replaceChildren(h('b', '', title), h('span', '', body));
  t.classList.add('on');
  const r = at.getBoundingClientRect();
  const x = Math.min(Math.max(8, r.left + r.width / 2 - t.offsetWidth / 2), innerWidth - t.offsetWidth - 8);
  let y = r.top - t.offsetHeight - 8;
  if (y < 8) y = r.bottom + 8;
  t.style.left = `${x}px`;
  t.style.top = `${y}px`;
}
const hideTip = () => tipEl?.classList.remove('on');

/** Shown columns in order (drag, or ↑↓ on a row, to reorder; ✕ to remove) beside the rest to
 *  add (+ adds at the end; drag one across to put it in place; drag a shown one back to remove
 *  it), with a search. Above them, the order as the overlay's header reads. */
function columnsControl(s: Extract<SettingDef, { type: 'columns' }>, value: ColumnSetting[], onChange: OnChange): HTMLElement {
  const box = h('div', 'columns');
  const cols = value.map((c) => ({ ...c }));
  const def = (id: string) => s.columns.find((c) => c.id === id);
  // "Name — CODE": the name, and the code the overlay shows (an upper-case name without one).
  const parts = (id: string) => {
    const [name, code] = (def(id)?.label ?? id).split(' — ');
    return { name, code: code ?? '' };
  };
  const nameEl = (id: string) => {
    const { name } = parts(id);
    const d = def(id);
    const el = h('span', 'col-name');
    el.append(h('span', 'col-text', name));
    if (d?.lmu) el.append(lmuBadge(typeof d.lmu === 'string' ? d.lmu : undefined));
    if (d?.info) {
      const i = h('span', 'col-info');
      i.innerHTML = ICONS.info;
      i.tabIndex = 0;
      i.setAttribute('aria-label', d.info);
      const on = () => showTip(i, name, d.info!);
      i.addEventListener('mouseenter', on);
      i.addEventListener('focus', on);
      i.addEventListener('mouseleave', hideTip);
      i.addEventListener('blur', hideTip);
      el.append(i);
    }
    return el;
  };
  const icon = (cls: string, svg: string, title: string) => {
    const b = h('button', `col-icon ${cls}`);
    b.type = 'button';
    b.innerHTML = svg;
    b.title = title;
    b.setAttribute('aria-label', title);
    return b;
  };
  const commit = () => {
    hideTip();
    onChange(s.key, cols.map((x) => ({ ...x })));
    draw();
  };
  /** Show column `id` just before or after `target` (or last when there is none). */
  const place = (id: string, target: string | null, after: boolean) => {
    const c = cols.find((x) => x.id === id);
    if (!c || id === target) return;
    c.on = true;
    cols.splice(cols.indexOf(c), 1);
    const at = target ? cols.findIndex((x) => x.id === target) + (after ? 1 : 0) : cols.map((x) => x.on).lastIndexOf(true) + 1;
    cols.splice(at, 0, c);
    commit();
  };
  // The column being dragged is kept here rather than read back from the drag data: some
  // browsers (WebView2 on Windows) do not report custom data types while dragging.
  let dragged: string | null = null;
  const dragFrom = (el: HTMLElement, id: string) => {
    el.draggable = true;
    el.addEventListener('dragstart', (e) => {
      dragged = id;
      hideTip();
      e.dataTransfer?.setData('text/plain', id);
      if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move';
      el.classList.add('dragging');
    });
    el.addEventListener('dragend', () => {
      dragged = null;
      el.classList.remove('dragging');
      clearMarks();
    });
  };
  const accept = (e: DragEvent) => {
    if (dragged == null) return false;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
    return true;
  };
  const clearMarks = () => box.querySelectorAll('.drop-before, .drop-after, .drop-in').forEach((x) => x.classList.remove('drop-before', 'drop-after', 'drop-in'));

  // What stays across redraws: the search, and where the list of others was scrolled.
  let query = '';
  let availScroll = 0;
  const search = h('input', 'col-search-input');
  search.type = 'search';
  search.placeholder = 'Search';
  search.setAttribute('aria-label', 'Search the columns to add');
  search.addEventListener('input', () => {
    query = search.value.trim().toLowerCase();
    drawAvail();
  });
  const searchBox = h('label', 'col-search');
  searchBox.innerHTML = ICONS.search;
  searchBox.append(search);

  const avail = h('div', 'col-avail');
  avail.addEventListener('scroll', () => (availScroll = avail.scrollTop));
  const drawAvail = () => {
    const hidden = cols.filter((c) => !c.on).filter((c) => !query || (def(c.id)?.label ?? c.id).toLowerCase().includes(query));
    avail.replaceChildren();
    if (!hidden.length) avail.append(h('div', 'col-none', query ? 'Nothing matches' : 'Everything is shown'));
    for (const c of hidden) {
      const row = h('div', 'col-opt');
      dragFrom(row, c.id);
      row.title = 'Drag into the list to put it in place';
      const add = icon('add', ICONS.add, 'Add at the end');
      add.onclick = (e) => {
        e.preventDefault();
        place(c.id, null, true);
      };
      const { code } = parts(c.id);
      row.append(nameEl(c.id), code ? h('span', 'col-code', code) : h('span'), add);
      avail.append(row);
    }
    avail.scrollTop = availScroll;
  };

  const draw = () => {
    const shown = cols.filter((c) => c.on);
    const anyHidden = cols.some((c) => !c.on);

    // The overlay's header, in this order.
    const strip = h('div', 'col-strip');
    for (const c of shown) {
      const { name, code } = parts(c.id);
      const tag = h('span', c.id === 'name' ? 'wide' : '', code || name.toUpperCase());
      tag.dataset.id = c.id;
      strip.append(tag);
    }
    const mark = (id: string, on: boolean) => strip.querySelector(`[data-id="${CSS.escape(id)}"]`)?.classList.toggle('hl', on);

    const list = h('div', 'col-list');
    shown.forEach((c, i) => {
      const item = h('div', 'col-item');
      dragFrom(item, c.id);
      const below = (e: DragEvent) => e.offsetY > item.clientHeight / 2;
      item.addEventListener('dragenter', (e) => accept(e));
      item.addEventListener('dragover', (e) => {
        if (!accept(e)) return;
        clearMarks();
        item.classList.add(below(e) ? 'drop-after' : 'drop-before');
      });
      item.addEventListener('drop', (e) => {
        e.preventDefault();
        e.stopPropagation();
        const after = below(e);
        clearMarks();
        if (dragged != null) place(dragged, c.id, after);
      });
      item.addEventListener('mouseenter', () => mark(c.id, true));
      item.addEventListener('mouseleave', () => mark(c.id, false));
      const move = (d: number) => (e: Event) => {
        e.preventDefault();
        // Swap with the neighbouring shown column (hidden ones keep their place).
        const a = cols.indexOf(c);
        const b = cols.indexOf(shown[i + d]);
        [cols[a], cols[b]] = [cols[b], cols[a]];
        commit();
      };
      const up = icon('', ICONS.up, 'Move up');
      const down = icon('', ICONS.down, 'Move down');
      const remove = icon('remove', ICONS.remove, 'Remove');
      up.disabled = i === 0;
      down.disabled = i === shown.length - 1;
      up.onclick = move(-1);
      down.onclick = move(1);
      remove.onclick = (e) => {
        e.preventDefault();
        c.on = false;
        commit();
      };
      const grip = h('span', 'col-grip');
      grip.innerHTML = ICONS.grip;
      const acts = h('span', 'col-acts');
      acts.append(up, down, remove);
      const { code } = parts(c.id);
      item.append(grip, h('span', 'col-pos', String(i + 1)), nameEl(c.id), code ? h('span', 'col-code', code) : h('span'), acts);
      list.append(item);
    });
    if (!shown.length) list.append(h('div', 'col-empty', anyHidden ? 'Nothing shown — add some from the list' : 'Nothing shown'));

    // Dropping on the shown side away from a row puts it last; a shown one dropped on the
    // others' side is taken off.
    const shownPane = h('section', 'col-pane');
    const count = h('span', 'col-count', String(shown.length));
    const title = h('span', 'col-title', 'Shown');
    title.append(count);
    const head = h('div', 'col-head');
    head.append(title, h('span', 'col-hint', 'Drag to reorder'));
    shownPane.append(head, list);
    shownPane.addEventListener('dragover', (e) => {
      if (accept(e)) shownPane.classList.add('drop-in');
    });
    shownPane.addEventListener('dragleave', (e) => {
      if (!shownPane.contains(e.relatedTarget as Node)) shownPane.classList.remove('drop-in');
    });
    shownPane.addEventListener('drop', (e) => {
      e.preventDefault();
      clearMarks();
      if (dragged != null) place(dragged, null, true);
    });

    const panes = h('div', 'col-panes');
    panes.append(shownPane);
    if (anyHidden || query) {
      const addPane = h('section', 'col-pane');
      const head2 = h('div', 'col-head');
      head2.append(h('span', 'col-title', 'Add'), h('span', 'col-hint', 'Click + or drag across'));
      addPane.append(head2, searchBox, avail);
      addPane.addEventListener('dragover', (e) => {
        if (dragged != null && cols.find((c) => c.id === dragged)?.on) accept(e);
      });
      addPane.addEventListener('drop', (e) => {
        e.preventDefault();
        clearMarks();
        const c = cols.find((x) => x.id === dragged);
        if (c?.on) {
          c.on = false;
          commit();
        }
      });
      drawAvail();
      panes.append(addPane);
    }
    box.replaceChildren(...(shown.length ? [strip] : []), panes);
  };
  draw();
  return box;
}

/** A picture from the PC: chosen, shown small, taken off. Very large ones are made smaller
 *  (up to 3840 px across) before they are stored, to keep them quick to show. */
function imageControl(key: string, value: string, onChange: OnChange): HTMLElement {
  const box = h('div', 'image-pick');
  const thumb = h('img', 'image-thumb');
  const none = h('span', 'dim small', 'No picture');
  const pick = h('button', '', 'Choose a picture…');
  const clear = h('button', 'subtle', 'Remove');
  const status = h('span', 'dim small');
  const file = h('input');
  file.type = 'file';
  file.accept = 'image/png,image/jpeg,image/webp,image/svg+xml';
  file.hidden = true;
  pick.type = 'button';
  clear.type = 'button';
  const draw = (v: string) => {
    thumb.hidden = !v;
    none.hidden = !!v;
    clear.hidden = !v;
    if (v) thumb.src = `/team-logos/${v}`;
  };
  pick.onclick = () => file.click();
  clear.onclick = () => {
    onChange(key, '');
    draw('');
  };
  file.onchange = async () => {
    const f = file.files?.[0];
    file.value = '';
    if (!f) return;
    status.textContent = 'Saving…';
    try {
      let body: Blob = f;
      if (f.type !== 'image/svg+xml') {
        const img = await createImageBitmap(f);
        const k = Math.min(1, 3840 / Math.max(img.width, img.height));
        if (k < 1 || f.size > 7 * 1024 * 1024) {
          const c = document.createElement('canvas');
          c.width = Math.max(1, Math.round(img.width * k));
          c.height = Math.max(1, Math.round(img.height * k));
          c.getContext('2d')!.drawImage(img, 0, 0, c.width, c.height);
          body = await new Promise<Blob>((ok, fail) => c.toBlob((b) => (b ? ok(b) : fail(new Error('Could not read the picture'))), 'image/webp', 0.92));
        }
      }
      const r = await fetch('/api/team-logo', { method: 'POST', body });
      if (!r.ok) throw new Error(await r.text());
      const name = ((await r.json()) as { file: string }).file;
      onChange(key, name);
      draw(name);
      status.textContent = '';
    } catch (e) {
      status.textContent = `Could not use that picture: ${(e as Error).message}`;
    }
  };
  draw(value);
  box.append(thumb, none, pick, clear, status, file);
  return box;
}

function control(s: SettingDef, value: unknown, onChange: OnChange): HTMLElement {
  switch (s.type) {
    case 'bool': {
      const i = h('input');
      i.type = 'checkbox';
      i.className = 'switch';
      i.checked = value as boolean;
      i.onchange = () => onChange(s.key, i.checked);
      return i;
    }
    case 'number': {
      const wrap = h('span', 'num');
      const i = h('input');
      i.type = 'number';
      if (s.min != null) i.min = String(s.min);
      if (s.max != null) i.max = String(s.max);
      i.step = String(s.step ?? 1);
      i.value = String(value);
      i.oninput = () => {
        const n = parseFloat(i.value);
        if (Number.isFinite(n)) onChange(s.key, n);
      };
      wrap.append(i);
      if (s.min != null && s.max != null && s.max - s.min <= 400) {
        const r = h('input');
        r.type = 'range';
        r.min = String(s.min);
        r.max = String(s.max);
        r.step = String(s.step ?? 1);
        r.value = String(value);
        r.oninput = () => {
          i.value = r.value;
          onChange(s.key, parseFloat(r.value));
        };
        i.addEventListener('input', () => (r.value = i.value));
        wrap.prepend(r);
      }
      wrap.append(h('span', 'unit', s.unit ?? ''));
      return wrap;
    }
    case 'color': {
      const wrap = h('span', 'color');
      const t = h('input');
      t.value = String(value);
      t.size = 8;
      const c = colourInput(String(value), (hex) => {
        t.value = hex;
        onChange(s.key, hex);
      });
      t.onchange = () => {
        const v = normHex(t.value);
        if (!v) return;
        c.setValue(v);
        onChange(s.key, v);
      };
      wrap.append(c, t);
      return wrap;
    }
    case 'select': {
      const sel = h('select');
      for (const [v, l] of s.options) {
        const o = h('option', '', l);
        o.value = v;
        sel.append(o);
      }
      sel.value = String(value);
      sel.onchange = () => onChange(s.key, sel.value);
      return sel;
    }
    case 'image':
      return imageControl(s.key, String(value ?? ''), onChange);
    case 'text': {
      const list = s.choices ? CHOICES[s.choices]?.() : undefined;
      if (list) {
        const sel = h('select');
        const v = String(value ?? '');
        const opts: [string, string][] = [['', list.length ? 'Choose…' : s.placeholder || 'None available'], ...list];
        if (v && !list.some((o) => o[0] === v)) opts.push([v, `${v} (not available now)`]);
        for (const [k, l] of opts) {
          const o = h('option', '', l);
          o.value = k;
          sel.append(o);
        }
        sel.value = v;
        sel.onchange = () => onChange(s.key, sel.value);
        return sel;
      }
      const i = s.multiline ? h('textarea') : h('input');
      i.value = String(value ?? '');
      if (s.placeholder) i.placeholder = s.placeholder;
      i.oninput = () => onChange(s.key, i.value);
      return i;
    }
    case 'columns':
      return columnsControl(s, value as ColumnSetting[], onChange);
  }
}

/**
 * One setting: label (with help underneath), its control, and a reset button while it
 * differs from the default.
 */
export function field(s: SettingDef, values: Values, onChange: OnChange): HTMLElement {
  const wide = s.type === 'columns' || (s.type === 'text' && !!s.multiline);
  // Columns hold several controls, so they must not be wrapped in a <label>.
  const row = h(wide ? 'div' : 'label', `field type-${s.type}${wide ? ' wide' : ''}`);
  row.dataset.key = s.key;
  const build = () => {
    const lab = h('span', 'field-label');
    const name = h('span', 'field-name', s.label);
    if (s.lmu) name.append(lmuBadge());
    name.append(...newBadge(s.since, 'This setting'));
    lab.append(name);
    if (s.help) lab.append(h('small', 'help', s.help));
    const reset = h('button', 'reset', '↺');
    reset.title = 'Back to the default';
    reset.hidden = same(values[s.key], s.default);
    reset.onclick = (e) => {
      e.preventDefault();
      values[s.key] = structuredClone(s.default);
      onChange(s.key, values[s.key]);
      build();
    };
    const ctl = control(s, values[s.key], (k, v) => {
      values[k] = v;
      reset.hidden = same(v, s.default);
      onChange(k, v);
    });
    const end = h('span', 'field-end');
    end.append(reset);
    if (wide) row.replaceChildren(lab, ctl, end);
    else {
      end.prepend(ctl);
      row.replaceChildren(lab, end);
    }
  };
  build();
  return row;
}

/** Fields that depend on other settings: show them only while those make them apply. */
export function relevance(fields: [SettingDef, HTMLElement][], values: Values) {
  const apply = () => {
    for (const [s, el] of fields) {
      const on = !s.when || s.when(values);
      if (el.hidden === on) el.hidden = !on;
    }
  };
  apply();
  return apply;
}

/** A form with one fieldset per settings group. */
export function form(schema: SettingDef[], values: Values, onChange: OnChange): HTMLElement {
  const el = h('div', 'form');
  const groups = new Map<string, HTMLElement>();
  const fields: [SettingDef, HTMLElement][] = [];
  let update = () => {};
  const changed: OnChange = (k, v) => {
    onChange(k, v);
    update();
  };
  for (const s of schema) {
    const g = s.group ?? 'Options';
    let fs = groups.get(g);
    if (!fs) {
      fs = h('fieldset');
      fs.append(h('legend', '', g));
      groups.set(g, fs);
      el.append(fs);
    }
    const f = field(s, values, changed);
    fields.push([s, f]);
    fs.append(f);
  }
  update = relevance(fields, values);
  return el;
}
