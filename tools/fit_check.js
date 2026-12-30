// Fit check: every overlay, in each design (Classic, Modern, Professional), at its default window
// size against the built-in race simulator. Fails when text is cut off: content running past the
// window's edge, or clipped inside a box without an ellipsis. Text shortened with an ellipsis
// (long names) is listed but does not fail.
//
//   cargo build -p apex-overlays-server && (cd ui && npm run build)
//   node tools/fit_check.js                      (all overlays; or: node tools/fit_check.js laptimes,fuel)
//   SHOTS=dir node tools/fit_check.js            (also saves a screenshot of each)
//   W_laptimes=340 node tools/fit_check.js laptimes  (another window size)
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');
const { spawn } = require('child_process');

const ROOT = path.join(__dirname, '..');
const PORT = +(process.env.PORT || 8399);
const B = `http://127.0.0.1:${PORT}`;
const DESIGNS = ['classic', 'modern', 'pro'];
// Not panels of text: full-screen art, the shift lights' LEDs, the radar and the track map.
const SKIP = new Set(['garageCover', 'shiftlights', 'radar', 'trackmap', 'spotter', 'startLights']);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Each overlay's kind and default window size, from its source. */
function overlays() {
  const dir = path.join(ROOT, 'ui', 'src', 'overlays');
  const out = [];
  for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.ts'))) {
    const src = fs.readFileSync(path.join(dir, f), 'utf8');
    const kind = src.match(/^\s+kind: '([a-zA-Z0-9]+)'/m)?.[1];
    const size = src.match(/size: \[(\d+), (\d+)\]/);
    // W_<kind> / H_<kind>: another window size to try.
    if (kind && size && !SKIP.has(kind)) out.push({ kind, width: +(process.env['W_' + kind] || size[1]), height: +(process.env['H_' + kind] || size[2]) });
  }
  return out.sort((a, b) => a.kind.localeCompare(b.kind));
}

