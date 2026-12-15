# Shared engine pull curves (best rpm to change gear)

A small Cloudflare Worker with a D1 database. Apex Overlays learns, for the car you drive, how
hard the engine pulls at each rpm: at full throttle on the straights, the acceleration times the
gear's speed per rpm, which is the same in every gear and for every driver of the car (gearing
and set-up aside). With sharing on (Settings → General → Shift points), what it measured is
added to everyone's for that car; every app downloads the car's curve and works out where to
change up with its own gear ratios, so the shift lights know the best point in a car you have
not driven much yet. Your own laps take over once they say it directly.

Privacy: only the car (the sim's car path) and the curve's numbers are sent: no name, customer
id, licence key, install id, IP address, session or track. The date a band was last added to is
kept.

## Deploy (once)

    npm install -g wrangler
    wrangler login
    wrangler d1 create apex-shift-data          # put the printed database_id in wrangler.toml
    wrangler d1 execute apex-shift-data --remote --file=schema.sql
    wrangler deploy

The app expects it at `https://apex-shift-data.<account>.workers.dev` (see `SERVICE` in
`crates/core/src/shiftshare.rs`).
