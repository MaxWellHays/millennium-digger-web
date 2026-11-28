# Original game assets — not covered by the project licence

Everything in this `assets/` folder comes from **Millennium Digger: The Artful
Machine**, © 2000–2001 Alawar Entertainment: graphics, sounds, music and level
files.

- `data/` – English shareware release v1.6 (2001), file names lowercased.
- `lang/ru/` – Russian interface images from the Russian CD release v1.02 (2000).
- `extra/ru-v1.02/` – files that exist only in the Russian release v1.02.

Four Russian images in `lang/ru/interface/` (`m_style_normal`, `m_style_nonstop`,
`m_joy`, `hsc_baby`) are not in the RU release: they were assembled from
letters of the original RU buttons/headers by `tools/make_ru_art.py`.

Exception: `soundfont/TimGM6mb.sf2` is not an Alawar file; it is a GPL-2
General MIDI SoundFont used to play the music (see `soundfont/README.md`).

These files are **not** licensed under the MIT licence in the repository root,
which applies only to the port's own source code. They remain the property of
their copyright holders and are included unmodified (apart from file names and
text encoding) for preservation, so the game can keep being played.
This is a non-commercial fan project.

If you are a rights holder and want these files removed, please open an issue
in this repository.
