# Roadmap

Goal: a complete, faithful port of **Millennium Digger: The Artful Machine**
(v1.6, plus everything from v1.02) that runs in the browser via WebAssembly and
is fully playable on phones and tablets: all modes, music, sound, animation and
menus, with no compromises.

Guiding rule: **the original game is the specification.** We measure the
original instead of guessing, and verify every feature side by side with it.

## Decisions

| Topic | Decision |
|---|---|
| Base version | EN v1.6 (superset of RU v1.02); RU interface images for Russian |
| Default language | English, switchable to Russian |
| Music | MIDI synthesised live in the browser (SoundFont synth in Rust/wasm) |
| Phone layout | Portrait (game above, controls below) **and** landscape (controls on the sides) |
| Shareware items | Register menu and nag screen replaced by About/Credits |
| Hosting | Public GitHub repo, GitHub Pages; code MIT, assets © Alawar (see `assets/NOTICE.md`) |

## Phase 0 — Reference and reverse-engineering

Everything else depends on exact rules, timings and sprite layouts.

1. Make the original render correctly under Wine: a small DirectDraw wrapper DLL
   that allows the double texture lock the earth renderer needs
   (`tools/wine-ddraw-fix/`). Both versions then run with earth visible.
2. Automated reference capture: drive the original on a hidden display (Xvfb +
   xdotool + ffmpeg) for screenshots/recordings at fixed points.
3. Unpack the v1.6 executable (dump it from memory of the running process)
   and load it into Ghidra.
4. Extract the rules: tick rate and Game Speed, Digger movement and turning,
   digging (incl. the `fon_UDLR` masks), monster AI and transformations, gold
   sack wobble/fall/break, grenade gun and reload, every bonus and its timing,
   scoring, level parameters (`MonstrRed`, `MonstrGun`, `DiggerZadergka`,
   `*Start`/`*Per`, …), the v1.6 tiles `P`/`B`/`G`/`R`, level passwords,
   high-score file format, sound triggers.
5. Map every sprite sheet: frame grids, animation order and timing, colour keys.
6. Document all of it in `docs/spec/`.

## Phase 1 — Engine foundation

7. Fixed-timestep simulation at the original tick rate (Game Speed setting),
   rendering decoupled so it is identical at 60/90/120 Hz.
8. Asset pipeline: one packed asset bundle with a loading progress bar; JPG
   support for interface screens.
9. Rendering: fixed 800×600 frame scaled to the screen, brightness setting,
   original camera scrolling for large levels.
10. Input layer: keyboard, touch, gamepad and mouse mapped to the same game
    actions (so mobile is built in from the start).
11. Audio:
    - WAV effects with volume control.
    - Live MIDI: SoundFont synthesiser in Rust (e.g. `rustysynth`) streaming
      to Web Audio (AudioWorklet), MIDI looping as the original does.
      Pick a compact General MIDI SoundFont that sounds close to the Windows
      synth the game was written for; it is downloaded once and cached.
    - Audio unlock on first tap (mobile browsers require it).
12. Persistent storage (browser storage): settings, high scores, unlocked passwords.

## Phase 2 — Core gameplay

Playable on desktop **and** phone from the first playable build.

13. Digger movement, digging and animation; death animation.
14. Diamonds, scoring, level-complete sequence.
15. Gold sacks: wobble, fall, crush, break into gold, collect gold.
16. Monsters: portal spawning, weak/common/advanced types, transformations,
    pathfinding, killing Digger.
17. Grenade gun: shots, explosions, reload gauge.
18. All bonuses with original timing (`*Start`/`*Per`) and effects.
19. v1.6 special tiles.
20. Original HUD: score, gun gauge, bonus timer, level, lives.
21. Lives, game over, progression between levels.

## Phase 3 — Game modes and content

22. Classic mode: classic sprites, `classic.dlv`, classic music.
23. Normal mode, Advanced (Baby / Cool), Non-stop style.
24. Level passwords; high scores per mode with name entry.

