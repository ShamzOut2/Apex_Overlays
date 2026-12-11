// Reads the Apex Evo dash kit (data/simhub/evo-kit: the design's HTML for each size and
// variant) and writes what the SimHub dashboard is built from: full-page picture layers at 2x
// (the background with nothing live on it, and each lit part on its own) and where every live
// part is (layout.json). tools/evo/slice.py then cuts the layers into the dashboard's pictures.
//
//   node tools/evo/extract.js            (needs Playwright's Chromium)

const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..', 'data', 'simhub');
const KIT = path.join(ROOT, 'evo-kit');
const OUT = path.join(__dirname, '..', '..', 'target', 'evo-layers');
const SIZES = [
  [1280, 400],
  [800, 480],
  [854, 480],
];
const VARIANTS = ['a-timing', 'b-car'];

// In the page: find the parts and say where they are (page px).
// In the page: the speed in the middle of the screen (the gear box moved along beside it), so
// the mode and map above line up with it.
// In the page: text a touch bigger (the speed and gear are big enough), the fuel gauge bigger, the
// hazards' inner triangle in the middle of the outer one.
function tweak() {
  const K = 1.1;
  // (Found first: restyling an element rewrites its colours as rgb().)
  const fill = [...document.querySelectorAll('body *')].find((e) => /linear-gradient\((0deg|90deg),\s*#FFB21E/i.test(e.getAttribute('style') || ''));
  fill.classList.add('fuelfill');
  fill.dataset.vertical = /\(0deg/.test(fill.getAttribute('style')) ? '1' : '';
  const els = [...document.querySelectorAll('body *')].filter((e) => !(e instanceof SVGElement));
  const sizes = els.map((e) => parseFloat(getComputedStyle(e).fontSize));
  els.forEach((e, i) => {
    if (sizes[i] < 40) e.style.fontSize = sizes[i] * K + 'px';
  });
  document.querySelectorAll('svg text').forEach((t) => {
    const f = parseFloat(t.getAttribute('font-size'));
    if (f) t.setAttribute('font-size', f * K);
  });
  document.querySelectorAll('.tell path').forEach((p) => {
    if (p.getAttribute('d') === 'M16 9.5 23 19H9Z') p.setAttribute('d', 'M16 8.3 23 17.8H9Z');
  });
  const track = fill.parentElement;
  if (fill.dataset.vertical === '1') {
    track.style.width = '20px';
    track.style.borderRadius = '10px';
    track.style.height = parseFloat(track.style.height) + 2 + 'px';
    fill.style.borderRadius = '10px';
  } else {
    track.style.height = '12px';
    track.style.borderRadius = '6px';
    fill.style.borderRadius = '6px';
  }
}

function recenter() {
  const all = [...document.querySelectorAll('body *')];
  const speed = all.find((e) => e.children.length === 0 && e.textContent.trim() === '214');
  const col = speed.parentElement;
  const row = col.parentElement;
  const q = col.getBoundingClientRect();
  const dx = window.innerWidth / 2 - (q.x + q.width / 2);
  row.style.transform = `translateX(${Math.round(dx)}px)`;
}

function probe() {
  const R = (e) => {
    const q = e.getBoundingClientRect();
    return [q.x, q.y, q.width, q.height].map((v) => Math.round(v * 100) / 100);
  };
  const text = (e) => e.textContent.trim();
  const out = {};
  const top = document.querySelector('svg');
  const kids = (sel) => [...top.querySelectorAll(':scope > ' + sel)];
  out.pills = kids('rect').map(R);
  const paths = kids('path');
  out.band = { track: R(paths[0]), red: R(paths[1]) };
  out.scale = kids('text').map((e) => ({ r: R(e), size: +e.getAttribute('font-size') }));
  out.dots = kids('circle').map((e) => ({ r: R(e), big: +e.getAttribute('r') >= 2 }));
  const arrows = [...document.querySelectorAll('svg[viewBox="0 0 60 44"]')];
  out.indicators = arrows.map((e) => R(e.parentElement.getBoundingClientRect().width ? e : e));
  // Centre.
  const all = [...document.querySelectorAll('body *')];
  const leaf = (t) => all.find((e) => e.children.length === 0 && text(e) === t);
  const pill = leaf('CORSA');
  out.mode = { r: R(pill), size: parseFloat(getComputedStyle(pill).fontSize) };
  const map = all.find((e) => e.children.length === 0 && /^map/i.test(text(e)));
  out.map = { r: R(map), size: parseFloat(getComputedStyle(map).fontSize) };
  const speed = leaf('214');
  out.speed = { r: R(speed), size: parseFloat(getComputedStyle(speed).fontSize) };
  const unit = all.find((e) => e.children.length === 0 && /^km\/h$/i.test(text(e)));
  out.speedUnit = { r: R(unit), size: parseFloat(getComputedStyle(unit).fontSize) };
  const gear = all.find((e) => e.children.length === 0 && text(e) === '5' && parseFloat(getComputedStyle(e).fontSize) > 40);
  out.gear = { r: R(gear), size: parseFloat(getComputedStyle(gear).fontSize), box: R(gear.parentElement) };
  const chev = [...document.querySelectorAll('svg')].find((s) => s.innerHTML.includes('M2 10 9 3l7 7'));
  out.chevron = R(chev);
  // Boost gauge: the arc's centre and radius on the page, and its texts.
  const g = document.querySelector('svg[viewBox="0 0 170 150"]');
  const m = g.getScreenCTM();
  const pt = (x, y) => [m.a * x + m.c * y + m.e, m.b * x + m.d * y + m.f];
  const k = Math.hypot(m.a, m.b);
  const gt = [...g.querySelectorAll('text')];
  out.boost = {
    centre: pt(85, 88.06),
    radius: 66 * k,
    stroke: 11 * k,
    scale: k,
    value: { r: R(gt[0]), size: 36 * k },
    min: { r: R(gt[2]), size: 10 * k },
    max: { r: R(gt[3]), size: 10 * k },
  };
  // Engine readouts.
  out.eng = [...document.querySelectorAll('.eng')].map((e) => {
    const ev = e.querySelector('.ev');
    const i = ev.querySelector('i');
    return { value: R(ev), unit: R(i), size: parseFloat(getComputedStyle(ev).fontSize), unitSize: parseFloat(getComputedStyle(i).fontSize), bar: R(e.querySelector('.eb')) };
  });
  // Car and tyres.
  const car = document.querySelector('svg[viewBox="0 0 300 190"]');
  const cm = car.getScreenCTM();
  const ck = Math.hypot(cm.a, cm.b);
  out.car = {
    r: R(car),
    tyres: [...car.querySelectorAll(':scope > rect')].map(R),
    radius: 5 * ck,
    texts: [...car.querySelectorAll('text')].map((e) => ({ r: R(e), anchor: e.getAttribute('text-anchor'), size: +e.getAttribute('font-size') * ck, weight: +e.getAttribute('font-weight') })),
  };
  // Fuel.
  const fill = document.querySelector('.fuelfill');
  const litres = leaf('41.6') || all.find((e) => e.firstChild && e.firstChild.nodeType === 3 && e.firstChild.textContent.trim() === '41.6');
  const laps = all.find((e) => e.children.length === 0 && /9\.4\s*laps/i.test(text(e)));
  out.fuel = {
    vertical: fill.dataset.vertical === '1',
    track: R(fill.parentElement),
    litres: { r: R(litres), size: parseFloat(getComputedStyle(litres).fontSize) },
    laps: { r: R(laps), size: parseFloat(getComputedStyle(laps).fontSize) },
  };
  const unitL = litres.querySelector && litres.querySelector('i');
  if (unitL) out.fuel.unit = { r: R(unitL), size: parseFloat(getComputedStyle(unitL).fontSize) };
  out.tells = [...document.querySelectorAll('.tell')].map(R);
  // Chips: box, label, value and the small part after it ("/2").
  out.chips = [...document.querySelectorAll('.chip')].map((c) => {
    const l = c.querySelector('.lbl');
    const v = c.querySelector('.v');
    const s = v.querySelector('span');
    const svg = c.querySelector('svg');
    return {
      label: text(l),
      r: R(c),
      lbl: { r: R(l), size: parseFloat(getComputedStyle(l).fontSize) },
      v: { r: R(v), size: parseFloat(getComputedStyle(v).fontSize) },
      small: s ? { r: R(s), size: parseFloat(getComputedStyle(s).fontSize) } : null,
      zones: svg ? [...svg.querySelectorAll('rect')].slice(1).map(R) : null,
    };
  });
  return out;
}

// In the page: take the live parts off, leaving the background.
function background() {
  const top = document.querySelector('svg');
  const kids = (sel) => [...top.querySelectorAll(':scope > ' + sel)];
  kids('rect').forEach((e) => {
    e.setAttribute('fill', '#1C1E24');
    e.removeAttribute('filter');
  });
  const paths = kids('path');
  // The empty band, all the way (the redline zone is lit live, for each car).
  paths[0].setAttribute('d', paths[0].getAttribute('d') + ' ' + paths[1].getAttribute('d'));
  paths.slice(1).forEach((e) => e.setAttribute('visibility', 'hidden'));
  kids('text').forEach((e) => e.setAttribute('visibility', 'hidden'));
  kids('circle').forEach((e) => e.setAttribute('fill', '#3A3E48'));
  kids('line').forEach((e) => e.setAttribute('visibility', 'hidden'));
  document.querySelectorAll('svg[viewBox="0 0 60 44"]').forEach((s) => {
    s.style.filter = 'none';
    s.querySelector('path').setAttribute('fill', '#1E2026');
  });
  const all = [...document.querySelectorAll('body *')];
  const hide = (e) => e && (e.style.visibility = 'hidden');
  const leaf = (t) => all.find((e) => e.children.length === 0 && e.textContent.trim() === t);
  hide(leaf('CORSA'));
  hide(all.find((e) => e.children.length === 0 && /^map/i.test(e.textContent.trim())));
  hide(leaf('214'));
  hide(all.find((e) => e.children.length === 0 && /^km\/h$/i.test(e.textContent.trim())));
  hide(all.find((e) => e.children.length === 0 && e.textContent.trim() === '5' && parseFloat(getComputedStyle(e).fontSize) > 40));
  hide([...document.querySelectorAll('svg')].find((s) => s.innerHTML.includes('M2 10 9 3l7 7')));
  const g = document.querySelector('svg[viewBox="0 0 170 150"]');
  g.querySelectorAll('path')[1].setAttribute('visibility', 'hidden');
  const gt = g.querySelectorAll('text');
  [0, 2, 3].forEach((i) => gt[i].setAttribute('visibility', 'hidden'));
  document.querySelectorAll('.eng').forEach((e) => {
    hide(e.querySelector('.ev'));
    hide(e.querySelector('.eb > div'));
  });
  const car = document.querySelector('svg[viewBox="0 0 300 190"]');
  [...car.querySelectorAll('rect, text, path')].forEach((e) => e.setAttribute('visibility', 'hidden'));
  const fill = document.querySelector('.fuelfill');
  hide(fill);
  const litres = leaf('41.6') || all.find((e) => e.firstChild && e.firstChild.nodeType === 3 && e.firstChild.textContent.trim() === '41.6');
  hide(litres);
  hide(all.find((e) => e.children.length === 0 && /9\.4\s*laps/i.test(e.textContent.trim())));
  document.querySelectorAll('.tell').forEach((t) => {
    t.style.color = '#2E313A';
    t.style.filter = 'none';
  });
  document.querySelectorAll('.chip').forEach((c) => {
    const label = c.querySelector('.lbl').textContent.trim().toLowerCase();
    hide(c.querySelector('.v'));
    // The delta chip changes colour with the delta: drawn live.
    if (label === 'delta') {
      c.style.background = 'transparent';
      c.style.borderColor = 'transparent';
      hide(c.querySelector('.lbl'));
    }
    const svg = c.querySelector('svg');
    if (svg) [...svg.querySelectorAll('rect')].slice(1).forEach((r) => r.setAttribute('visibility', 'hidden'));
  });
}

// In the page: show only `which`, lit, on a clear page.
function only(which) {
  const st = document.createElement('style');
  st.textContent = 'body{background:transparent!important} body:after{display:none!important} body *{visibility:hidden!important} .vis,.vis *{visibility:visible!important}';
  document.head.append(st);
  const show = (e) => e.classList.add('vis');
  const top = document.querySelector('svg');
  const kids = (sel) => [...top.querySelectorAll(':scope > ' + sel)];
  const paths = kids('path');
  const both = paths[0].getAttribute('d') + ' ' + paths[1].getAttribute('d');
  const all = [...document.querySelectorAll('body *')];
  if (which === 'band_lit') {
    paths[2].setAttribute('d', both);
    show(paths[2]);
  } else if (which === 'band_red') {
    paths[0].setAttribute('d', both);
    paths[0].setAttribute('fill', '#2A1013');
    show(paths[0]);
  } else if (which === 'dots_lit') {
    kids('circle').forEach((e) => {
      e.setAttribute('fill', '#F4F1EA');
      show(e);
    });
  } else if (which === 'pills') {
    const col = ['#2EE07F', '#2EE07F', '#2EE07F', '#2EE07F', '#FFB21E', '#FFB21E', '#FFB21E', '#FFB21E', '#FF3D3D', '#FF3D3D', '#FF3D3D'];
    kids('rect').forEach((e, i) => {
      e.setAttribute('fill', col[i]);
      e.setAttribute('filter', 'url(#lg)');
      show(e);
    });
  } else if (which === 'pills_blue') {
    kids('rect').forEach((e) => {
      e.setAttribute('fill', '#4FB3FF');
      e.setAttribute('filter', 'url(#lg)');
      show(e);
    });
  } else if (which === 'indicators') {
    document.querySelectorAll('svg[viewBox="0 0 60 44"]').forEach((s) => {
      s.style.filter = 'drop-shadow(0 0 14px #2EE07F)';
      s.querySelector('path').setAttribute('fill', '#2EE07F');
      show(s);
    });
  } else if (which === 'boost') {
    const g = document.querySelector('svg[viewBox="0 0 170 150"]');
    const p = g.querySelectorAll('path');
    p[1].setAttribute('d', p[0].getAttribute('d'));
    show(p[1]);
  } else if (which === 'fuel') {
    const fill = document.querySelector('.fuelfill');
    if (fill.dataset.vertical === '1') fill.style.height = '100%';
    else fill.style.width = '100%';
    show(fill);
  } else if (which === 'tells') {
    const col = ['#2EE07F', '#4FB3FF', '#FF3D3D', '#FF3D3D', '#F4F1EA', '#FFB21E', '#FFB21E', '#FFB21E', '#4FB3FF', '#B53DFF'];
    document.querySelectorAll('.tell').forEach((t, i) => {
      t.style.color = col[i];
      t.style.filter = `drop-shadow(0 0 6px ${col[i]}aa)`;
      show(t);
    });
  } else if (which === 'car') {
    const car = document.querySelector('svg[viewBox="0 0 300 190"]');
    car.querySelectorAll('path').forEach(show);
  } else if (which === 'chevron') {
    show([...document.querySelectorAll('svg')].find((s) => s.innerHTML.includes('M2 10 9 3l7 7')));
  }
}

const LAYERS = ['band_lit', 'band_red', 'dots_lit', 'pills', 'pills_blue', 'indicators', 'boost', 'fuel', 'tells', 'car', 'chevron'];

(async () => {
  const b = await chromium.launch();
  const layout = {};
  for (const [w, h] of SIZES) {
    const size = `${w}x${h}`;
    layout[size] = {};
    fs.mkdirSync(path.join(OUT, size), { recursive: true });
    for (const v of VARIANTS) {
      const file = path.join(KIT, size, 'source', `${v}.html`);
      const page = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: 2 });
      const load = async () => {
        await page.goto('file://' + file);
        await page.evaluate(() => document.fonts.ready);
        await page.evaluate(tweak);
        await page.evaluate(recenter);
      };
      await load();
      layout[size][v] = await page.evaluate(probe);
      await page.evaluate(background);
      await page.screenshot({ path: path.join(OUT, size, `bg_${v}.png`) });
      // The lit parts are the same in both variants: from the first.
      if (v === 'a-timing') {
        for (const l of LAYERS) {
          await load();
          await page.evaluate(only, l);
          await page.screenshot({ path: path.join(OUT, size, `${l}.png`), omitBackground: true });
        }
      }
      await page.close();
    }
  }
  fs.writeFileSync(path.join(OUT, 'layout.json'), JSON.stringify(layout));
  await b.close();
  console.log('layers in', OUT);
})();