/** In the page: what is cut off. */
function inspect() {
  const W = innerWidth;
  const H = innerHeight;
  const spill = [];
  const clipped = [];
  const truncated = [];
  const name = (e) => `${e.tagName.toLowerCase()}${e.className && typeof e.className === 'string' ? '.' + e.className.trim().split(/\s+/).join('.') : ''}`;
  const label = (e) => (e.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 40);
  for (const e of document.querySelectorAll('body *')) {
    const cs = getComputedStyle(e);
    if (cs.display === 'none' || cs.visibility === 'hidden' || +cs.opacity === 0) continue;
    if (e.closest('[hidden], .edit, .edit-frame')) continue;
    const r = e.getBoundingClientRect();
    if (!r.width || !r.height) continue;
    // Text of its own (not only in children).
    const own = [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
    if (own) {
      // The nearest box that clips it (the window itself when none does).
      let p = e.parentElement;
      let box = { left: 0, top: 0, right: W, bottom: H };
      let by = 'the window';
      while (p && p !== document.body) {
        const ps = getComputedStyle(p);
        if (ps.overflowX !== 'visible' || ps.overflowY !== 'visible') {
          const pr = p.getBoundingClientRect();
          box = { left: Math.max(0, pr.left), top: Math.max(0, pr.top), right: Math.min(W, pr.right), bottom: Math.min(H, pr.bottom) };
          by = name(p);
          break;
        }
        p = p.parentElement;
      }
      // Shortened with an ellipsis on purpose: listed below instead.
      const shortened = cs.textOverflow === 'ellipsis' && (cs.overflowX === 'hidden' || cs.overflowX === 'clip');
      // Up and down, a font's own spacing above and below its letters (a fifth of the text's
      // height) may overhang without cutting anything.
      const slack = Math.max(1, r.height * 0.2);
      if (!shortened && (r.right > box.right + 1 || r.left < box.left - 1 || r.bottom > box.bottom + slack)) {
        spill.push(`${name(e)} "${label(e)}" at ${Math.round(r.left)}–${Math.round(r.right)} × ${Math.round(r.top)}–${Math.round(r.bottom)}, cut by ${by} (${Math.round(box.left)}–${Math.round(box.right)} × ${Math.round(box.top)}–${Math.round(box.bottom)})`);
      }
    }
    if ((cs.overflowX === 'hidden' || cs.overflowX === 'clip') && e.scrollWidth > e.clientWidth + 1 && e.textContent.trim()) {
      if (cs.textOverflow === 'ellipsis') truncated.push(`${name(e)} "${label(e)}"`);
      else if (own || e.children.length < 4) clipped.push(`${name(e)} "${label(e)}" needs ${e.scrollWidth}px, has ${e.clientWidth}px`);
    }
  }
  return { spill, clipped, truncated };
}

(async () => {
  const only = process.argv[2] ? new Set(process.argv[2].split(',')) : null;
  const list = overlays().filter((o) => !only || only.has(o.kind));
  const dd = fs.mkdtempSync(path.join(require('os').tmpdir(), 'apex-fit-'));
  const srv = spawn(path.join(ROOT, 'target', 'debug', 'apex-overlays-server'), ['--mock', '--port', String(PORT), '--data-dir', dd, '--ui-dir', path.join(ROOT, 'ui', 'dist')], { stdio: 'ignore' });
  let failed = 0;
  try {
    await sleep(3000);
    const base = await (await fetch(`${B}/api/config`)).json();
    base.overlays = list.map((o, i) => ({ id: `o${i}`, kind: o.kind, name: '', enabled: true, x: 0, y: 0, width: o.width, height: o.height, settings: {} }));
    // The simulated race runs a while first, so the overlays have laps, gaps and stints to show.
    await fetch(`${B}/api/config`, { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify(base) });
    await sleep(+(process.env.WARMUP || 30) * 1000);
    const b = await chromium.launch();
    for (const design of DESIGNS) {
      const cfg = await (await fetch(`${B}/api/config`)).json();
      cfg.theme = { ...(cfg.theme || {}), design };
      await fetch(`${B}/api/config`, { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify(cfg) });
      await sleep(500);
      for (const [i, o] of list.entries()) {
        const p = await b.newPage({ viewport: { width: o.width, height: o.height } });
        // Live, as on screen (preview turns off fitting the width to the content).
        await p.goto(`${B}/o/o${i}`);
        await sleep(2500);
        // Overlays that fit their window to their content (Auto height / width): the window
        // made the size they ask for, as the app does.
        // Measured again until it settles (rows can appear once the window has grown).
        for (let n = 0; n < 4; n++) {
          const fit = await p.evaluate(() => {
            const panel = document.querySelector('.panel');
            if (!panel) return null;
            const r = panel.getBoundingClientRect();
            return { h: panel.classList.contains('auto-height') ? Math.ceil(r.top + panel.scrollHeight + 2) : 0, w: panel.classList.contains('auto-width') ? Math.ceil(r.left + panel.scrollWidth + 2) : 0 };
          });
          if (!fit || (!fit.h && !fit.w)) break;
          const now = p.viewportSize();
          const want = { width: fit.w || o.width, height: fit.h || o.height };
          if (Math.abs(want.width - now.width) <= 1 && Math.abs(want.height - now.height) <= 1) break;
          await p.setViewportSize(want);
          await sleep(700);
        }
        const r = await p.evaluate(inspect);
        if (process.env.SHOTS) {
          fs.mkdirSync(process.env.SHOTS, { recursive: true });
          await p.screenshot({ path: path.join(process.env.SHOTS, `${o.kind}-${design}.png`) });
        }
        await p.close();
        const bad = r.spill.length + r.clipped.length;
        failed += bad ? 1 : 0;
        console.log(`${bad ? 'FAIL' : 'ok  '} ${o.kind} (${design}, ${o.width}×${o.height})`);
        for (const x of r.spill) console.log(`       cut off: ${x}`);
        for (const x of r.clipped) console.log(`       clipped: ${x}`);
        if (process.env.VERBOSE) for (const x of r.truncated) console.log(`       shortened: ${x}`);
      }
    }
    await b.close();
  } finally {
    srv.kill();
  }
  console.log(failed ? `\n${failed} overlay/design combinations cut text off` : '\nNothing cut off');
  process.exit(failed ? 1 : 0);
})();
