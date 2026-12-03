# design system

the turntable sets the visual language for the whole app: hardware surfaces, etched labels,
tabular numbers, and colour taken from the record that is playing. every value below is a token
in `client/src/index.css`, exposed to tailwind, so components never hardcode a colour or size.

## surfaces
stacked like the parts of a deck, darkest at the back.

| token | value | use |
|---|---|---|
| `canvas` | `#000000` | window background, behind everything |
| `raised` | `#0b0b0b` | sidebar, playback bar |
| `plinth` | `#161616` | panels, menus, the turntable base |
| `control` | `#1f1f1f` | buttons, inputs, slider tracks |
| `line` | `rgb(255 255 255 / 0.08)` | hairline borders and dividers |

## text
| token | value | use |
|---|---|---|
| `ink` | `#f2f2f2` | titles, primary content |
| `ink-muted` | `#a3a3a3` | secondary lines, metadata |
| `ink-faint` | `#6b6b6b` | etched labels, disabled text |

## accent
`accent` is the dominant colour of the current artwork, written to `--accent-live` when the
track changes. it falls back to warm off-white (`#efe6d8`) when nothing is playing or the
artwork has no usable colour. it is used only as signal: progress fill, active navigation, focus
rings, the record label, and an ambient glow at 8 to 12 percent opacity. it is never used for
large fills or body text.

## type
- **sans:** geist variable, bundled with the app (no font cdn, adr 0002).
- **headings:** tight tracking, `-0.03em` to `-0.04em`.
- **etched labels:** `text-etched`, 10px uppercase with `0.35em` tracking in `ink-faint`, for
  hardware text like section names and transport captions.
- **numbers:** every time, count, and duration uses tabular numerals (`tabular-nums`) so digits
  do not shift as they change.

| token | size / line height | use |
|---|---|---|
| `text-display` | 40 / 44 | page titles on artist and album pages |
| `text-title` | 24 / 30 | section headers |
| `text-body` | 14 / 20 | rows and most ui text |
| `text-meta` | 12 / 16 | secondary lines |
| `text-etched` | 10 / 12 | etched labels |

## radii
| token | value | use |
|---|---|---|
| `rounded-hardware` | 16px | the turntable plinth, panels, the player |
| `rounded-artwork` | 6px | covers and tiles |
| `rounded-row` | 4px | list rows, menu items |
| `rounded-full` | | avatars, the record |

## motion
two springs, defined in `client/src/design/motion.ts`, and durations between 120 and 220 ms.

| token | spring | use |
|---|---|---|
| `snappy` | stiffness 520, damping 34 | press, hover, toggles |
| `soft` | stiffness 260, damping 30 | layout changes, route transitions, shared elements |

no decorative fade-ins. motion follows something the listener did or something that changed.
reduced-motion settings swap springs for instant changes.
