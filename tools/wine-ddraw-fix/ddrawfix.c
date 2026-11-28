/*
 * ddraw.dll wrapper that lets Millennium Digger render its earth under Wine.
 *
 * The game builds each earth cell by locking the same 80x40 texture surface
 * twice at once (one lock per 40x40 half). Windows allows nested locks on a
 * system-memory surface; Wine's ddraw rejects the second one, so the cell is
 * never composed and the earth stays black.
 *
 * This wrapper loads Wine's real ddraw.dll, forwards DirectDrawCreate, and
 * hooks IDirectDrawSurface{,2,3}::Lock/Unlock: the first lock maps the whole
 * surface, nested locks just return a pointer into that mapping, and the
 * surface is unlocked when the last lock is released.
 *
 * Build: see Makefile. Use: copy ddraw.dll next to Digger.exe and run with
 *   WINEDLLOVERRIDES=ddraw=n,b wine Digger.exe
 *
 * Reference tool only (not part of the web port).
 */
#define COBJMACROS
#define CINTERFACE
#include <windows.h>
#include <ddraw.h>

typedef HRESULT (WINAPI *create_fn)(GUID *, LPDIRECTDRAW *, IUnknown *);
typedef HRESULT (WINAPI *create_surface_fn)(void *, DDSURFACEDESC *, void **, IUnknown *);
typedef HRESULT (WINAPI *lock_fn)(void *, RECT *, DDSURFACEDESC *, DWORD, HANDLE);
typedef HRESULT (WINAPI *unlock_fn)(void *, void *);

/* vtable slots */
enum { SLOT_CREATE_SURFACE = 6, SLOT_LOCK = 25, SLOT_UNLOCK = 32 };

static HMODULE real_ddraw;
static create_fn real_create;

/* Original methods, per patched vtable. */
#define MAX_VTBL 8
static struct { void **vtbl; void *orig_create; } dd_vtbls[MAX_VTBL];
static struct { void **vtbl; lock_fn lock; unlock_fn unlock; } surf_vtbls[MAX_VTBL];
static int n_dd_vtbls, n_surf_vtbls;

/* Lock state, per surface interface pointer. */
#define MAX_LOCKS 64
static struct {
    void *iface;
    int count;
    DDSURFACEDESC desc; /* description of the whole-surface lock */
} locks[MAX_LOCKS];

static void patch_slot(void **vtbl, int slot, void *fn)
{
    DWORD old;
    VirtualProtect(&vtbl[slot], sizeof(void *), PAGE_EXECUTE_READWRITE, &old);
    vtbl[slot] = fn;
    VirtualProtect(&vtbl[slot], sizeof(void *), old, &old);
}

static int find_surf_vtbl(void **vtbl)
{
    for (int i = 0; i < n_surf_vtbls; i++)
        if (surf_vtbls[i].vtbl == vtbl) return i;
    return -1;
}

static int find_lock(void *iface)
{
    for (int i = 0; i < MAX_LOCKS; i++)
        if (locks[i].iface == iface) return i;
    return -1;
}

static HRESULT WINAPI hook_lock(void *iface, RECT *rect, DDSURFACEDESC *desc, DWORD flags, HANDLE h)
{
    int v = find_surf_vtbl(*(void ***)iface);
    int l = find_lock(iface);

    if (l < 0 || locks[l].count == 0) {
        DDSURFACEDESC full;
        HRESULT hr;
        if (l < 0) {
            l = find_lock(NULL);
            if (l < 0) return surf_vtbls[v].lock(iface, rect, desc, flags, h);
        }
        ZeroMemory(&full, sizeof(full));
        full.dwSize = sizeof(full);
        /* Map the whole surface so later (nested) locks can share it. */
        hr = surf_vtbls[v].lock(iface, NULL, &full, flags & ~DDLOCK_READONLY, h);
        if (FAILED(hr)) return hr;
        locks[l].iface = iface;
        locks[l].count = 0;
        locks[l].desc = full;
    }

    locks[l].count++;
    {
        DDSURFACEDESC out = locks[l].desc;
        if (rect) {
            DWORD bpp = out.ddpfPixelFormat.dwRGBBitCount / 8;
            out.lpSurface = (BYTE *)out.lpSurface + rect->top * out.lPitch + rect->left * bpp;
        }
        if (desc) {
            DWORD size = desc->dwSize ? desc->dwSize : sizeof(out);
            if (size > sizeof(out)) size = sizeof(out);
            CopyMemory(desc, &out, size);
            desc->dwSize = size;
        }
    }
    return DD_OK;
}

static HRESULT WINAPI hook_unlock(void *iface, void *data)
{
    int v = find_surf_vtbl(*(void ***)iface);
    int l = find_lock(iface);
    if (l < 0 || locks[l].count == 0)
        return surf_vtbls[v].unlock(iface, data);
    if (--locks[l].count > 0)
        return DD_OK;
    locks[l].iface = NULL;
    return surf_vtbls[v].unlock(iface, NULL);
}

