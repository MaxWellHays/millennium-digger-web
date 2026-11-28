# Wine fix for the original game (reference tool)

Under Wine the original game draws no earth: it locks the same texture surface
twice at once (once per 40x40 half) to compose each earth cell, which Windows
allows but Wine's ddraw rejects. This wrapper `ddraw.dll` forwards to Wine's
real ddraw and makes nested `Lock`/`Unlock` calls share a single mapping.

It exists only so the original can be run as a pixel-exact reference while
porting; it is not part of the web build.

```sh
make                                   # needs mingw-w64-gcc
cp ddraw.dll /path/to/game/            # next to Digger.exe
WINEDLLOVERRIDES=ddraw=n,b wine Digger.exe
```

Music needs a MIDI synth for Wine, e.g. FluidSynth with a General MIDI
SoundFont connected to the "Midi Through" ALSA port.
