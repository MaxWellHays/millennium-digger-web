# Monsters

Source: decompiled v1.6 `Digger.exe`. Names refer to `tools/re/names.tsv`.
Directions: 0 left, 1 right, 2 up, 3 down; 4 = none/stop.

## Kinds

There are four monster classes. Every monster has the same 32×32 hitbox and
base speed (1 px per tick) as Digger.

| Type code | Level char | Class | Sprite | Life (ticks) | Behaviour |
|---|---|---|---|---|---|
| 1 | `B` (and every portal spawn) | **common** (`fn_monA_ctor`) | `Monst_1` | – | follows tunnels, tracks Digger's trail |
| 2 | `R` | **digger/advanced** (`fn_monR_ctor`) | `Monst_2` | 1500 | digs through earth, heads straight for Digger |
| 3 | `V` | **weak** (`fn_monV_ctor`) | `Monst_3` (flashes `Monst_1` near the end) | 3000 | harmless; Digger eats it |
| 4 | `P` | **gunner** (subclass of common) | `Monst_4` | 4000 | follows tunnels and shoots |

`M` cells are **portals** (up to 20). Monsters placed with `B`/`R`/`V`/`P`
exist from the start of the level; the cell under them is fully opened.

When a monster ends its current form it sets a *replacement type* and the
manager swaps it for a new monster of that type at the same position and
direction (type 0 = removed). This is how all transformations work.

## Spawning (`fn_monsters_tick`)

- Every **400 ticks**, while the number of monsters is below `MonstrMax`
  (game object +0x18; Classic: 3, 4, 5, 5, …), a **common** monster appears at a
  random `M` portal (`fn_monsters_spawn_one`), with the `monstr_begin` sound.
- Then every monster is ticked, or replaced if it ended its form.
- The portal sprite (`monstr_exit`) is animated at one frame per 16 draws and
  drawn on every `M` cell.

## Common monster (type 1) tick

1. Dying countdown (`+0x9C`): while > 0 the monster only plays its death
   animation; at < 2 it is removed. Killing sets it to **150**.
2. Animation: every 15 ticks the frame advances.
3. **Slow** counter (`+0xAC`): while > 0 it counts down and the monster moves
   only on even values (half speed).
4. **Madness** counter (`+0xB0`): while > 0 it counts down and every 40 ticks
   the monster picks a random direction (and moves that way).
5. Transformations, checked only when the monster is between moves:
   - stuck/idle counter `+0xA4` > 740 → becomes **digger** (type 2);
   - each tick with probability `MonstrRed / 10000` → **digger** (type 2);
   - each tick with probability `MonstrGun / 10000` (not in Classic) → **gunner** (type 4).
6. Movement: when grid-aligned it chooses a direction (`fn_monA_vfunc34`),
   then moves one step per tick until it reaches the next cell (`x % 40 == 4`).

### Direction choice in tunnels (`fn_monA_vfunc34`)

Candidates are directions where the current cell has no wall and the
neighbour is not solid earth.

- none → stop (4); one → take it;
- at a **corner** cell (open right or left together with up or down) → random
  candidate;
- otherwise with **20 %** probability keep the current direction if possible
  (else random); with **80 %** pick the candidate whose neighbour has the
  **highest value in Digger's trail** (cells are numbered in the order Digger
  entered them), i.e. follow Digger's most recent path; if no neighbour is on
  the trail, keep direction or pick randomly.

## Digger monster (type 2)

- Lives 1500 ticks, then becomes **common** (type 1) again (or **weak** if a
  flag at +0xF0 is set — TBD which bonus sets it).
- On creation opens the cell it stands in.
- Direction choice (`FUN_00418cbc`): among the directions that stay inside the
  field, the one that brings it closest (Euclidean) to Digger; with 20 %
  probability a random one. While Digger is **invisible** it always moves
  randomly.
- Digs exactly like Digger (opens walls, digs ahead with the dig animation).

## Weak monster (type 3)

- Lives 3000 ticks, then becomes **common**.
- Moves on 2 ticks out of 3.
- In its last 500 ticks it flashes between the weak (`Monst_3`) and common
  (`Monst_1`) sprites (half of every `5 × anim period` ticks each).
- Always snaps to the grid line it moves along.

## Gunner (type 4)

- Lives 4000 ticks, then becomes **common**; if stuck (`+0xA4` > 740) becomes
  **digger**.
- Each tick fires a monster bullet in its direction with probability
  **10 / 10000**.

## Collisions

Checked by the collision manager (`g_obj_474288`):

- **Digger vs monster** (after Digger moves): boxes `[x+10, x+32] × [y+10, y+32]`
  overlap, monster not dying. Skipped while Digger is dead or **invisible**
  (Digger +0xEC > 0).
  - weak monster → Digger eats it: **+500**, `monstr_end` sound, monster dies;
  - any other → **Digger dies** (game "reset level" — see `game-loop.md`).
- **Monster bullet vs Digger**: within 32 px on both axes → Digger dies
  (same exceptions).
- **Monsters vs gold**: an intact sack pushes the monster back (it reverses);
  a falling sack kills it (`monstr_end`, counts as a kill in Classic); a gold
  pile is eaten by the monster. Details in `gold.md`.
- **Diamonds**: monsters (and sacks) also pick up diamonds they touch.

## Classic mode

The level is also complete once `level + 10` monsters have been killed
(counter `DAT_0046c1c4`, decremented on every monster kill).

## Open questions

- Which events/bonuses set the weak flag on digger monsters, and the Cherry
  conversion (see `bonuses.md`).
- What increments the stuck counter `+0xA4` (likely ticks spent digging).
- Monster bullets in detail (`bullets.md`).