static void hook_surface_vtbl(void **vtbl)
{
    if (find_surf_vtbl(vtbl) >= 0 || n_surf_vtbls >= MAX_VTBL) return;
    surf_vtbls[n_surf_vtbls].vtbl = vtbl;
    surf_vtbls[n_surf_vtbls].lock = (lock_fn)vtbl[SLOT_LOCK];
    surf_vtbls[n_surf_vtbls].unlock = (unlock_fn)vtbl[SLOT_UNLOCK];
    n_surf_vtbls++;
    patch_slot(vtbl, SLOT_LOCK, hook_lock);
    patch_slot(vtbl, SLOT_UNLOCK, hook_unlock);
}

static void hook_surface(IUnknown *surface)
{
    static const GUID *iids[] = { &IID_IDirectDrawSurface, &IID_IDirectDrawSurface2, &IID_IDirectDrawSurface3 };
    for (int i = 0; i < 3; i++) {
        IUnknown *s = NULL;
        if (SUCCEEDED(IUnknown_QueryInterface(surface, iids[i], (void **)&s)) && s) {
            hook_surface_vtbl(*(void ***)s);
            IUnknown_Release(s);
        }
    }
}

static HRESULT WINAPI hook_create_surface(void *iface, DDSURFACEDESC *desc, void **surface, IUnknown *outer)
{
    void **vtbl = *(void ***)iface;
    create_surface_fn orig = NULL;
    for (int i = 0; i < n_dd_vtbls; i++)
        if (dd_vtbls[i].vtbl == vtbl) orig = (create_surface_fn)dd_vtbls[i].orig_create;
    HRESULT hr = orig(iface, desc, surface, outer);
    if (SUCCEEDED(hr) && surface && *surface)
        hook_surface((IUnknown *)*surface);
    return hr;
}

static void hook_ddraw_vtbl(void **vtbl)
{
    for (int i = 0; i < n_dd_vtbls; i++)
        if (dd_vtbls[i].vtbl == vtbl) return;
    if (n_dd_vtbls >= MAX_VTBL) return;
    dd_vtbls[n_dd_vtbls].vtbl = vtbl;
    dd_vtbls[n_dd_vtbls].orig_create = vtbl[SLOT_CREATE_SURFACE];
    n_dd_vtbls++;
    patch_slot(vtbl, SLOT_CREATE_SURFACE, hook_create_surface);
}

static BOOL load_real(void)
{
    char path[MAX_PATH];
    if (real_ddraw) return TRUE;
    GetSystemDirectoryA(path, sizeof(path));
    lstrcatA(path, "\\ddraw.dll");
    real_ddraw = LoadLibraryA(path);
    if (!real_ddraw) return FALSE;
    real_create = (create_fn)GetProcAddress(real_ddraw, "DirectDrawCreate");
    return real_create != NULL;
}

/*
 * Reverse-engineering aid: if DIGGER_DUMP_DIR is set, write the unpacked main
 * image (image.bin, mapped at its ImageBase) and the address of every export
 * of every loaded module (exports.tsv). By the time the game calls
 * DirectDrawCreate, its packer has already unpacked it.
 */
