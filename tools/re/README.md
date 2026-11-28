# Reverse-engineering pipeline (reference only)

Recovers readable code from the packed v1.6 `Digger.exe` so game rules can be
documented in `docs/spec/`. Outputs (dumps, decompiled C) are **not** committed:
they are derived from Alawar's copyrighted program.

1. Build `tools/wine-ddraw-fix` and copy `ddraw.dll` next to the v1.6 `Digger.exe`.
2. Run the game with a dump directory; click "Start" on the nag screen
   (the dump happens when the game initialises DirectDraw, after unpacking):
   ```sh
   DIGGER_DUMP_DIR='Z:\path\to\out' WINEDLLOVERRIDES=ddraw=n,b wine Digger.exe
   ```
   This writes `image.bin` (unpacked image at 0x400000), `exports.tsv` (every
   loaded DLL export address) and `region_*.bin` (the packer's import stubs).
3. Rebuild a loadable PE and resolve imports (the packer redirects them through
   stubs that run the first stolen instruction, then `push target; ret`):
   ```sh
   python3 -I tools/re/fix_dump.py out/image.bin out/exports.tsv out/digger_v16.exe out/iat.tsv
   ```
4. Decompile with Ghidra (headless; label imports, decompile all functions):
   ```sh
   analyzeHeadless out/proj digger -import out/digger_v16.exe \
     -processor x86:LE:32:default -cspec windows \
     -scriptPath tools/re/ghidra -postScript ExportDigger.java out/iat.tsv out/digger_v16.c
   ```
   Run it under the machine's memory cap (`systemd-run --user --scope -p MemoryMax=10G ...`).

Result for v1.6: 2527 functions, 259/271 imports named (the remaining 12 are
packer-emulated kernel32 helpers). The program is Borland C++ Builder; game
code sits around 0x401000–0x466000 next to the VCL runtime.
