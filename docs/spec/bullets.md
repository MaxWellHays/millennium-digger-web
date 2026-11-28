# Grenade gun and bullets

Source: decompiled v1.6 `Digger.exe` (`fn_bullets_ctor`, `fn_dbullet_ctor`,
`fn_dbullet_tick`, `fn_mbullet_ctor`, `fn_bullet_tick`).

## Firing (Digger)

- Reload countdown in Digger (`+0xC0`), decremented every tick; when below 0
  and Ctrl/Space is held, a grenade is fired from Digger's position in his
  direction and the countdown is set to the level's gun reload
  (default **800 ticks**; Classic `min(800 + 10n, 3000)`).
- The HUD crosshair gauge shows the reload (`guntime`).
- Sounds: `fire_begin` on launch, then `fire_play` loops while it flies.

## Grenade (`fn_dbullet_tick`)

- 40×40 sprite (`Bullet.bmp`: 4 directions × 4 frames), speed **2 px/tick**.
- Explodes (`fn_dbullet_vfunc28`) when:
  - it touches a gold sack;
  - it reaches the field edge;
  - a monster is within **31 px** on both axes of it → that monster dies,
    **+500 points**, `monstr_end` (counts as a Classic kill);
  - on entering a new cell, the way is blocked (wall/earth; `FUN_0041eec0`,
    `FUN_0041ed60`).
- Explosion: `fire_play` stops, `Explode` plays, the explosion animation
  (`Expl.bmp`, 17 frames) advances one frame every 10 ticks; then the grenade
  is removed.

## Monster bullets (`fn_mbullet_ctor`, `fn_bullet_tick`)

- Fired by gunner monsters (probability 10/10000 per tick), sound `fire_gun`,
  sprite `BulletM.bmp`, explosion `ExplM.bmp`. At most `capacity − 2` live
  bullets (capacity 50).
- Same 2 px/tick movement; explodes at the field edge.
- Hits Digger when within 32 px on both axes (±2 px tolerance) → **Digger dies**,
  unless he is dead, invisible, or the cheat flag is on.
