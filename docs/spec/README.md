# Game specification

Behaviour of the original game, recovered from the decompiled v1.6 executable
(see `tools/re/`) and checked against the original running under Wine. This is
the reference the port is built against. Durations are in simulation ticks
unless stated otherwise.

| Chapter | Status |
|---|---|
| [Levels and game modes](levels.md) | format, parameters, modes done; cell meanings partly |
| [Game loop, timing, game object](game-loop.md) | timing, tick/draw order, level start done |
| [Digger: field, movement, digging](digger.md) | movement, turning, digging, gun timing, respawn done; death triggers TBD |
| [Monsters](monsters.md) | kinds, spawning, AI, transformations, collisions done |
| [Gold sacks](gold.md) | states, pushing, falling, piles, collisions, sound map done |
| [Diamonds and scoring](diamonds-scoring.md) | pickup, level complete, score table done |
| [Grenade gun and bullets](bullets.md) | firing, flight, explosions, monster shots done |
| [Bonuses](bonuses.md) | spawning, lifetimes, pickup, all effects done |
| [Sprite sheets](sprites.md) | layouts done; variant rules TBD |
| HUD | – |
| [Menus, dialogs, passwords, high scores](menus.md) | layout, dialogs, password algorithm done |
| Sound and music triggers | – |
