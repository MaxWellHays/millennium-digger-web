# Millennium Digger — web port

A browser (WebAssembly) port of **Millennium Digger: The Artful Machine**
(Alawar Entertainment, 2000–2001), a Windows remake of the classic *Digger*.
The goal is to play it in any modern browser, including phones and tablets,
in English (default) or Russian.

**Play:** https://maxwellhays.github.io/millennium-digger-web/

This is a reimplementation in Rust ([macroquad](https://github.com/not-fl3/macroquad))
compiled to WebAssembly, not an emulator. It uses the original game's
graphics, sounds, music and levels.

## Status

- [x] Original level format, earth/tunnel rendering and digging
- [x] Digger, monsters (common, digger, weak, gunner), gold sacks, grenade gun
- [x] All nine bonuses, scoring, lives, Classic / Baby / Cool modes
- [x] Original HUD, menus, help, dialogs, level passwords (compatible with the original), high scores
- [x] Sound effects and live MIDI music (synthesized in the browser)
- [x] Touch controls (portrait: below the game, landscape: on the sides), keyboard, gamepad
- [x] English and Russian
- [x] Installable app (PWA): offline play, home-screen icon, screen stays awake
- [ ] Testing on real phones and tablets (iOS Safari, Android Chrome)
- [ ] Remaining checks against the original (see `docs/spec/` open questions)

Controls: arrows move, Ctrl/Space fires, Esc opens the exit dialog, P pauses,
L switches the language on the main menu.

See [docs/ROADMAP.md](docs/ROADMAP.md) for the full plan.

## Building

Requires Rust with the `wasm32-unknown-unknown` target.

```sh
cargo run                         # native window (for development)
tools/build-web.sh                # web build into dist/ (add --release for optimised)
python3 -m http.server -d dist 8080
```

## Assets

`assets/data/` is the data folder of the English shareware release v1.6 (2001),
with all file names lowercased (web servers are case-sensitive).
`assets/lang/ru/` holds the Russian versions of the interface images from the
Russian CD release v1.02 (2000). `assets/extra/ru-v1.02/` keeps files that
exist only in the Russian release, for reference.

## Licence and copyright

- **Source code** (everything outside `assets/`): MIT licence, see [`LICENSE`](LICENSE).
- **Game assets** (`assets/`): Millennium Digger © 2000–2001 Alawar Entertainment.
  They are **not** covered by the MIT licence; see [`assets/NOTICE.md`](assets/NOTICE.md).

Original team: Andrey Elyseev (manager), Rustam Faizullin (programming),
Bulat Dautov (graphics). This is a non-commercial fan project.
