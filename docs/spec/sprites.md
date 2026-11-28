# Sprite sheets

All frames are 40×40, colour key black (index 0) unless noted. Files in
`assets/data/image/`. Animation speed: one frame per **15 ticks** for movers
(Digger, monsters), **45 ticks** for sacks (random start phase).

| File | Size | Layout |
|---|---|---|
| `digger.bmp` | 480×240 | 12 columns × 6 rows. Columns = 3 variants × 4 directions; rows = 6 animation frames. Direction order inside a variant: **right, up, left, down**. Variant 0 (cols 0–3): head out (normal); variant 1 (cols 4–7): head retracted; variant 2 (cols 8–11): head out, gun variant (selection rule TBD, `fn_digger_vfunc40`). |
| `ddead_1.bmp` | 40×600 | 15 frames, vertical strip (death) |
| `monst_1.bmp` (common), `monst_2.bmp` (digger) | 160×240 | 4 columns (right, up, left, down — to verify) × 6 frames |
| `monst_3.bmp` (weak), `monst_4.bmp` (gunner) | 160×320 | 4 columns × 8 frames |
| `monstr_exit.bmp` | 520×40 | 13 frames horizontal (portal), one frame per 16 draws |
| `crystal1.bmp` | 40×400 | 10 frames vertical (diamond) |
| `dollar.bmp` | 160×40 | 4 frames: resting sack |
| `dollar2.bmp` | 120×40 | 3 frames: wobbling sack |
| `dollar3.bmp` | 120×40 | 3 frames: falling sack |
| `gold.bmp` | 440×40 | 11 frames: gold pile |
| `bullet.bmp` / `bulletm.bmp` | 160×160 | 4 columns (directions) × 4 frames (Digger / monster shot) |
| `expl.bmp` / `explm.bmp` | 40×680 | 17 frames vertical (explosion) |
| bonus icons (`cherry`, `life`, …) | n×40 | horizontal strips of 40×40 frames |
| `classic/*.bmp` | – | Classic-mode equivalents (TBD) |
