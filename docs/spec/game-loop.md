# Game loop, timing and game object

Source: decompiled v1.6 `Digger.exe`. Function names refer to `tools/re/names.tsv`.

## Frame and tick timing (`FUN_004252d4`, called once per frame)

Each frame:

1. `elapsed` = milliseconds since the previous frame (frame timer at 0x474b24,
   `timeGetTime` based); the timer is then reset, so fractions are dropped.
2. `ticks = round(elapsed * 2 * GameSpeed / 1000 + 0.5)`, clamped to `1..25`
   (x87 round-to-nearest).
3. Run the simulation `ticks` times (`FUN_0040d1c0` → current screen's tick).
4. Draw once (`FUN_0040d314` → current screen's draw), then flip.
5. Frames-per-second counter (`Tab` shows it) updates once per second.

`GameSpeed` comes from `digger.ini` `[game] GameSpeed`, default 100, clamped to
10..255 (Options → Game Settings → Game Speed slider).

So the nominal rate is **2 × GameSpeed ticks per second (200 at default)**,
but because of the `+0.5` and the per-frame reset the real rate depends on the
frame rate: at 60 fps every frame runs 4 ticks (240 ticks/s); on very fast
loops each frame runs 1 tick. **Port decision (TBD after measuring the original
under Wine):** run a fixed-timestep simulation at the rate players actually saw.

All gameplay durations in the spec are in **ticks**.

## Application states

`DAT_00468274` is the top-level screen: `0` intro, `1` menus, `3` in game,
`4` halted. `DAT_00468275` set means a modal dialog (pause, confirm, …) is on
top; it receives ticks instead of the game. Starting a game from the menu sets a
short countdown (`DAT_00474038 = 10` frames); when it runs out the level set for
the selected mode is loaded (`fn_start_game_for_mode`) and the screen switches to
the game.

## Game object

Created by `fn_game_ctor` (normal modes) or `fn_classic_game_ctor` (Classic);
global pointer `DAT_004742b8`.

| Offset | Field |
|---|---|
| +0x04 | number of levels in the set |
| +0x08 | current level index (0-based) |
| +0x0C | lives |
| +0x10 | score |
| +0x14 | score/20000 at the last extra life (Classic) |
| +0x18 | max monsters for this level (`MonstrMax`) |
| +0x1C | pause/delay counter (ticks): while > 0 the tick only decrements it |

### Tick (`vtable[1]`, `FUN_004129e4`)

```
if delay > 0: delay -= 1; return
if Classic: every 20000 points → lives += 1 (max 7)
if lives < 1: game over (vtable[6])
else:
    monsters.tick(); gold.tick(); digger.tick(); bullets.tick();
    bonuses.tick(); g_obj_4742d0.tick()
    if no diamonds left: level complete (vtable[5])
```

### Draw (`vtable[2]`, `FUN_00412b34`) — back to front

field (earth) → `g_obj_4742d0` → diamonds → monster portal(s) → Digger →
monsters → gold → bonuses → bullets → HUD.

### Starting a level (`vtable[4]`, `FUN_00412c6c`)

- `level += 1`; if past the last level → end of set.
- **Shareware limit:** unregistered copies stop after level 5 (registration nag).
  Not reproduced in the port.
- Normal modes: copy the level's parameters into the current-parameters block
  at 0x4741e4 (same layout as level struct +0x14 onward), set `MonstrMax`,
  select the texture (`Fon`).
- Recreate diamonds, gold, Digger, monsters (with `MonstrMax`), bonuses;
  reset bullets.
- **Classic mode** computes parameters from the level index `n` (0-based)
  instead of reading them:
  - max monsters = `n < 3 ? n + 3 : 5`
  - `+0x14` (DiggerZadergka) = `clamp(30n + 30, 30, 1000)`
  - `+0x18` (CherryPer) = `max(3000 - 100n, 1000)`
  - `+0x1C` (CherryStart) = `min(10000 + 1000n, 40000)`
  - `+0x24` (not settable from files) = `min(800 + 10n, 3000)`
- Camera centred on Digger: `(digger.x - viewW/2, digger.y - viewH/2 + 40)`.

## Game objects (`fn_game_init`)

| Global | Object | Sprite sheet / image (40×40 frames) |
|---|---|---|
| `g_field` | playfield (earth) | `fon_*` masks + level texture |
| `g_digger` | Digger | `digger`, `DDEAD_1` (death) |
| `g_bullets` | grenade shots (up to 50) | `Bullet`, `Expl`, `BulletM`, `ExplM` (monster shots) |
| `g_monsters` | monsters | `Monst_1`…`Monst_4`, `monstr_exit` (portal) |
| `g_diamonds` | diamonds | `Crystal1` |
| `g_gold` | gold sacks | `dollar` |
| `g_bonuses` | bonus items | `cherry`, `life`, `invis`, `lowspeed`, `killall`, `killnear`, `keyinvert`, `bomb`, `teleport`, `madness` |
| HUD | title bar, gun reload gauge, bonus timer gauge | `title`, `guntime`, `bonustime` |

## Scoring seen so far

- +25 (several places, `FUN_0041b05c` area) — likely diamonds, TBD.
- +500 (`FUN_00421a7c` area) — TBD.