## Phase 4 — Original interface

25. Splash → main menu with original button art and highlight states, the
    game's own animated cursor, menu sounds.
26. Options: Audio (sliders), Video (brightness; fullscreen instead of the old
    screen modes), Game settings (speed, style, gamepad).
27. Help pages, pause screen, confirmation dialogs (`qmf_*`).
28. Register / nag screen → About/Credits.

## Phase 5 — Mobile experience

29. On-screen controls: virtual d-pad/joystick + fire button, adjustable size
    and position, optional swipe controls, haptics where supported.
30. Layouts: portrait (playfield above, controls below) and landscape
    (playfield centred, controls on the sides), honouring safe areas (notches).
31. Browser integration: fullscreen and orientation handling, keep screen awake
    while playing, auto-pause when the tab is hidden, no zoom/scroll gestures.
32. Installable PWA: manifest, offline caching, home-screen install on iOS and
    Android, automatic updates.
    - **Favicon and app icons from the original game icon** (`Digger.ico` from
      the RU release / the icon resource in `Digger.exe`): `favicon.ico`, PNG
      sizes for the manifest and `apple-touch-icon`, upscaled cleanly
      (nearest-neighbour or redrawn) for the large sizes.
33. Performance: steady 60 fps on mid-range phones, crisp at high DPR,
    reasonable battery use (synth CPU budget included).

## Phase 6 — Russian language

34. Language switch (defaults to browser language) swapping RU interface images
    and strings.
35. Create the ~10 missing Russian images (Baby, Cool, Non-stop, Joystick,
    high-score screens, …) in the original button style.

## Phase 7 — Verification and release

36. Side-by-side comparison with the patched original for every feature.
37. Automated tests: all level files parse; deterministic replays of recorded
    inputs to catch regressions.
38. Device matrix: iOS Safari (main risk: audio, fullscreen), Android Chrome,
    desktop Chrome/Firefox/Safari; real phones and tablets.
39. README, credits, release.

## Milestones

| | Milestone | Phases |
|---|---|---|
| M0 | Reference ready | 0 |
| M1 | Level 1 playable, with touch controls | 1, start of 2 |
| M2 | All gameplay | 2 |
| M3 | Complete game: modes, menus, music | 3, 4 |
| M4 | Mobile polish, installable PWA | 5 |
| M5 | Russian, release | 6, 7 |

## Risks

- **Executable unpacking** — if it resists, fall back to frame-by-frame
  measurement of the patched original (slower, still exact).
- **Music fidelity** — the original depended on the player's MIDI device;
  target the Windows GM synth sound. Live synthesis adds CPU load on phones
  and a SoundFont download; keep both within budget.
- **iOS Safari** quirks (audio unlock, AudioWorklet, fullscreen) — test early.

## Done so far

- Phase 0: Wine fix, unpacking/decompiling pipeline, spec chapters for levels,
  game loop, Digger, monsters, gold, diamonds/scoring, sprites, bullets,
  bonuses, menus.
- Phases 1–4: deterministic simulation at 240 ticks/s, all gameplay systems,
  Classic mode with its own sprites, original menus/dialogs/passwords/high
  scores, saved settings, sound effects, live MIDI music.
- Phase 5: touch layouts (portrait and landscape), pause button, gamepad,
  vibration, PWA (manifest, offline cache, wake lock, icons from `Digger.ico`).
- Phase 6: Russian (browser default, toggle; missing RU images assembled from
  the original RU lettering).
- Phase 7: replay regression test; menu layout measured against the original.

## Still open

- Real-device testing (iOS Safari, Android Chrome) — needs physical devices.
- Visual checks against the patched original: sack crush geometry, earth
  erosion details, exact help-page button positions.
- Original tick rate: the port uses 240 ticks/s (4 ticks per 60 Hz frame).
