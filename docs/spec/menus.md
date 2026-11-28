# Menus, dialogs, passwords, high scores

Source: decompiled v1.6 menu builder (`FUN_004043b8`/`FUN_00404ba4` calls),
`fn_password_decode`, `digger.ini`.

## Layout

Menus use the original 640×480 frame with `m_fon.bmp` behind them. Buttons
(`m_*.bmp`, 300×80 = normal half above, highlighted half below) are drawn at
x = 170, y = `menu_y0 + 50·i` with `menu_y0` = 120 (`digger.ini [menu]`).

| Menu | Items |
|---|---|
| Main | New Game, Level Password, High Scores, Options, Help, Register*, Quit |
| New Game | Baby, Cool, Classic, Return |
| High Scores | Baby, Cool, Classic, Return |
| Options | Audio, Video, Game Settings, Return |
| Audio | Sound (slider), Music (slider), Return |
| Video | Window mode / Full screen (640, 800), Brightness (slider), Return |
| Game settings | Normal style ✓, Non-stop style ✓, Game speed (slider), Joystick, Return |

\* Register is the shareware screen; the port leaves it out (roadmap: About).
Sliders: `m_scrl.bmp` bar with the `m_scrl_sdv.bmp` knob; checks `m_check.bmp`.
Sounds: `m_select` on moving the selection, `m_click` on activation.

Help: five pages `m_fon_help1..5` with prev / ok / next buttons.

## Dialogs (300×200, over the game)

`qmf_pause`, `qmf_exit_game2` (+ `qm_yes` / `qm_no`), `qmf_level_complete`,
`qmf_game_over`, `qmf_enter_name` (440×200, name at (34, 87), max 17 chars),
`qmf_inc_pasword` (wrong password), password panel `m_fon_password`.
Fonts: `alp1`/`alp2` (A–Z, 22×26) and `digit1`/`digit2` (0–9).

## Level passwords

Five bytes, each written as one letter `G`–`Z` (its own code) or two hex
digits. With `k` = byte 4 and `s = (b0^k) + (b1^k)` (8-bit):

- level = `b2 ^ k ^ s`
- `b3 ^ k ^ s` = `lives << 2 | mode` (mode as `g_game_mode`)
- score = `((b0^k) << 8 | (b1^k)) × 25`
- valid when `(s + level + (b3^k^s)) & 0xff == k ^ s`

The checksum determines `k`, so encoding is deterministic (`src/password.rs`).
The port shows the next level's password in the level-complete dialog.

## High scores

One table per mode (Baby, Cool, Classic), 10 entries of name + score; headers
`hsc_baby`, `hsc_cool`, `hsc_classic` on `m_fon_highscores`.
(The original stores them in `digger.rec`; the port uses browser storage.)
