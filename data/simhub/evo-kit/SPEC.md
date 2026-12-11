# Apex Evo Dash — Assetto Corsa EVO road-car cluster (1280×400)

Two variants share everything except the bottom centre and bottom right.

| Variant | Bottom centre | Bottom right | Reference |
|---|---|---|---|
| A timing | Lap / Delta / Best | TC, ABS, BB, Pos, Lap | `apex-evo-dash-a-timing.png` |
| B car | Eng brake, Diff P/C, Battery, Air | TC, ABS, ESC, BB, Damage | `apex-evo-dash-b-car.png` |

Feel: a modern sports-car instrument cluster. Warm-white light numerals, a curved rev band, telltales and indicators.

## Data source

AC EVO shared memory: `Local\acevo_pmf_physics`, `_graphics`, `_static`. Most fields live on the **graphics** page (`SPageFileGraphicEvo`).

Use SimHub's normalised property where one exists. Otherwise read the raw field via SimHub's AC EVO raw data (`GameRawData.*`). Verify names in *Available properties*.

---

## Layout

### Turn indicators — top corners
- Left arrow at x 26, y 22. Right arrow mirrored at right 26. Each 66×48.
- On: green `#2EE07F` with 14 px glow. Off: `#1E2026`.
- Blink at 1.5 Hz while active.
- Raw: `instrumentation.direction_light_left`, `instrumentation.direction_light_right`.
- Hazards: `instrumentation.warning_lights`. Both arrows blink and the hazard telltale lights red.

### Shift lights — centre top, y 8
- 11 pills, 18×7, radius 3.5, pitch 26.
- Colours: 4 green, 4 amber, 3 red. Unlit `#1C1E24`. Glow when lit.
- Lit count from `rpm_percent` between car-specific start and shift points.
- When `is_change_up_rpm` = true, all flash.

### Curved rev band — x ~100–1180, y ~20–120
- An arc of a circle: centre (640, 3032), outer radius 3000, half-angle `asin(540/3000)`.
- Thickness tapers from 10 px at 0 rpm to 32 px at max (`t = 10 + 22·f`).
- Empty track `#17191F`. Redline zone (≥ 7,600 of 9,000 in the sample) `#2A1013`.
- Lit band: gradient along x — grey 35% → warm white `#F4F1EA` (45–66%) → amber (74%) → red (86%+). Revealed up to `rpm / max`.
- Leading edge: 3 px white line with glow, plus a soft white glow over the last 5%.
- Scale: dots above the band (2 px at each 1000, 1 px every 200). Lit dots warm white, unlit `#3A3E48`.
  - Numbers 0–9 below the band, 13 px Medium. Past redline red; passed numbers white; others grey.
- Max and redline come from the car (`CarSettings_MaxRPM`, redline). `is_rpm_limiter_on` can pulse the band red.
- Raw: `rpm`, `rpm_percent`, `is_rpm_limiter_on`, `is_change_up_rpm`, `is_change_down_rpm`.

### Centre
- **Drive mode pill**: `CORSA` purple pill. Raw: `electronics.active_performance_mode`; map the value to a label. Next to it, `MAP 1` from `electronics.engine_map_level`.
- **Speed**: 118 px Light, `km/h` label. Raw: `display_speed_kmh` or `display_speed_mph`.
- **Gear**: 84×104 box, radius 12, border `#3A3E48`, 72 px SemiBold.
  - Green up-chevron above the number when `is_change_up_rpm`. Show a down-chevron variant for `is_change_down_rpm`.
  - Raw: `gear_int` (0 = N, −1 = R).
  - No "of N" label.

### Left: engine
- **Boost gauge** (170×150): 270° arc, r 66, stroke 11, gradient blue → purple.
  - Value `1.42` 36 px, label `BAR BOOST`. Min `0` and max `2.0` labels sit inside the arc ends.
  - Raw: `turbo_boost` (bar), `turbo_boost_perc`, `max_turbo_boost`.
  - Hide or grey it out for non-turbo cars (`max_turbo_boost` = 0).
- **Four readouts** (200 px wide): label left, value right, 4 px bar under.

