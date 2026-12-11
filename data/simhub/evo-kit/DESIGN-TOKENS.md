# Design tokens (shared)

## Colour

| Token | Hex | Use |
|---|---|---|
| bg-0 | `#07080B` | Apex dash page background |
| bg-evo | radial `#16151C` → `#07070A` | Evo dash background (centre 50% 60%) |
| panel | `#12141A` → `#0C0D11` (vertical gradient) | Apex dash side panels |
| panel-cell | `#171A21` | cells inside panels |
| panel-row-alt | `#14161C` | zebra rows in tables |
| chip-evo | `#111217`, border `#23252D` | Evo dash chips |
| track-off | `#1A1D25` / `#1A1C22` | unlit segments, empty bars |
| text | `#F2F4F8` (Apex) / `#F4F1EA` warm white (Evo) | primary text |
| text-2 | `#C9CED8` | table text |
| label | `#7D8494` (Apex) / `#8E93A0` (Evo) | uppercase labels |
| muted | `#5B6170` / `#5E6574` | ticks, lapped cars |
| **apex purple** | `#B53DFF` | brand accent, best/fastest, player highlight |
| purple-text | `#D9A6FF`, `#E2B8FF` | purple labels/values on dark |
| green | `#2EE07F` | good / gain / shift stage 1 / indicators |
| amber | `#FFB21E` | warn / shift stage 2 / fuel add |
| red | `#FF3D3D` | bad / loss / shift stage 3 / redline |
| blue | `#3FA9FF` (Apex), `#4FB3FF` (Evo) | cold tyres, high beam, licence A |

Translucent fills use the base hex + alpha, e.g. `#B53DFF33` = purple at 20%.

## Type

Inter Display. Files are in `/fonts`. Always use tabular numbers.

| Role | Weight / style | Size |
|---|---|---|
| Apex dash gear | Black Italic 900 | 190 px, letter-spacing −6 |
| Apex dash big numbers | ExtraBold Italic 800 | 46–52 px |
| Apex dash values | ExtraBold Italic 800 | 17–26 px |
| Evo speed | Light 300 | 118 px, letter-spacing −4 |
| Evo gear | SemiBold 600 | 72 px |
| Evo values | SemiBold 600 | 17–20 px |
| Labels (both) | SemiBold 600, UPPERCASE | 9–12 px, letter-spacing 2–2.6 px |

## Shapes

- **Slant**: skewX(−26°). Used on Apex rev segments, shift lights, delta fill and incident segments. It matches the Apex Labs logo leg.
- **Cut corner**: 14 px 45° chamfer on top-left and bottom-right of Apex panels/chips.
- **Evo**: rounded, radius 8 px on chips, 12 px on gear box, 5 px on tyres.
- **Panel accent**: 2 px top line on Apex panels, gradient purple → transparent, starting 14 px in.
- **Section title marker**: an 8×12 purple parallelogram before panel titles.
