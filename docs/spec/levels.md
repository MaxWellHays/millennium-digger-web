# Levels and game modes

Source: decompiled v1.6 `Digger.exe` (`fn_levelset_load` 0x4121b8,
`fn_level_read` 0x411db8, `fn_level_parse_param_line` 0x41089c,
`fn_start_game_for_mode` 0x40cee4). Addresses refer to `tools/re/names.tsv`.

## Game modes

`g_game_mode` (0x468264) selects the level file and the game engine:

| Value | Menu | Level file | Engine | Level parameters |
|---|---|---|---|---|
| 0 | Advanced → Cool | `def_cool.dlv` | normal (`fn_game_ctor`) | used |
| 1 | Advanced → Baby (default) | `def_baby.dlv` | normal | used |
| 2 | Classic Game | `classic.dlv` | **classic** (`fn_classic_game_ctor`) | **ignored** |
| 3 | – (not reachable from the v1.6 menu) | `default.dlv` | normal | used |

Out-of-range values fall back to 0. `default.dlv` is the v1.02 level set; v1.6
does not ship it but still supports it (we keep it in `assets/extra/ru-v1.02/`).
A level password also encodes the mode (`fn_password_decode`).

## File format (`.dlv`)

Plain text, CRLF. The file is read as a list of lines:

- `#…` starts a level (the text after `#` is not used as the level number;
  levels are numbered by order).
- Lines starting with `;` are comments; empty lines are skipped.
- A line containing `=` is a parameter (`Key=Value`), parsed only when the mode
  is not Classic. Unknown keys are ignored.
- Lines starting with a space are skipped.
- Every other line is a grid row. The level width is the length of the
  **first** row; height is the number of rows. Rows are stored back to back
  as one byte array (row-major), so rows are expected to have equal length.

### Level struct

| Offset | Field |
|---|---|
| +0x08 | width (cells) |
| +0x0C | height (cells) |
| +0x10 | grid bytes (`width*height`) |
| +0x14 | `DiggerZadergka` |
| +0x18 | `CherryPer` |
| +0x1C | `CherryStart` |
| +0x28 | `MonstrMax` |
| +0x2C | `MonstrRed` |
| +0x30 | `MonstrGun` |
| +0x34 | `Fon` – stored as an index into the texture list (looked up by file name) |
| +0x38 / +0x3C | `LifeStart` / `LifePer` |
| +0x40 / +0x44 | `KillAllStart` / `KillAllPer` |
| +0x48 / +0x4C | `KillStart` / `KillPer` |
| +0x50 / +0x54 | `InvisibleStart` / `InvisiblePer` |
| +0x58 / +0x5C | `KeyStart` / `KeyPer` |
| +0x60 / +0x64 | `MadnessStart` / `MadnessPer` |
| +0x68 / +0x6C | `SlowStart` / `SlowPer` |
| +0x70 / +0x74 | `TeleportStart` / `TeleportPer` |

Values are integers. Note `CherryPer` is stored *before* `CherryStart`
(the only Start/Per pair in that order).

### Defaults (`FUN_004127b4`) — used when a key is missing

| Field | Default | Field | Default |
|---|---|---|---|
| DiggerZadergka | 50 | LifeStart / LifePer | 12400 / 1400 |
| CherryPer / CherryStart | 3000 / 10000 | KillAllStart / Per | never / 1000 |
| +0x20 (not in files) | 100 | KillStart / Per | never / 800 |
| +0x24 gun reload (not in files) | 800 | InvisibleStart / Per | never / 1000 |
| MonstrMax | 5 | KeyStart / Per | 17899 / 1000 |
| MonstrRed | 11 | MadnessStart / Per | never / 1000 |
| MonstrGun | 21 | SlowStart / Per | 7890 / 1234 |
| Fon | 0 (first texture) | TeleportStart / Per | 80000 / 1000 |

"never" = `0x7fffffff`.

Meaning of each parameter (timing units, effect): see `bonuses.md` / `monsters.md` (TBD).

### Cell characters

| Char | Meaning | Status |
|---|---|---|
| `x` | earth | confirmed (rendering) |
| `0` | tunnel | confirmed |
| `D` | diamond in earth | confirmed |
| `g` | gold sack in earth | confirmed |
| `G` | gold sack with its top side open | code |
| `*` | Digger start (tunnel) | code |
| `S` | second start position (unused) | code |
| `M` | monster portal (spawn point) | code |
| `B`, `R`, `V`, `P` | monster placed at level start: common, digger, weak, gunner | code, see `monsters.md` |

Exact cell values: see `digger.md`.
