# Builds the Wine reference fix (32-bit Windows DLL). Requires mingw-w64-gcc.
CC = i686-w64-mingw32-gcc
CFLAGS = -O2 -Wall -Wextra -std=c99

ddraw.dll: ddrawfix.c ddraw.def
	$(CC) $(CFLAGS) -shared -o $@ ddrawfix.c ddraw.def -ldxguid -luuid -static-libgcc -Wl,--kill-at -s

clean:
	rm -f ddraw.dll
