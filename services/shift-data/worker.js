// Apex Overlays shared engine pull curves (for the best rpm to change gear).
//
// POST /v1/pull   {"game":"iracing","car":"<car path>","bins":[[bin, sum, n], ...]}
//                 Apps send what they measured since they last sent: per rpm band (rpm / 100),
//                 the sum of the engine's pull read there (full-throttle acceleration times the
//                 gear's speed per rpm: the same for every gear and every driver of the car) and
//                 how many readings. Added to everyone's. Nothing about the sender is read or
//                 stored: no IP address, no headers, no identifiers.
// GET  /v1/pull?game=iracing&car=<car path>
//                 The car's curve: [[bin, mean, n], ...], for apps to work out where to change
//                 gear with their own gearing.

const GAMES = new Set(['iracing', 'lmu']);
const MAX_BINS = 250;
// One upload counts for at most this many readings per band, so no one sender swamps a car.
const MAX_N = 600;
// Each band keeps at most this many readings: older ones weigh less as new ones arrive.
const KEEP_N = 20000;

const json = (body, status = 200, cache = 'public, max-age=1800') =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json', 'cache-control': status === 200 ? cache : 'no-store' } });

const carOk = (c) => typeof c === 'string' && /^[A-Za-z0-9 _.\-]{1,80}$/.test(c);

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname !== '/v1/pull') return json({ error: 'not found' }, 404);

    if (request.method === 'GET') {
      const game = url.searchParams.get('game') ?? '';
      const car = url.searchParams.get('car') ?? '';
      if (!GAMES.has(game) || !carOk(car)) return json({ error: 'game and car wanted' }, 400);
      const { results } = await env.DB.prepare('SELECT bin, sum, n FROM pull WHERE game = ? AND car = ? ORDER BY bin').bind(game, car.toLowerCase()).all();
      return json({ bins: results.map((r) => [r.bin, Math.round((r.sum / r.n) * 1e5) / 1e5, r.n]) });
    }

    if (request.method === 'POST') {
      const text = await request.text();
      if (text.length > 16384) return json({ error: 'too large' }, 413);
      let body;
      try {
        body = JSON.parse(text);
      } catch {
        return json({ error: 'not JSON' }, 400);
      }
      if (!GAMES.has(body?.game) || !carOk(body.car) || !Array.isArray(body.bins) || body.bins.length > MAX_BINS) return json({ error: 'bad request' }, 400);
      const car = body.car.toLowerCase();
      const day = new Date().toISOString().slice(0, 10);
      const rows = [];
      for (const b of body.bins) {
        if (!Array.isArray(b) || b.length !== 3) continue;
        const [bin, sum, n] = b;
        if (!Number.isInteger(bin) || bin < 5 || bin > 250) continue;
        if (!Number.isInteger(n) || n < 1) continue;
        const k = Math.min(n, MAX_N);
        const mean = sum / n;
        // A plausible pull: a car's full-throttle acceleration (under 40 m/s²) times its speed
        // per rpm (under 0.05).
        if (typeof sum !== 'number' || !Number.isFinite(mean) || mean < 0 || mean > 2) continue;
        rows.push([bin, mean * k, k]);
      }
      const statements = rows.map(([bin, sum, n]) =>
        env.DB.prepare(
          `INSERT INTO pull (game, car, bin, sum, n, day) VALUES (?, ?, ?, ?, ?, ?)
           ON CONFLICT (game, car, bin) DO UPDATE SET
             sum = CASE WHEN n + excluded.n > ${KEEP_N} THEN sum * ${KEEP_N - MAX_N}.0 / n + excluded.sum ELSE sum + excluded.sum END,
             n = CASE WHEN n + excluded.n > ${KEEP_N} THEN ${KEEP_N - MAX_N} + excluded.n ELSE n + excluded.n END,
             day = excluded.day`,
        ).bind(body.game, car, bin, sum, n, day),
      );
      if (statements.length) await env.DB.batch(statements);
      return json({ kept: rows.length }, 200, 'no-store');
    }

    return json({ error: 'method not allowed' }, 405);
  },
};