| Readout | Raw field | Colour rule |
|---|---|---|
| Oil temp | `oil_temperature_c` | white; amber > 115; red > 125 |
| Water temp | `water_temperature_c`, bar = `water_temperature_percent` | white; amber > 100; red > 108 |
| Oil pressure | `oil_pressure_bar` | white; red < 1.0 |
| Exhaust | `exhaust_temperature_c` | amber shown as hot example; tune thresholds per car |

### Right: tyres and fuel
- **Car**, top view, 300×190 SVG.
  - Smooth sports-car outline: body gradient `#101116 → #1C1E25 → #101116`, stroke `#4A4F5A`.
  - Dark cabin, windscreen and rear glass, mirrors, rear wing line, nose highlight.
  - Copy the paths from `source/` (`car_d`, `cabin`).
- **Tyres**: 20×38 rects, radius 5, outside the body.
  - Fill colour by temp: < 70 blue, 70–92 green, 92–102 amber, > 102 red.
- **Labels** per corner, outside: temp 17 px (same colour), pressure 12 px (`psi`; offer a bar toggle), brake temp 10 px.
  - Raw per corner `tyre_lf/rf/lr/rr`: `tyre_temperature_c`, `tyre_pressure`, `brake_temperature_c`.
- **Fuel**: vertical bar 14×112 at the far right, gradient amber → green, plus a pump icon.
  - Litres 18 px. Under it, `9.4 laps`.
  - Raw: `fuel_liter_current_quantity`, `fuel_liter_current_quantity_percent`, `laps_possible_with_fuel`.

### Bottom left: telltales (10 icons, 40×32 each)
Unlit `#2E313A`. Lit uses the colour below plus a glow.

| Icon | Colour | Raw field |
|---|---|---|
| Low beam | green | `instrumentation.main_light_stage` ≥ 1 |
| High beam | blue | `main_light_stage` = 2. No dedicated high-beam field in the spec; check SimHub |
| Rain / rear fog light | red | `instrumentation.rain_lights` |
| Hazard | red | `instrumentation.warning_lights` |
| Wiper | white | `instrumentation.wiper_level` > 0 |
| TC | amber | `tc_active` (flicker while intervening) |
| ABS | amber | `abs_active` |
| ESC | amber | `esc_active` |
| PIT limiter | blue | `electronics.is_pitlimiter_on` |
| LC launch | purple | `launch_active` |

### Variant A: bottom centre and right
- Chips 46 px high, radius 8.
- **LAP**: `current_lap_time_ms`.
- **DELTA**: `delta_time_ms`. Green tint when negative, red tint when positive.
- **BEST**: `best_laptime_ms`, purple tint.
- **TC**: `electronics.tc_level` / `electronics.tc_cut_level`, shown as `3/2`. TC in amber.
- **ABS**: `electronics.abs_level`.
- **BB**: `electronics.brake_bias`, 1 decimal.
- **POS**: `current_pos` / `total_drivers`.
- **LAP**: `session_state.current_lap` / `total_lap`.

### Variant B: bottom centre and right
- **ENG BRAKE**: `electronics.ebb_level`.
- **DIFF P / C**: `electronics.diff_power_level` / `electronics.diff_coast_level`.
- **BATTERY**: `battery_voltage`, V, 1 decimal.
- **AIR**: `air_temperature_c`.
- **TC**: tc_level/tc_cut_level. **ABS**: abs_level.
- **ESC**: `electronics.esc_level`, `OFF` in grey when 0.
- **BB**: brake_bias.
- **DAMAGE**: mini car icon (26×30).
  - Front, rear, left and right zones are coloured from `car_damage.damage_front/rear/left/right`: green = none, amber = light, red = heavy.
  - Text shows the worst zone, or `OK` in green.

---

## Not in this design yet (fields exist)
- Flags: `flag`, `global_flag`.
- Hybrid: `kers_charge_perc`, `electronics.ers_deployment_map`.
- Pit speeding: `pitspeeding_delta`.
- Tyre normalised temps: `tyre_normalized_*`.

These are good candidates for extra screens.

## Sample values in the references
- 6,850 rpm of 9,000, redline 7,600. Gear 5, 214 km/h, CORSA, map 1.
- Boost 1.42 bar. Oil 108 °C, water 92 °C, oil pressure 4.6 bar, exhaust 712 °C.
- Tyres FL 84 / FR 88 / RL 91 / RR 96 °C. Fuel 41.6 L, 9.4 laps.
- Left indicator on, low beam on, TC active.
