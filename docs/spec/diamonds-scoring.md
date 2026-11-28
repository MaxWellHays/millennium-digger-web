# Diamonds and scoring

Source: decompiled v1.6 `Digger.exe` (`fn_diamonds_ctor`, `FUN_0041adb0`,
`FUN_0041ad30`, `fn_collide_diamonds`).

## Diamonds

- One per `D` cell, drawn with `Crystal1.bmp` (10 frames of 40×40, vertical
  strip) on top of the earth. Each diamond has its own animation timer.
- **Pickup** (`FUN_0041adb0`, run every tick for Digger, every live monster and
  every sack): the actor's box inset by 4 px on each side
  (`[x+4, x+w-4] × [y+4, y+h-4]`) — each of its 4 corners that lies in a cell
  holding a diamond collects that diamond: **+25 points**, diamond count − 1.
  Points are added even when a monster or a sack takes the diamond.
- Digger's pickup plays `dig_diamond`.
- **Level complete** when the count reaches 0 (game tick): stop `fire_play`,
  `dig_step`, `gold_bump`, play `dig_victory`, then the level-complete screen
  (`qmf_level_complete`) and the next level.
- Classic: also complete after `level + 10` monster kills (`monsters.md`).

## Score table

| Event | Points | Where |
|---|---|---|
| diamond collected (by anyone) | 25 | `FUN_0041adb0` |
| gold pile collected by Digger | 500 | `fn_collide_digger_gold` |
| weak monster eaten by Digger | 500 | `fn_collide_digger_monsters` |
| monster killed by Digger (nearby check) | 500 | `fn_collide_digger_eats_nearby_monster` |
| bonuses: 200 / 500 / 1000 | see `bonuses.md` | `FUN_00421xxx` |

## Lives

- Start: **5** lives (all modes); max 7 via Classic extra lives.
- Extra life: Classic every 20000 points (max 7); the `Life` bonus in other modes.
- Death: lives − 1 after the death animation (`digger.md`); 0 lives → game over.
