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

HRESULT WINAPI DirectDrawCreate(GUID *guid, LPDIRECTDRAW *dd, IUnknown *outer)
{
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
