# Digger: field, movement, digging

Source: decompiled v1.6 `Digger.exe`. Names refer to `tools/re/names.tsv`.
Directions everywhere: **0 = left, 1 = right, 2 = up, 3 = down**.
Wall/side bits: **U = 8, D = 4, L = 2, R = 1**.

## Field cells

The playfield (`g_field`) stores one 32-bit value per 40×40 cell
(`fn_field_from_level` converts level characters):

| Char | Cell value | Meaning |
|---|---|---|
| `x` (and any unknown char) | `0x000000ff` | earth |
| `0` | `0xf0 \| walls` | tunnel; `walls` = sides whose neighbour is *not* `0`, `M` or `*` (map edge counts as a wall) |
| `D` | `0x800000ff` | diamond in earth |
| `g` | `0x830000ff` | gold sack in earth |
| `G` | `0x830000f7` | gold sack, top side open |
| `*` | `0x820000f0` | Digger start (tunnel, all sides open) |
| `S` | `0x821000f0` | second start position (unused by the shipped levels) |
| `M` | `0x810000f0` | monster **portal** (spawn point); cell fully opened (`fn_field_dig_full`) |
| `B` `R` `P` `V` | `0x811000f0` `0x812000f0` `0x813000f0` `0x814000f0` | monster placed at start (common, digger, gunner, weak — see `monsters.md`); cell fully opened |

Low byte:

- **low nibble** = walls of a tunnel cell (1 = closed). `0xf` means the cell is earth.
- **high nibble** (for earth cells) = sides of the earth that are still intact.
  When a neighbour is fully opened (`fn_field_erode_neighbour`) the bit facing it
  is cleared, eroding that edge (the plain `fon_UDLR` masks).

Drawing (to be confirmed against the original): earth cells use
`fon_<eroded sides>.bmp`, tunnel cells `fon_x<open sides>.bmp` (file-name bits
are 1 = open/eroded, i.e. the inverted nibble), composed from the level texture
as described in the earth renderer. Cells are redrawn only when marked dirty.

Collision helper `fn_field_rect_free(x, y, w, h)`: a rectangle is free when all
four corners lie in cells whose low 16 bits are 0.

## Digger object (`fn_digger_ctor`, size 0xF0)

| Offset | Field |
|---|---|
| +0x0C / +0x14 | x / y (double, pixels, top-left of the hitbox) |
| +0x1C / +0x24 | hitbox width / height (double) = **32 × 32** |
| +0x2D | direction (0..3) |
| +0x54 | speed (double) = **1.0 px per tick** |
| +0x5C / +0x60 / +0x64 | animation frame / ticks per frame (**15**) / tick counter |
| +0x68..+0x74 | animation per direction; +0x78 death animation (`DDEAD_1`) |
| +0x85 / +0x86 | pending turn flag / pending direction |
| +0xA8 | "first tick" flag (centre camera) |
| +0xAC / +0xB0 | start position (pixels) |
| +0xBC | flag set when entering a dead end/earth cell |
| +0xC0 | gun reload countdown (ticks) |
| +0xC4 | gun-armed animation flag |
| +0xC8 | dead flag |
| +0xD9 / +0xDA | direction when entering / leaving the current cell |
| +0xDC / +0xE0 | current cell x / y |
| +0xE4 | trail: per-cell visit order (used by monsters, TBD) |
| +0xEC | countdown that clears the trail |

Spawn: the cell with value `0x82000000` (`*`), at pixel `(cell*40 + 4, cell*40 + 4)`.

## Tick (`fn_digger_tick`)

1. Centre the camera on Digger (first tick uses the start position).
2. Advance the animation: every 15 ticks `frame += 1`, wrapping at the
   animation's frame count.
3. **Dead:** play the death animation; when it ends stop the dig sounds and
   respawn (`fn_digger_respawn`): back to the start cell, direction left,
   trail cleared, **lives − 1** (min 0).
4. **Random stall (`DiggerZadergka`):** if `rand() % 10000 < DiggerZadergka`
   the rest of the tick is skipped. The value is capped at 1000 (≤ 10 % of
   ticks); Classic uses `30n + 30` for level index `n`.
5. Keep Digger inside the field (x, y ≥ 6 when moving left/up near the edge;
   ≤ field size − 32 − 7 when moving right/down).
6. **Gun:** `reload -= 1`; when it is below 0 and a fire key is held, fire a
   shot from Digger's position in his direction (`g_bullets`) and set
   `reload = level param +0x24` (Classic: `min(800 + 10n, 3000)` ticks; other
   modes: default **800** ticks, the level files never set it). The armed/unarmed animation variant follows.
7. **Cell tracking:**
   - Still in the same cell: when moving right and more than 4 px into the
     cell, open its right wall and dig ahead into the right neighbour; when
     moving down and more than 7 px in, open the bottom wall and dig ahead
     downwards.
   - Entered a new cell: `fn_digger_enter_cell` (dig the cell for this pass,
     record the trail), then `fn_digger_vfunc30` (dig ahead in the movement
     direction).
8. **Input:** left/right/up/down keys map to directions 0–3 (checked in that
   order). With no key held Digger stops, unless **Non-stop style** is on, in
   which case he keeps his current direction.
9. **Reversing** (left↔right, up↔down) is immediate: Digger is pushed 3 px in
   the new direction.
10. A new direction is queued as a pending turn (`fn_mover_request_turn`).
    `fn_mover_apply_turn`: a perpendicular turn keeps Digger moving in his old
    direction until he is aligned to the 40 px grid (within one step), then
    snaps to it and turns.
11. Move one step: `x ± speed` or `y ± speed`, clamped to the field.
12. Idle for more than 400 ticks → the armed animation is cleared.
13. Step sound (`dig_step`) loops while Digger's position changes and stops
    when he stands still.

## Digging

- **Entering a cell** (`fn_field_dig_pass(cell, prev_dir, new_dir)`): an earth
  cell first becomes a tunnel keeping its remaining walls; then
  - straight through: horizontal pass opens L and R, vertical opens U and D;
  - turning inside the cell: only the entry side and the exit side open
    (an L-shaped corner);
  - reversing inside the cell: no change.
  So walls only open along Digger's actual path — parallel tunnels stay
  separated by a thin ridge unless Digger crossed between them.
- **Digging ahead** (`fn_field_dig_ahead(cell, dir)`): the neighbour in the
  movement direction becomes tunnel (if earth) and opens the side facing
  Digger; if it was earth, a dig animation starts there.
- **Dig animation** (`g_obj_4742d0`, up to 100 at once): each lasts 40 ticks
  (one cell at 1 px/tick). With progress `p` = 0..39 it carves into the cell's
  earth a **34×34 circle** that advances with `p` in the digging direction
  (left: circle at x = 40 − p; right: x = p − 40; up/down likewise on y; the
  other axis at 3), plus from `p > 19` a 34 px wide rectangle behind it
  (left: x 57 − p..40; right: 0..p − 17; same for y, other axis 3..37). While
  `p < 20` it also finishes the previous cell (progress `p + 40`) if that cell is
  a straight corridor. Result: tunnels 34 px wide with a rounded front that
  eats smoothly into the earth.

## Open questions

- Exact mask selection when drawing a cell (verify visually against the original).
- Death triggers: monster contact and monster bullets (`monsters.md`), falling gold (`gold.md`).
- Speed changes (bonuses), default gun reload outside Classic.
- Sprite sheet layout of `digger.bmp` (12 × 6 frames) and the 3 animation variants.