static void dump_for_analysis(void)
{
    char dir[MAX_PATH], path[MAX_PATH];
    if (!GetEnvironmentVariableA("DIGGER_DUMP_DIR", dir, sizeof(dir))) return;

    BYTE *base = (BYTE *)GetModuleHandleA(NULL);
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    DWORD size = nt->OptionalHeader.SizeOfImage, written;
    wsprintfA(path, "%s\\image.bin", dir);
    HANDLE f = CreateFileA(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return;
    for (DWORD off = 0; off < size; off += 0x1000) {
        static BYTE zero[0x1000];
        MEMORY_BASIC_INFORMATION mbi;
        BOOL ok = VirtualQuery(base + off, &mbi, sizeof(mbi)) && mbi.State == MEM_COMMIT &&
                  !(mbi.Protect & (PAGE_NOACCESS | PAGE_GUARD));
        WriteFile(f, ok ? base + off : zero, 0x1000, &written, NULL);
    }
    CloseHandle(f);

    /* Also dump private memory regions that the image points into (the
     * packer's API redirection stubs live there). Saved as region_XXXXXXXX.bin. */
    {
        BYTE *done[64];
        int ndone = 0;
        for (DWORD off = 0; off + 4 <= size; off += 4) {
            MEMORY_BASIC_INFORMATION mbi;
            if (!VirtualQuery(base + off, &mbi, sizeof(mbi)) || mbi.State != MEM_COMMIT ||
                (mbi.Protect & (PAGE_NOACCESS | PAGE_GUARD)))
                continue;
            BYTE *p = *(BYTE **)(base + off);
            if ((DWORD_PTR)p < 0x10000 || (p >= base && p < base + size)) continue;
            if (!VirtualQuery(p, &mbi, sizeof(mbi)) || mbi.State != MEM_COMMIT || mbi.Type == MEM_IMAGE ||
                (mbi.Protect & (PAGE_NOACCESS | PAGE_GUARD)))
                continue;
            /* only regions referenced from the import table area */
            if (off < 0x7f000 || off >= 0x81000) continue;
            BYTE *rb = (BYTE *)mbi.AllocationBase;
            int seen = 0;
            for (int i = 0; i < ndone; i++) seen |= done[i] == rb;
            if (seen || ndone >= 64) continue;
            done[ndone++] = rb;
            /* dump the whole allocation */
            BYTE *q = rb;
            wsprintfA(path, "%s\\region_%08lx.bin", dir, (unsigned long)(DWORD_PTR)rb);
            HANDLE rf = CreateFileA(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
            if (rf == INVALID_HANDLE_VALUE) continue;
            while (VirtualQuery(q, &mbi, sizeof(mbi)) && mbi.AllocationBase == rb) {
                if (mbi.State == MEM_COMMIT && !(mbi.Protect & (PAGE_NOACCESS | PAGE_GUARD)))
                    WriteFile(rf, q, mbi.RegionSize, &written, NULL);
                else
                    for (SIZE_T z = 0; z < mbi.RegionSize; z += 0x1000) {
                        static BYTE zero[0x1000];
                        WriteFile(rf, zero, 0x1000, &written, NULL);
                    }
                q += mbi.RegionSize;
            }
            CloseHandle(rf);
        }
    }

    wsprintfA(path, "%s\\exports.tsv", dir);
    f = CreateFileA(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return;
    /* Walk the address space and parse every mapped PE image. */
    BYTE *addr = NULL;
    MEMORY_BASIC_INFORMATION mbi;
    while (VirtualQuery(addr, &mbi, sizeof(mbi))) {
        BYTE *m = (BYTE *)mbi.AllocationBase;
        if (m == mbi.BaseAddress && mbi.State == MEM_COMMIT && mbi.Type == MEM_IMAGE && m != base &&
            ((IMAGE_DOS_HEADER *)m)->e_magic == IMAGE_DOS_SIGNATURE) {
            IMAGE_NT_HEADERS *mn = (IMAGE_NT_HEADERS *)(m + ((IMAGE_DOS_HEADER *)m)->e_lfanew);
            IMAGE_DATA_DIRECTORY dd = mn->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_EXPORT];
            if (mn->Signature == IMAGE_NT_SIGNATURE && dd.VirtualAddress) {
                IMAGE_EXPORT_DIRECTORY *ed = (IMAGE_EXPORT_DIRECTORY *)(m + dd.VirtualAddress);
                DWORD *funcs = (DWORD *)(m + ed->AddressOfFunctions);
                DWORD *names = (DWORD *)(m + ed->AddressOfNames);
                WORD *ords = (WORD *)(m + ed->AddressOfNameOrdinals);
                const char *dll = (const char *)(m + ed->Name);
                for (DWORD i = 0; i < ed->NumberOfNames; i++) {
                    DWORD rva = funcs[ords[i]];
                    if (rva >= dd.VirtualAddress && rva < dd.VirtualAddress + dd.Size) continue;
                    char line[512];
                    int n = wsprintfA(line, "0x%08lx\t%s!%s\n", (unsigned long)(DWORD_PTR)(m + rva), dll,
                                      (const char *)(m + names[i]));
                    WriteFile(f, line, n, &written, NULL);
                }
            }
        }
        addr = (BYTE *)mbi.BaseAddress + mbi.RegionSize;
        if ((DWORD_PTR)addr >= 0x7fff0000) break;
    }
    CloseHandle(f);
}

HRESULT WINAPI DirectDrawCreate(GUID *guid, LPDIRECTDRAW *dd, IUnknown *outer)
{
    static BOOL dumped;
    if (!dumped) { dumped = TRUE; dump_for_analysis(); }
    if (!load_real()) return DDERR_GENERIC;
    HRESULT hr = real_create(guid, dd, outer);
    if (SUCCEEDED(hr) && dd && *dd) {
        static const GUID *iids[] = { &IID_IDirectDraw, &IID_IDirectDraw2, &IID_IDirectDraw4 };
        for (int i = 0; i < 3; i++) {
            IUnknown *d = NULL;
            if (SUCCEEDED(IUnknown_QueryInterface((IUnknown *)*dd, iids[i], (void **)&d)) && d) {
                hook_ddraw_vtbl(*(void ***)d);
                IUnknown_Release(d);
            }
        }
    }
    return hr;
}

BOOL WINAPI DllMain(HINSTANCE inst, DWORD reason, void *reserved)
{
    (void)inst; (void)reason; (void)reserved;
    return TRUE;
}
