# Apex Evo Dash kit — build brief for Claude

Add a new dashboard to the **Apex Overlays** project: an Assetto Corsa EVO road-car cluster.
The design is final. Match the references; do not restyle.

## Kit contents

```
CLAUDE.md          ← this file: read first
SPEC.md            ← every element: purpose, data field, colour rules, behaviour (written for the 1280×400 layout)
DESIGN-TOKENS.md   ← colours, fonts, shapes
1280x400/          ← wide layout (16:5)
800x480/           ← compact layout (5:3)
854x480/           ← compact layout (16:9)
  reference/*.png  ← target images, 1x and @2x
  source/*.html    ← exact HTML/CSS/SVG each image was rendered from (open in a browser at that size)
fonts/             ← Inter Display .otf
```

Each resolution has two variants:
- **a-timing**: lap, delta and best chips; position and lap chips.
- **b-car**: engine brake, diff, battery, air, ESC and damage chips instead.

## Ground truth

1. `reference/*.png` for looks.
2. `source/*.html` for exact positions, sizes and colours.
3. `SPEC.md` for data and behaviour.

## Build rules

- Use the project's existing stack, rendering approach, data layer and conventions. Read the repo first.
- Find how existing dashes or overlays register resolutions. Add this dash at exactly **1280×400, 800×480 and 854×480**.
- Each resolution has its own hand-tuned layout. Do **not** scale one layout into another. Use the matching `source/` file.
- Share components across resolutions; only layout and sizes differ:
  - rev band, shift lights, indicators, boost gauge, engine readouts, car/tyres, fuel, telltales, chips.
- Variant A and B are one dash with a setting or toggle, or two pages. Follow the project's pattern.
- Bind every value to live AC EVO data. Nothing stays as demo text. Sample values only exist so you can compare against the PNGs.
- Data comes from AC EVO shared memory: `Local\acevo_pmf_physics`, `_graphics`, `_static`. Field names are in SPEC.md, mostly `SPageFileGraphicEvo`. If the project already reads EVO data, reuse that reader.
- Bundle or load the fonts the way the project already handles fonts.

## Compact layouts (800×480, 854×480)

Same elements as 1280×400, arranged in rows:

| Rows (px) | Content |
|---|---|
| 0–110 | Indicators in the corners, shift lights on top, curved rev band. Band is 7–24 px thick, apex at y≈34. |
| 112–360 | Left: boost gauge above 4 engine readouts. Centre: mode pill, speed (86 px; 92 px at 854), gear box 62×80. Right: car with tyre labels, then a horizontal fuel bar. |
| ~368 | Telltale row, centred. |
| 422–468 | One full-width chip row: 8 chips (A), or 9 including damage (B). |

The 854 layout is the 800 layout with side columns 262 px wide instead of 250. The centre gets the extra width.

## Done means

- Each resolution × variant matches its reference PNG when fed the sample values.
- All SPEC colour and state rules work:
  - indicator blink, shift lights, upshift chevron
  - rev band fill and redline
  - tyre temperature colours
  - engine readout warnings
  - telltale states
  - delta tint
  - damage zones
