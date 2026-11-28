# Gold sacks

Source: decompiled v1.6 `Digger.exe` (`fn_gold_ctor`, `fn_sack_ctor`,
`fn_sack_tick`, collision manager). Names refer to `tools/re/names.tsv`.

## Setup

- A sack is created for every cell with code `0x83……` (`g` = sack in earth,
  `G` = sack whose top side is already open), at pixel `(cell*40, cell*40)`
  (no +4 offset, unlike Digger and monsters). Hitbox = frame size (40×40).
- Sprite: `Gold.bmp` (frames of 40×40); animation period **45 ticks**, random
  starting phase so sacks don't animate in sync. Separate animations for
  resting, wobbling, falling and the gold pile.
- Fall speed **3 px/tick**.
- Gold-pile lifetime: unlimited in normal modes, Classic `max(2000 − 100n, 400)`
  ticks — but a pile lying in a tunnel cell is capped to **300 ticks**, so in
  practice piles vanish after 300 ticks.

## States (`+0xB8`)

| State | Name | Behaviour |
|---|---|---|
| 1 | resting | can be pushed sideways; checks whether it can fall |
| 2 | wobbling | shakes (wobble animation) for a countdown, then falls |
| 3 | falling | moves down 3 px/tick |
| 4 | gold pile | collectable; disappears when its lifetime ends |

### Resting

- **Pushed** sideways (direction set by whoever pushes it): moves **0.5 px
  per tick**, clamped to the field. A push is refused when Digger or a monster
  is on the far side; pushing into another sack pushes that sack too (chain).
- Whenever the sack is exactly on a cell column (`x % 40 == 0`) it stops
  being pushed and looks at the cell below:
  - **Solid** below (earth whose top edge is intact, or outside the field) →
    stays.
  - Otherwise it starts **wobbling** with the `gold_bump` sound:
    **66 ticks** if the cell below is open towards it (its top wall is open),
    **200 ticks** otherwise.

### Wobbling

Animation runs; when the countdown reaches 0 → **falling**. If Digger touches
it from below while it wobbles, the countdown is set to **100**.

### Falling

- Every tick `y += 3` and the fall distance accumulates.
- When the sack enters a new cell row it opens the wall between the cells
  (bottom wall of the cell above, top wall of the new cell — only if those
  are tunnel cells).
- When the next cell is solid it lands:
  - fallen **more than 43 px** (one cell + 3) → becomes a **gold pile**
    (`gold0` sound);
  - otherwise snaps back to the grid row and **rests** again.

### Gold pile

Animated; lifetime counts down (see above); removed at 0.

## Collisions

**Digger vs sack** (`fn_collide_digger_gold`, ignored while Digger is dead):

| Sack state | Digger | Result |
|---|---|---|
| resting | moving left/right | pushes the sack (Digger is held back 1 px per tick, so he moves at the sack's speed); if the sack cannot move, Digger is pushed back 8 px |
| any | moving up/down, horizontally within 10 px | pushed back 8 px (cannot pass through a sack vertically) |
| wobbling | any | pushed back 4 px; from below → wobble countdown = 100 |
| falling | below it | **Digger dies** (unless the sack is less than 8 px above him) |
| gold pile | touches | **+500 points**, `dig_gold` sound, pile removed |

**Monster vs sack** (`fn_collide_monster_gold`): resting sack pushes the
monster back 1 px (it may push the sack); wobbling → monster turns around;
falling onto it (horizontally within ¾ of the width) → **monster dies**
(`monstr_end`; counts as a Classic kill); gold pile → the monster eats it
(no points).

**Sack vs sack** (`FUN_0041e018`): a falling sack that hits another sack
breaks/removes the one it hits (TBD: exact result).

**Diamonds**: a sack passing over a diamond removes it (`fn_collide_diamonds`).

## Sounds (handles → files)

| Handle | File | Handle | File |
|---|---|---|---|
| `DAT_0046db58` | `Explode` | `DAT_0046db78` | `fire_begin` |
| `DAT_0046db5c` | `dig_diamond` | `DAT_0046db7c` | `fire_play` |
| `DAT_0046db60` | `dig_bonus` | `DAT_0046db80` | `fire_gun` |
| `DAT_0046db64` | `gold0` (sack breaks) | `DAT_0046db84` | `monstr_begin` |
| `DAT_0046db68` | `dig_step` (loop) | `DAT_0046db88` | `monstr_end` |
| `DAT_0046db6c` | `dig_kill` | `DAT_0046db8c` | `gold_bump` (wobble) |
| `DAT_0046db70` | `dig_victory` | `DAT_0046db90` | `bonus_begin` |
| `DAT_0046db74` | `dig_gold` (collect pile) | `DAT_0046db94` | `monstr_conversion` |

## Open questions

- Exact crush condition geometry (decompiler lost which coordinate is which);
  verify against the original.
- Sack-on-sack result; sprite frame layout of `Gold.bmp` (11 frames).
