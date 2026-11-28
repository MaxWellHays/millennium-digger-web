# Bonuses

Source: decompiled v1.6 `Digger.exe` (`FUN_0041ff80` manager, `FUN_00420318`
tick, `FUN_004207e0` spawning, bonus classes `FUN_00421xxx`).

## Spawning

The bonus manager counts ticks (`t`). For each bonus type, when
`t % Start == Start − 2` a bonus of that type appears — so **`XStart` is the
spawn period** (ticks), and `NEVER` (`0x7fffffff`) disables the type.

- Position: a random cell `(1 + rand % (w−2), 1 + rand % (h−2))`, i.e. any
  interior cell, earth or tunnel (Digger may have to dig to it).
  Exception: **Key invert** appears about 4 cells ahead of Digger in his
  direction (random cell if that is outside the field).
- The bonus stays on the field for **`XPer` ticks**, then disappears.
- At most 100 bonuses at once. Sound `bonus_begin` on appearance.
- Classic mode: only **Cherry**, and only while no other bonus is on the field.

| Bonus | Image | Period (`Start`) | Lifetime (`Per`) |
|---|---|---|---|
| Cherry | `cherry` | CherryStart | CherryPer |
| Life | `life` | LifeStart | LifePer |
| Kill all | `killall` | KillAllStart | KillAllPer |
| Kill near | `killnear` | KillStart | KillPer |
| Invisibility | `invis` | InvisibleStart | InvisiblePer |
| Key invert | `keyinvert` | KeyStart | KeyPer |
| Madness | `madness` | MadnessStart | MadnessPer |
| Slow down | `lowspeed` | SlowStart | SlowPer |
| Teleport | `teleport` | TeleportStart | TeleportPer |

`bomb.bmp` is loaded but never spawned in v1.6.

## Pickup

Digger picks a bonus up when a corner of his box inset by 4 px is in the
bonus's cell (same test as diamonds). Sound `dig_bonus`.

## Effects

| Bonus | Points | Effect |
|---|---|---|
| Cherry | +1000 | every monster becomes **weak** (3000 ticks) |
| Life | +500 | lives + 1 |
| Kill all | – | every monster dies |
| Kill near | +500 | the monster nearest to Digger (Manhattan) dies; `MonstrMax − 1` (min 3) |
| Invisibility | – | Digger invisible for **2500 ticks** (monsters ignore him, their shots and touch can't kill him, digger monsters wander) |
| Key invert | – | controls inverted (left↔right, up↔down) for **1000–1999 ticks** |
| Madness | +500 | every monster picks random directions for **2000–2999 ticks** |
| Slow down | +200 | every monster moves at half speed for **2000 ticks** |
| Teleport | +500 | **level completed** immediately |

## HUD

The bonus gauge (`bonustime`, 7 frames) shows the time left of bonuses on the
field (updated every 20 ticks).
