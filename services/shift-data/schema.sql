-- Shared engine pull curves, for the best rpm to change gear. One row per car and rpm band: the
-- sum of the pull measured there by everyone who shared, and how many readings. No driver,
-- account, key, install id, IP address, session or track is stored.
CREATE TABLE IF NOT EXISTS pull (
  game TEXT NOT NULL,      -- 'iracing' or 'lmu'
  car TEXT NOT NULL,       -- the sim's car path (e.g. 'mx5 mx52016')
  bin INTEGER NOT NULL,    -- rpm / 100
  sum REAL NOT NULL,       -- sum of the pull readings (full-throttle acceleration x speed per rpm)
  n INTEGER NOT NULL,      -- readings
  day TEXT NOT NULL,       -- the date last added to (YYYY-MM-DD)
  PRIMARY KEY (game, car, bin)
);
