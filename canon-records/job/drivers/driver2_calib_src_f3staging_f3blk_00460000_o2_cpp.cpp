// Phase 2 harness: canon-side driver (VS2005, x86).
// Links one canon unit .obj + generated stubs.obj + real CRT (/MT).
// Reads stubmap.txt + cases.txt, executes cases, writes results_canon.txt.
//
// All mutable driver state lives in a VirtualAlloc'd arena so that page
// snapshots of {stub BSS, TLS block, image writable sections, fixture arena}
// contain only target-code effects.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

extern "C" char _harness_data_base;            // stub BSS start (image addr)
extern "C" char _harness_tls_base;             // stub TLS template start (image addr)
extern "C" unsigned long _tls_index;

// ---------------------------------------------------------------- arena
static const size_t ARENA_SIZE = 64u << 20;
static const size_t LOG_OFF = 0;               // 256 KB of event records
static const size_t LOG_MAX = 5000;
static const size_t STATE_OFF = 256u << 10;
static const size_t SNAP1_OFF = 1u << 20;
static const size_t SNAP2_OFF = 21u << 20;
static const size_t SNAP_CAP = 20u << 20;
static const size_t FIX_OFF = 44u << 20;       // fixture area (diffed)
static const size_t FIX_SIZE = 4u << 20;
static const size_t NAMESTR_OFF = 8192;        // name-string scratch in fixture
static char* g_arena;

struct EvRec {
    unsigned id, ecx_v, edx_v, args[8];
};
static EvRec* g_log;                            // in arena
static int g_armed;                             // 0 until main() finishes init
struct State {
    int log_count, log_overflow;                // offsets 0, 4
    unsigned ret_eax, ret_edx;                  // 8, 12
    double ret_f64;                             // 16
    int ret_use_fpu;                            // 24
    int ret_pop;                                // 28: callee-clean bytes
    unsigned scratch;                           // 32: return-address stash
};
static State g_state0;
static State* g_st = &g_state0;

// ---------------------------------------------------------------- entry
// The stub BSS symbols are absolute (0x20000000+); the region must exist
// before mainCRTStartup runs the canon static initializers, hence a
// custom entry point.
#define WATCH_BASE 0x20000000
#define WATCH_RESERVE (256u << 20)
#define WATCH_COMMIT_INIT (64u << 20)
extern "C" void mainCRTStartup(void);
static void entry_fail(const char* msg) {
    HANDLE h = GetStdHandle(STD_ERROR_HANDLE);
    if (h && h != INVALID_HANDLE_VALUE) {
        DWORD w; WriteFile(h, msg, (DWORD)strlen(msg), &w, 0);
    }
    ExitProcess(3);
}
extern "C" void harness_entry(void) {
    void* p = VirtualAlloc((void*)WATCH_BASE, WATCH_RESERVE,
                           MEM_RESERVE | MEM_WRITE_WATCH, PAGE_READWRITE);
    if (!p) entry_fail("watch reserve failed\n");
    void* q = VirtualAlloc((void*)WATCH_BASE, WATCH_COMMIT_INIT,
                           MEM_COMMIT, PAGE_READWRITE);
    if (!q) entry_fail("watch commit failed\n");
    mainCRTStartup();
}

// ---------------------------------------------------------------- stubmap
struct FuncEnt { int retbytes; char* name; };
struct DataEnt { char* name; unsigned off; char* addr; int is_tls; };
static FuncEnt* g_funcs; static int g_nfuncs;
static DataEnt* g_datas; static int g_ndatas;   // D and I kinds
static DataEnt* g_tlss; static int g_ntlss;     // T kind
static size_t g_bss_size, g_tls_tmpl_size;
static int* g_stubret_eax;                      // per-id overrides, -1 = default
static int* g_stubret_edx;
static double* g_stubret_f64;
static char* g_stubret_usefpu;

static char* xstrdup(const char* s) {
    size_t n = strlen(s) + 1; char* p = (char*)malloc(n); memcpy(p, s, n); return p;
}

static int load_stubmap(const char* path) {
    FILE* f = fopen(path, "r");
    if (!f) return 0;
    int capf = 65536, capd = 65536, capt = 65536;
    g_funcs = (FuncEnt*)calloc(capf, sizeof(FuncEnt));
    g_datas = (DataEnt*)calloc(capd, sizeof(DataEnt));
    g_tlss = (DataEnt*)calloc(capt, sizeof(DataEnt));
    char line[4096];
    while (fgets(line, sizeof(line), f)) {
        if (line[0] == 'F') {
            int id; char rb[16], name[3800];
            if (sscanf(line, "F %d %15s %3800s", &id, rb, name) == 3) {
                if (id >= g_nfuncs) g_nfuncs = id + 1;
                g_funcs[id].retbytes = (rb[0] == '?') ? -1 : atoi(rb);
                g_funcs[id].name = xstrdup(name);
            }
        } else if (line[0] == 'D') {
            unsigned off; char name[3800];
            if (sscanf(line + 1, "%u %3800s", &off, name) == 2 && g_ndatas < capd) {
                g_datas[g_ndatas].name = xstrdup(name);
                g_datas[g_ndatas].off = off;
                g_datas[g_ndatas].addr = &_harness_data_base + off;
                g_datas[g_ndatas].is_tls = 0;
                g_ndatas++;
            }
        } else if (line[0] == 'I') {
            // imp cells live in the stubs .data, pre-initialized by the
            // linker to the trap stub address; the driver never maps
            // them (canon code reads the cell directly).
        } else if (line[0] == 'T') {
            unsigned off; char name[3800];
            if (sscanf(line + 1, "%u %3800s", &off, name) == 2 && g_ntlss < capt) {
                g_tlss[g_ntlss].name = xstrdup(name);
                g_tlss[g_ntlss].off = off;
                g_tlss[g_ntlss].is_tls = 1;
                g_ntlss++;
            }
        } else if (line[0] == 'A') {
            char which[16]; unsigned n;
            if (sscanf(line, "A %15s %u", which, &n) == 2) {
                if (!strcmp(which, "bss")) g_bss_size = n;
                else g_tls_tmpl_size = n;
            }
        }
    }
    fclose(f);
    g_stubret_eax = (int*)malloc(sizeof(int) * (g_nfuncs + 8));
    g_stubret_edx = (int*)malloc(sizeof(int) * (g_nfuncs + 8));
    g_stubret_f64 = (double*)malloc(sizeof(double) * (g_nfuncs + 8));
    g_stubret_usefpu = (char*)calloc(g_nfuncs + 8, 1);
    for (int i = 0; i < g_nfuncs + 8; i++) { g_stubret_eax[i] = -1; g_stubret_edx[i] = -1; }
    return 1;
}

static DataEnt* find_data(const char* name, int tls) {
    DataEnt* arr = tls ? g_tlss : g_datas;
    int n = tls ? g_ntlss : g_ndatas;
    for (int i = 0; i < n; i++) if (!strcmp(arr[i].name, name)) return &arr[i];
    return 0;
}

// TLS runtime addressing (main thread block).
static char* tls_block_base() {
    void** arr;
    __asm { mov eax, dword ptr fs:[0x2C] }
    __asm { mov arr, eax }
    return (char*)arr[_tls_index];
}
static size_t tls_template_total;   // whole .tls template size of the image
static size_t tls_anchor_off;       // anchor's offset inside the template
static void init_tls_geometry() {
    char* base = (char*)GetModuleHandleA(NULL);
    IMAGE_DOS_HEADER* dos = (IMAGE_DOS_HEADER*)base;
    IMAGE_NT_HEADERS* nt = (IMAGE_NT_HEADERS*)(base + dos->e_lfanew);
    IMAGE_DATA_DIRECTORY* dd = &nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_TLS];
    if (dd->VirtualAddress) {
        IMAGE_TLS_DIRECTORY* tls = (IMAGE_TLS_DIRECTORY*)(base + dd->VirtualAddress);
        tls_template_total = (size_t)(tls->EndAddressOfRawData - tls->StartAddressOfRawData);
        tls_anchor_off = (size_t)(&_harness_tls_base - (char*)tls->StartAddressOfRawData);
    }
}
static char* tls_addr(DataEnt* e) {
    return tls_block_base() + tls_anchor_off + e->off;
}

// ---------------------------------------------------------------- stub core
#ifdef STUBTRACE
static void stubtrace(int id) {
    static HANDLE hf = 0;
    if (!hf) {
        hf = CreateFileA("stubtrace.txt", GENERIC_WRITE, FILE_SHARE_READ,
                         0, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, 0);
        if (hf == INVALID_HANDLE_VALUE) hf = 0;
    }
    if (hf) {
        char buf[16]; int n = 0; unsigned v = (unsigned)id;
        char tmp[12]; int tn = 0;
        if (!v) tmp[tn++] = '0';
        while (v) { tmp[tn++] = (char)('0' + v % 10); v /= 10; }
        while (tn) buf[n++] = tmp[--tn];
        buf[n++] = '\n';
        DWORD w; WriteFile(hf, buf, n, &w, 0); FlushFileBuffers(hf);
    }
}
#endif
extern "C" void __cdecl stub_log(int id, unsigned ecx_v, unsigned edx_v, unsigned* args) {
#ifdef STUBTRACE
    stubtrace(id);
#endif
    if (!g_armed) {
        // CRT startup (canon static initializers) reaches stubs before
        // main(): answer with benign defaults, log nothing.
        g_st->ret_eax = 0; g_st->ret_edx = 0;
        g_st->ret_use_fpu = 0; g_st->ret_pop = 0;
        return;
    }
    if (g_st->log_count < (int)LOG_MAX) {
        EvRec* r = &g_log[g_st->log_count++];
        r->id = (unsigned)id; r->ecx_v = ecx_v; r->edx_v = edx_v;
        for (int i = 0; i < 8; i++) r->args[i] = args[i];
    } else {
        g_st->log_overflow = 1;
    }
    g_st->ret_eax = (g_stubret_eax[id] >= 0) ? (unsigned)g_stubret_eax[id] : 0;
    g_st->ret_edx = (g_stubret_edx[id] >= 0) ? (unsigned)g_stubret_edx[id] : 0;
    g_st->ret_use_fpu = g_stubret_usefpu[id] ? 1 : 0;
    g_st->ret_f64 = g_stubret_f64[id];
    int rb = (id < g_nfuncs) ? g_funcs[id].retbytes : 0;
    g_st->ret_pop = (rb > 0) ? rb : 0;
}

// Entry shape: stub code did `push id; jmp harness_stub_handler`, so at
// entry the stack is [id][retaddr][args...]. We preserve all registers,
// log, then synthesize the callee's return (EAX/EDX/ST0 + callee clean).
extern "C" __declspec(naked) void harness_stub_handler() {
    __asm {
        pushad
        // pushad frame: edi0 esi4 ebp8 esp12 ebx16 edx20 ecx24 eax28; id@32, args@40
        mov eax, dword ptr [esp+32]
        mov ecx, dword ptr [esp+24]
        mov edx, dword ptr [esp+20]
        lea ebx, dword ptr [esp+40]
        push ebx
        push edx
        push ecx
        push eax
        call stub_log
        add esp, 16
        popad
        mov ecx, g_st
        mov eax, dword ptr [ecx+8]        // ret_eax
        mov edx, dword ptr [esp+4]        // return address (temp via edx)
        mov dword ptr [ecx+32], edx       // scratch = retaddr
        mov edx, dword ptr [ecx+12]       // ret_edx
        cmp dword ptr [ecx+24], 0         // ret_use_fpu
        je nofpu
        fld qword ptr [ecx+16]            // ret_f64 -> ST0
    nofpu:
        add esp, 8                        // drop id + retaddr slot
        add esp, dword ptr [ecx+28]       // callee-clean ret_pop bytes
        jmp dword ptr [ecx+32]            // return to caller
    }
}

// ---------------------------------------------------------------- snapshots
// Two region kinds:
//  - WATCH regions (stub BSS, fixture arena): the memory itself is
//    MEM_WRITE_WATCH; snapshots copy only dirty pages.
//  - FULL regions (TLS block, image canon pages): copied whole.
struct Region { const char* name; char* base; size_t size; int watch; size_t snap_off; };
static Region g_regions[64];
static int g_nregions;
static size_t g_snap_total;

#define MAXPAGES 16384
static void** g_pgaddr;      // scratch: page address lists (in the arena)
static unsigned* g_pglist;   // scratch: page index lists

struct WatchState {
    unsigned* prep; unsigned nprep;
    unsigned* run; unsigned nrun;
};
static WatchState g_wstate[64];
static int g_cur_fill = -1;  // fill byte the watch regions are known to hold

// ---- link MAP canon-page filtering (task: image .data tracking) ----
static unsigned* g_noncanon; static int g_nnoncanon;
static int cmp_unsigned(const void* a, const void* b) {
    unsigned x = *(const unsigned*)a, y = *(const unsigned*)b;
    return (x < y) ? -1 : (x > y) ? 1 : 0;
}
static int page_has_noncanon(unsigned page_va) {
    // binary search for any noncanon address in [page_va, page_va+4096)
    int lo = 0, hi = g_nnoncanon;
    while (lo < hi) { int mid = (lo + hi) / 2; if (g_noncanon[mid] < page_va) lo = mid + 1; else hi = mid; }
    return lo < g_nnoncanon && g_noncanon[lo] < page_va + 4096;
}
static void load_map_filter(const char* map_path, const char* unit_obj) {
    FILE* f = fopen(map_path, "r");
    if (!f) { fprintf(stderr, "map open failed: %s\n", map_path); return; }
    static unsigned buf[1 << 19];
    int n = 0;
    unsigned preferred = 0x400000;
    char line[2048];
    char unit_base[256];
    { const char* s = strrchr(unit_obj, '\\'); s = s ? s + 1 : unit_obj;
      strncpy(unit_base, s, sizeof(unit_base) - 1); unit_base[sizeof(unit_base) - 1] = 0; }
    while (fgets(line, sizeof(line), f)) {
        unsigned pref;
        if (sscanf(line, " Preferred load address is %x", &pref) == 1) { preferred = pref; continue; }
        unsigned seg, off, addr; char name[1024], obj[1024], flag[8];
        int got = sscanf(line, " %x:%x %1023s %x %7s %1023s", &seg, &off, name, &addr, flag, obj);
        if (got < 6) continue;
        const char* ob = strrchr(obj, ':'); ob = ob ? ob + 1 : obj;
        const char* ob2 = strrchr(ob, '\\'); ob2 = ob2 ? ob2 + 1 : ob;
        if (_stricmp(ob2, unit_base) != 0 && n < (int)(sizeof(buf) / sizeof(buf[0])))
            buf[n++] = addr - preferred;  // store RVA
    }
    fclose(f);
    qsort(buf, n, sizeof(unsigned), cmp_unsigned);
    g_noncanon = (unsigned*)malloc((n ? n : 1) * sizeof(unsigned));
    memcpy(g_noncanon, buf, n * sizeof(unsigned));
    g_nnoncanon = n;
    fprintf(stderr, "map filter: %d noncanon symbols, unit=%s\n", n, unit_base);
}

static const char* g_map_path; static const char* g_unit_obj;

static void build_regions() {
    g_nregions = 0;
    // watch: stub BSS (absolute symbols at WATCH_BASE)
    g_regions[g_nregions].name = "bss";
    g_regions[g_nregions].base = &_harness_data_base;
    g_regions[g_nregions].size = g_bss_size;
    g_regions[g_nregions].watch = 1;
    g_nregions++;
    // full: TLS block
    g_regions[g_nregions].name = "tls";
    g_regions[g_nregions].base = tls_block_base();
    g_regions[g_nregions].size = tls_template_total;
    g_regions[g_nregions].watch = 0;
    g_nregions++;
    // full: image writable sections (canon pages only when a MAP is given)
    char* base = (char*)GetModuleHandleA(NULL);
    IMAGE_DOS_HEADER* dos = (IMAGE_DOS_HEADER*)base;
    IMAGE_NT_HEADERS* nt = (IMAGE_NT_HEADERS*)(base + dos->e_lfanew);
    IMAGE_SECTION_HEADER* sec = IMAGE_FIRST_SECTION(nt);
    if (g_map_path) load_map_filter(g_map_path, g_unit_obj);
    for (int i = 0; i < nt->FileHeader.NumberOfSections; i++, sec++) {
        if (!(sec->Characteristics & IMAGE_SCN_MEM_WRITE)) continue;
        char* sb = base + sec->VirtualAddress;
        size_t ss = sec->Misc.VirtualSize;
        char nm[16]; memcpy(nm, sec->Name, 8); nm[8] = 0;
        if (!g_map_path) {
            if (sb <= &_harness_data_base && &_harness_data_base < sb + ss) continue;
            if (sb <= &_harness_tls_base && &_harness_tls_base < sb + ss) continue;
            g_regions[g_nregions].name = xstrdup(nm);
            g_regions[g_nregions].base = sb;
            g_regions[g_nregions].size = ss;
            g_regions[g_nregions].watch = 0;
            g_nregions++;
            continue;
        }
        // tracked runs: pages with no noncanon symbol
        size_t p0 = (size_t)sec->VirtualAddress & ~4095u;
        size_t p1 = ((size_t)sec->VirtualAddress + ss + 4095) & ~4095u;
        size_t run_start = 0; int in_run = 0;
        for (size_t p = p0; p < p1; p += 4096) {
            int tracked = !page_has_noncanon((unsigned)p);
            if (tracked && !in_run) { run_start = p; in_run = 1; }
            if ((!tracked || p + 4096 >= p1) && in_run) {
                size_t rend = tracked ? p + 4096 : p;
                g_regions[g_nregions].name = xstrdup(nm);
                g_regions[g_nregions].base = base + run_start;
                g_regions[g_nregions].size = rend - run_start;
                g_regions[g_nregions].watch = 0;
                g_nregions++;
                in_run = 0;
            }
        }
    }
    // watch: fixture arena
    g_regions[g_nregions].name = "arena";
    g_regions[g_nregions].base = g_arena + FIX_OFF;
    g_regions[g_nregions].size = FIX_SIZE;
    g_regions[g_nregions].watch = 1;
    g_nregions++;
    g_snap_total = 0;
    for (int i = 0; i < g_nregions; i++) {
        g_regions[i].snap_off = g_snap_total;
        g_snap_total += g_regions[i].size;
        g_wstate[i].prep = 0; g_wstate[i].nprep = 0;
        g_wstate[i].run = 0; g_wstate[i].nrun = 0;
    }
}

static void snapshot_full(char* dst) {
    for (int i = 0; i < g_nregions; i++) {
        if (g_regions[i].watch) continue;
        memcpy(dst + g_regions[i].snap_off, g_regions[i].base, g_regions[i].size);
    }
}

static FILE* g_out;
// ---- write-watch helpers ----
static unsigned watch_dirty(Region* rg, int reset, unsigned* out_pages) {
    ULONG_PTR count = MAXPAGES;
    ULONG gran;
    DWORD flags = reset ? WRITE_WATCH_FLAG_RESET : 0;
    // NOTE: on this OS (WoW64) GetWriteWatch fills count/addresses
    // correctly but returns FALSE with GetLastError()==0 (measured with
    // a standalone probe, wwtest.cpp). Trust the outputs, not the
    // return value; only an over-capacity count is a real failure.
    (void)GetWriteWatch(flags, rg->base, rg->size, g_pgaddr, &count, &gran);
    if (count > MAXPAGES)
        return 0;
    for (ULONG_PTR k = 0; k < count; k++)
        out_pages[k] = (unsigned)(((char*)g_pgaddr[k] - rg->base) / 4096);
    return (unsigned)count;
}
static unsigned* pg_scratch(int idx) { return g_pglist + (size_t)idx * MAXPAGES; }
static int watch_ordinal(int region_idx) {
    int w = 0;
    for (int i = 0; i < region_idx; i++) if (g_regions[i].watch) w++;
    return w;
}

// CASE start: restore the fill state in both watch regions.
static void watch_fill(int fill) {
    for (int i = 0; i < g_nregions; i++) {
        Region* rg = &g_regions[i];
        if (!rg->watch) continue;
        if (g_cur_fill != fill) {
            memset(rg->base, fill, rg->size);
        } else {
            unsigned* pages = pg_scratch(6);
            unsigned n = watch_dirty(rg, 1, pages);
            for (unsigned k = 0; k < n; k++)
                memset(rg->base + (size_t)pages[k] * 4096, fill, 4096);
        }
        ResetWriteWatch(rg->base, rg->size);
    }
    g_cur_fill = fill;
}
// After prep: record prep-dirtied pages and copy them into snapA.
static void watch_prep_scan(char* snapA) {
    for (int i = 0; i < g_nregions; i++) {
        Region* rg = &g_regions[i];
        if (!rg->watch) continue;
        WatchState* ws = &g_wstate[i];
        ws->prep = pg_scratch(watch_ordinal(i));
        ws->nprep = watch_dirty(rg, 0, ws->prep);
        for (unsigned k = 0; k < ws->nprep; k++)
            memcpy(snapA + rg->snap_off + (size_t)ws->prep[k] * 4096,
                   rg->base + (size_t)ws->prep[k] * 4096, 4096);
    }
}
// After the run: collect all dirtied pages, copy into snapB, and fill
// snapA for pages the prep did not touch (their pre-run content is the
// fill byte everywhere by the watch_fill invariant). The dirty set is
// NOT reset here: the next case's watch_fill consumes it to restore
// the fill state page by page.
static void watch_run_scan(char* snapA, char* snapB) {
    for (int i = 0; i < g_nregions; i++) {
        Region* rg = &g_regions[i];
        if (!rg->watch) continue;
        WatchState* ws = &g_wstate[i];
        ws->run = pg_scratch(3 + watch_ordinal(i));
        ws->nrun = watch_dirty(rg, 0, ws->run);
        for (unsigned k = 0; k < ws->nrun; k++) {
            unsigned pg = ws->run[k];
            memcpy(snapB + rg->snap_off + (size_t)pg * 4096,
                   rg->base + (size_t)pg * 4096, 4096);
            int in_prep = 0;
            for (unsigned j = 0; j < ws->nprep; j++)
                if (ws->prep[j] == pg) { in_prep = 1; break; }
            if (!in_prep)
                memset(snapA + rg->snap_off + (size_t)pg * 4096, g_cur_fill, 4096);
        }
    }
}
static void emit_diff_region(Region* rg, const unsigned char* a, const unsigned char* b) {
    size_t total = 0; size_t i = 0; int runs = 0;
    while (i < rg->size) {
        if (a[i] == b[i]) { i++; continue; }
        size_t start = i;
        while (i < rg->size && a[i] != b[i]) i++;
        total += i - start;
        if (runs < 200) {
            char hex[97]; size_t hn = (i - start < 32) ? (i - start) : 32;
            for (size_t k = 0; k < hn; k++) sprintf(hex + k * 3, "%02x ", b[start + k]);
            hex[hn * 3] = 0;
            fprintf(g_out, "WR %s %u %u %s\n", rg->name, (unsigned)start,
                    (unsigned)(i - start), hex);
        }
        runs++;
    }
    if (total) fprintf(g_out, "WRSUM %s %u %d\n", rg->name, (unsigned)total, runs);
}
static void emit_diff_watch(Region* rg, WatchState* ws, const char* snapA, const char* snapB) {
    for (unsigned k = 0; k < ws->nrun; k++) {
        unsigned pg = ws->run[k];
        const unsigned char* a = (const unsigned char*)snapA + rg->snap_off + (size_t)pg * 4096;
        const unsigned char* b = (const unsigned char*)snapB + rg->snap_off + (size_t)pg * 4096;
        size_t total = 0; size_t i = 0; int runs = 0;
        while (i < 4096) {
            if (a[i] == b[i]) { i++; continue; }
            size_t start = i;
            while (i < 4096 && a[i] != b[i]) i++;
            total += i - start;
            if (runs < 200) {
                char hex[97]; size_t hn = (i - start < 32) ? (i - start) : 32;
                for (size_t h = 0; h < hn; h++) sprintf(hex + h * 3, "%02x ", b[start + h]);
                hex[hn * 3] = 0;
                fprintf(g_out, "WR %s %u %u %s\n", rg->name,
                        (unsigned)((size_t)pg * 4096 + start),
                        (unsigned)(i - start), hex);
            }
            runs++;
        }
        if (total) fprintf(g_out, "WRSUM %s %u %d\n", rg->name, (unsigned)total, runs);
    }
}
static void emit_all_diffs(const char* snapA, const char* snapB) {
    for (int i = 0; i < g_nregions; i++) {
        Region* rg = &g_regions[i];
        if (rg->watch) emit_diff_watch(rg, &g_wstate[i], snapA, snapB);
        else emit_diff_region(rg, (const unsigned char*)snapA + rg->snap_off,
                              (const unsigned char*)snapB + rg->snap_off);
    }
}

// pointer normalization for event args / diffs
static void fmt_ptr(char* out, unsigned v) {
    char* p = (char*)(size_t)v;
    if (p >= &_harness_data_base && p < &_harness_data_base + (ptrdiff_t)g_bss_size) {
        sprintf(out, "BSS+%u", (unsigned)(p - &_harness_data_base)); return;
    }
    char* tb = tls_block_base();
    if (p >= tb && p < tb + (ptrdiff_t)tls_template_total) {
        sprintf(out, "TLS+%u", (unsigned)(p - tb)); return;
    }
    if (p >= g_arena + FIX_OFF && p < g_arena + FIX_OFF + FIX_SIZE) {
        sprintf(out, "ARN+%u", (unsigned)(p - (g_arena + FIX_OFF))); return;
    }
    char* base = (char*)GetModuleHandleA(NULL);
    if (p >= base && p < base + 0x2000000) {
        sprintf(out, "IMG+%u", (unsigned)(p - base)); return;
    }
    sprintf(out, "%08x", v);
}

// ---- calibration declarations (generated)
class Obj46c300;
struct Pt46c300;
struct RadiusVector3;
namespace f3m_00464df0 {
}
namespace f3m_00464e20 {
}
namespace f3m_00465120 {
    struct Vec3_465120;
}
namespace f3m_00468cd0 {
    struct Vec865;
}
namespace f3m_00468ef0 {
}
namespace f3m_00468f10 {
    struct Vec866;
}
namespace f3m_00469000 {
}
namespace f3m_0046e6b0 {
    struct Owner670;
}
namespace f3m_004706c0 {
}
namespace f3m_004750c0 {
}
namespace f3m_004756f0 {
    struct RelativeValue649;
}
namespace f3m_004759f0 {
}
namespace f3m_00475a70 {
}
namespace f3m_00477b00 {
}
namespace f3m_00464e20 {
    namespace f3m_00464e20 {
        struct Entry464e20;
    }
}
namespace f3m_00468ef0 {
    namespace f3m_00468ef0 {
        struct Obj468ef0;
    }
}
namespace f3m_00469000 {
    namespace f3m_00469000 {
        struct Obj_469000;
    }
}
namespace f3m_00464df0 { int __cdecl FUN_00464df0(float const *, float const *); }
namespace f3m_00464e20 { int __cdecl FUN_00464e20(struct ::f3m_00464e20::f3m_00464e20::Entry464e20 const *, struct ::f3m_00464e20::f3m_00464e20::Entry464e20 const *); }
namespace f3m_00465120 { int __cdecl FUN_00465120(struct ::f3m_00465120::Vec3_465120 const *, struct ::f3m_00465120::Vec3_465120 const *); }
namespace f3m_00468cd0 { struct ::f3m_00468cd0::Vec865 * __cdecl FUN_00468cd0(struct ::f3m_00468cd0::Vec865 *, float, struct ::f3m_00468cd0::Vec865 const *); }
namespace f3m_00468ef0 { namespace f3m_00468ef0 { int __cdecl FUN_00468ef0(struct ::f3m_00468ef0::f3m_00468ef0::Obj468ef0 *); } }
namespace f3m_00468f10 { struct ::f3m_00468f10::Vec866 * __cdecl FUN_00468f10(struct ::f3m_00468f10::Vec866 *, struct ::f3m_00468f10::Vec866 const *); }
int __cdecl FUN_00468fb0();
namespace f3m_00469000 { bool __cdecl FUN_00469000(struct ::f3m_00469000::f3m_00469000::Obj_469000 *); }
bool __fastcall FUN_0046c300(class ::Obj46c300 const *, int, struct ::Pt46c300 const *);
namespace f3m_0046e6b0 { int __cdecl FUN_0046e6b0(struct ::f3m_0046e6b0::Owner670 *); }
namespace f3m_004706c0 { int __cdecl FUN_004706c0(); }
namespace f3m_004750c0 { unsigned short __cdecl FUN_004750c0(int); }
unsigned short __cdecl FUN_004750e0(unsigned short, unsigned short);
namespace f3m_004756f0 { char * __cdecl FUN_004756f0(struct ::f3m_004756f0::RelativeValue649 *); }
float __cdecl FUN_00475740(float, float, float, float, float);
float __cdecl FUN_00475970(float const *);
namespace f3m_004759f0 { float __cdecl FUN_004759f0(float, float, float *); }
namespace f3m_00475a70 { int __cdecl FUN_00475a70(unsigned char); }
int __cdecl FUN_00476720(struct ::RadiusVector3 const *, float);
namespace f3m_00477b00 { int __cdecl FUN_00477b00(); }

// ---------------------------------------------------------------- cases
struct ArgTok { char kind[8]; unsigned u; int i; unsigned long long d; };
struct CaseDef {
    char id[64]; char target[32]; unsigned cw; unsigned fill;
    ArgTok args[16]; int nargs;
};
/* g_out declared above */

static float bits_f32(unsigned u) { float f; memcpy(&f, &u, 4); return f; }

struct CallRes {
    unsigned eax_v, edx_v, f32bits; unsigned long long f64bits;
    int has_f32, has_f64; unsigned exc; unsigned long long out64bits; int has_out64;
};

// ---- calibration wrappers (generated)
static double bits_f64(unsigned long long u) { double d; memcpy(&d, &u, 8); return d; }
static unsigned classify_ptr(const void* p) {
    unsigned v = (unsigned)(size_t)p;
    if (!p) return 0;
    if (p >= g_arena + FIX_OFF && p < g_arena + FIX_OFF + FIX_SIZE)
        return 0xF0000000u | (unsigned)((const char*)p - (g_arena + FIX_OFF));
    if (v >= 0x20000000u && v < 0x20000000u + g_bss_size)
        return 0xE0000000u | (v - 0x20000000u);
    char* mb = (char*)GetModuleHandleA(NULL);
    unsigned lfanew = *(unsigned*)(mb + 0x3c);
    unsigned sz = *(unsigned*)(mb + lfanew + 24 + 56);
    if (p >= mb && p < mb + sz)
        return 0xD0000000u | (unsigned)((const char*)p - mb);
    return v;
}
struct WrapEnt { const char* target; int (*fn)(CaseDef*, CallRes*); };
static int wrap_00464df0(CaseDef* c, CallRes* r) {
    int v = ::f3m_00464df0::FUN_00464df0(c->args[0].u == 0xFFFFFFFF ? (float const *)0 : (float const *)(g_arena + FIX_OFF + c->args[0].u), c->args[1].u == 0xFFFFFFFF ? (float const *)0 : (float const *)(g_arena + FIX_OFF + c->args[1].u));
    r->eax_v = (unsigned)v;
    if (c->args[1].u != 0xFFFFFFFF) {
        memcpy(&r->out64bits, g_arena + FIX_OFF + c->args[1].u, 8);
        r->has_out64 = 1;
    } else { r->out64bits = 0; r->has_out64 = 1; }
    return 1;
}
static int wrap_00464e20(CaseDef* c, CallRes* r) {
    int v = ::f3m_00464e20::FUN_00464e20(c->args[0].u == 0xFFFFFFFF ? (struct f3m_00464e20::f3m_00464e20::Entry464e20 const *)0 : (struct f3m_00464e20::f3m_00464e20::Entry464e20 const *)(g_arena + FIX_OFF + c->args[0].u), c->args[1].u == 0xFFFFFFFF ? (struct f3m_00464e20::f3m_00464e20::Entry464e20 const *)0 : (struct f3m_00464e20::f3m_00464e20::Entry464e20 const *)(g_arena + FIX_OFF + c->args[1].u));
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_00465120(CaseDef* c, CallRes* r) {
    int v = ::f3m_00465120::FUN_00465120(c->args[0].u == 0xFFFFFFFF ? (struct f3m_00465120::Vec3_465120 const *)0 : (struct f3m_00465120::Vec3_465120 const *)(g_arena + FIX_OFF + c->args[0].u), c->args[1].u == 0xFFFFFFFF ? (struct f3m_00465120::Vec3_465120 const *)0 : (struct f3m_00465120::Vec3_465120 const *)(g_arena + FIX_OFF + c->args[1].u));
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_00468cd0(CaseDef* c, CallRes* r) {
    void* v = (void*)(::f3m_00468cd0::FUN_00468cd0(c->args[0].u == 0xFFFFFFFF ? (struct f3m_00468cd0::Vec865 *)0 : (struct f3m_00468cd0::Vec865 *)(g_arena + FIX_OFF + c->args[0].u), bits_f32(c->args[1].u), c->args[2].u == 0xFFFFFFFF ? (struct f3m_00468cd0::Vec865 const *)0 : (struct f3m_00468cd0::Vec865 const *)(g_arena + FIX_OFF + c->args[2].u)));
    r->eax_v = classify_ptr(v);
    return 1;
}
static int wrap_00468ef0(CaseDef* c, CallRes* r) {
    int v = ::f3m_00468ef0::f3m_00468ef0::FUN_00468ef0(c->args[0].u == 0xFFFFFFFF ? (struct f3m_00468ef0::f3m_00468ef0::Obj468ef0 *)0 : (struct f3m_00468ef0::f3m_00468ef0::Obj468ef0 *)(g_arena + FIX_OFF + c->args[0].u));
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_00468f10(CaseDef* c, CallRes* r) {
    void* v = (void*)(::f3m_00468f10::FUN_00468f10(c->args[0].u == 0xFFFFFFFF ? (struct f3m_00468f10::Vec866 *)0 : (struct f3m_00468f10::Vec866 *)(g_arena + FIX_OFF + c->args[0].u), c->args[1].u == 0xFFFFFFFF ? (struct f3m_00468f10::Vec866 const *)0 : (struct f3m_00468f10::Vec866 const *)(g_arena + FIX_OFF + c->args[1].u)));
    r->eax_v = classify_ptr(v);
    return 1;
}
static int wrap_00468fb0(CaseDef* c, CallRes* r) {
    int v = ::FUN_00468fb0();
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_00469000(CaseDef* c, CallRes* r) {
    bool v = ::f3m_00469000::FUN_00469000(c->args[0].u == 0xFFFFFFFF ? (struct f3m_00469000::f3m_00469000::Obj_469000 *)0 : (struct f3m_00469000::f3m_00469000::Obj_469000 *)(g_arena + FIX_OFF + c->args[0].u));
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_0046c300(CaseDef* c, CallRes* r) {
    bool v = ::FUN_0046c300(c->args[0].u == 0xFFFFFFFF ? (class Obj46c300 const *)0 : (class Obj46c300 const *)(g_arena + FIX_OFF + c->args[0].u), (int)c->args[1].i, c->args[2].u == 0xFFFFFFFF ? (struct Pt46c300 const *)0 : (struct Pt46c300 const *)(g_arena + FIX_OFF + c->args[2].u));
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_0046e6b0(CaseDef* c, CallRes* r) {
    int v = ::f3m_0046e6b0::FUN_0046e6b0(c->args[0].u == 0xFFFFFFFF ? (struct f3m_0046e6b0::Owner670 *)0 : (struct f3m_0046e6b0::Owner670 *)(g_arena + FIX_OFF + c->args[0].u));
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_004706c0(CaseDef* c, CallRes* r) {
    int v = ::f3m_004706c0::FUN_004706c0();
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_004750c0(CaseDef* c, CallRes* r) {
    unsigned short v = ::f3m_004750c0::FUN_004750c0((int)c->args[0].i);
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_004750e0(CaseDef* c, CallRes* r) {
    unsigned short v = ::FUN_004750e0((unsigned short)c->args[0].u, (unsigned short)c->args[1].u);
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_004756f0(CaseDef* c, CallRes* r) {
    void* v = (void*)(::f3m_004756f0::FUN_004756f0(c->args[0].u == 0xFFFFFFFF ? (struct f3m_004756f0::RelativeValue649 *)0 : (struct f3m_004756f0::RelativeValue649 *)(g_arena + FIX_OFF + c->args[0].u)));
    r->eax_v = classify_ptr(v);
    return 1;
}
static int wrap_00475740(CaseDef* c, CallRes* r) {
    float v = ::FUN_00475740(bits_f32(c->args[0].u), bits_f32(c->args[1].u), bits_f32(c->args[2].u), bits_f32(c->args[3].u), bits_f32(c->args[4].u));
    memcpy(&r->f32bits, &v, 4); r->has_f32 = 1;
    return 1;
}
static int wrap_00475970(CaseDef* c, CallRes* r) {
    float v = ::FUN_00475970(c->args[0].u == 0xFFFFFFFF ? (float const *)0 : (float const *)(g_arena + FIX_OFF + c->args[0].u));
    memcpy(&r->f32bits, &v, 4); r->has_f32 = 1;
    if (c->args[0].u != 0xFFFFFFFF) {
        memcpy(&r->out64bits, g_arena + FIX_OFF + c->args[0].u, 8);
        r->has_out64 = 1;
    } else { r->out64bits = 0; r->has_out64 = 1; }
    return 1;
}
static int wrap_004759f0(CaseDef* c, CallRes* r) {
    float v = ::f3m_004759f0::FUN_004759f0(bits_f32(c->args[0].u), bits_f32(c->args[1].u), c->args[2].u == 0xFFFFFFFF ? (float *)0 : (float *)(g_arena + FIX_OFF + c->args[2].u));
    memcpy(&r->f32bits, &v, 4); r->has_f32 = 1;
    if (c->args[2].u != 0xFFFFFFFF) {
        memcpy(&r->out64bits, g_arena + FIX_OFF + c->args[2].u, 8);
        r->has_out64 = 1;
    } else { r->out64bits = 0; r->has_out64 = 1; }
    return 1;
}
static int wrap_00475a70(CaseDef* c, CallRes* r) {
    int v = ::f3m_00475a70::FUN_00475a70((unsigned char)c->args[0].i);
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_00476720(CaseDef* c, CallRes* r) {
    int v = ::FUN_00476720(c->args[0].u == 0xFFFFFFFF ? (struct RadiusVector3 const *)0 : (struct RadiusVector3 const *)(g_arena + FIX_OFF + c->args[0].u), bits_f32(c->args[1].u));
    r->eax_v = (unsigned)v;
    return 1;
}
static int wrap_00477b00(CaseDef* c, CallRes* r) {
    int v = ::f3m_00477b00::FUN_00477b00();
    r->eax_v = (unsigned)v;
    return 1;
}
static const WrapEnt kWraps[] = {
    {"00464df0", wrap_00464df0},
    {"00464e20", wrap_00464e20},
    {"00465120", wrap_00465120},
    {"00468cd0", wrap_00468cd0},
    {"00468ef0", wrap_00468ef0},
    {"00468f10", wrap_00468f10},
    {"00468fb0", wrap_00468fb0},
    {"00469000", wrap_00469000},
    {"0046c300", wrap_0046c300},
    {"0046e6b0", wrap_0046e6b0},
    {"004706c0", wrap_004706c0},
    {"004750c0", wrap_004750c0},
    {"004750e0", wrap_004750e0},
    {"004756f0", wrap_004756f0},
    {"00475740", wrap_00475740},
    {"00475970", wrap_00475970},
    {"004759f0", wrap_004759f0},
    {"00475a70", wrap_00475a70},
    {"00476720", wrap_00476720},
    {"00477b00", wrap_00477b00},
};
static int calib_call(CaseDef* c, CallRes* r) {
    for (size_t i = 0; i < sizeof(kWraps) / sizeof(kWraps[0]); i++)
        if (!strcmp(kWraps[i].target, c->target)) return kWraps[i].fn(c, r);
    return 0;
}
struct GbEnt { const char* target; const char* base; const char* sym; int tls; int size; };
static const GbEnt kGb[] = {
    {"", "", "", 0, 0},
};
static void calib_gb(CaseDef* c) {
    for (size_t i = 0; i < sizeof(kGb) / sizeof(kGb[0]); i++) {
        if (strcmp(kGb[i].target, c->target)) continue;
        DataEnt* e = find_data(kGb[i].sym, kGb[i].tls);
        if (!e) { fprintf(g_out, "GBERR %s %s\n", kGb[i].base, kGb[i].sym); continue; }
        const char* src = kGb[i].tls ? tls_addr(e) : e->addr;
        fprintf(g_out, "GB %s ", kGb[i].base);
        __try { for (int k = 0; k < kGb[i].size; k++) fprintf(g_out, "%02x", (unsigned char)src[k]); } __except (1) { }
        fprintf(g_out, "\n");
    }
}

static int call_target(CaseDef* c, CallRes* r) {
    memset(r, 0, sizeof(*r));
    unsigned short cw_old, cw_new = (unsigned short)c->cw;
    __asm { fnstcw cw_old }
    __asm { fldcw cw_new }
#if defined(UNIT_S_CA) || defined(UNIT_S_CE) || defined(UNIT_S_F4)
    const SRowDef* srow = find_srow(c->target);
#endif
    __try {
        if (calib_call(c, r)) { } else if (0) { }
#if defined(UNIT_S_CA) || defined(UNIT_S_CE) || defined(UNIT_S_F4)
        else if (srow) {
            srow->fn();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
        }
#endif
#ifdef UNIT_F
        else if (!strcmp(c->target, "F1")) {
            float v = f3m_00581a30::FUN_00581a30(bits_f32(c->args[0].u));
            memcpy(&r->f32bits, &v, 4); r->has_f32 = 1;
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
        } else if (!strcmp(c->target, "F2")) {
            float v = f3m_00582720::FUN_00582720((unsigned short)c->args[0].u,
                                                 bits_f32(c->args[1].u));
            memcpy(&r->f32bits, &v, 4); r->has_f32 = 1;
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
        }
#endif
#ifdef UNIT_Q
        else if (!strcmp(c->target, "Q1") || !strcmp(c->target, "Q2") ||
                   !strcmp(c->target, "Q3")) {
            double* out = (double*)(g_arena + FIX_OFF + c->args[3].u);
            bool b; char ch = 0;
            if (c->target[1] == '1') b = f3m_0050f530::Query187::FUN_0050f530(
                c->args[0].i, c->args[1].i, c->args[2].i, out);
            else if (c->target[1] == '2') b = f3m_00512b00::FUN_00512b00(
                c->args[0].i, c->args[1].i, c->args[2].i, out);
            else { ch = f3m_005122d0::FUN_005122d0(
                c->args[0].i, c->args[1].i, c->args[2].i, out); b = ch != 0; }
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            if (c->target[1] == '3') r->eax_v = (unsigned char)ch;
            memcpy(&r->out64bits, out, 8); r->has_out64 = 1;
            (void)b;
        } else if (!strcmp(c->target, "Q4")) {
            f3m_00512110::Form512110* ref = c->args[0].u == 0xFFFFFFFF ? 0 :
                (f3m_00512110::Form512110*)(g_arena + FIX_OFF + c->args[0].u);
            f3m_00512110::Form512110* other = c->args[1].u == 0xFFFFFFFF ? 0 :
                (f3m_00512110::Form512110*)(g_arena + FIX_OFF + c->args[1].u);
            double* out = (double*)(g_arena + FIX_OFF + c->args[3].u);
            bool b = f3m_00512110::FUN_00512110(ref, other, c->args[2].i, out);
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            memcpy(&r->out64bits, out, 8); r->has_out64 = 1;
            (void)b;
        }
#endif
        else {
            __asm { fldcw cw_old }
            return 0;
        }
    } __except (1) {
        r->exc = GetExceptionCode();
    }
    __asm { fldcw cw_old }
    return 1;
}

// (emit_diff replaced by emit_all_diffs in the snapshots section)

static void emit_events() {
    for (int i = 0; i < g_st->log_count; i++) {
        EvRec* r = &g_log[i];
        const char* nm = (r->id < (unsigned)g_nfuncs) ? g_funcs[r->id].name : "?imp?";
        char b0[32], b1[32], b2[32];
        fmt_ptr(b0, r->ecx_v); fmt_ptr(b1, r->edx_v); fmt_ptr(b2, r->args[0]);
        fprintf(g_out, "EV %d %u %s ecx=%s edx=%s a0=%s a1=%08x a2=%08x a3=%08x a4=%08x a5=%08x\n",
                i, r->id, nm, b0, b1, b2, r->args[1], r->args[2], r->args[3],
                r->args[4], r->args[5]);
        // string-arg callees: resolve the C string at args[0]
        char low[3800]; size_t ln = strlen(nm);
        for (size_t k = 0; k < ln && k < sizeof(low) - 1; k++)
            low[k] = (char)tolower((unsigned char)nm[k]);
        low[ln] = 0;
        int wants_str = strstr(low, "006195d0") || strstr(low, "00430ff0") ||
                        strstr(low, "00575370") || strstr(low, "0043b7f0");
        if (wants_str && r->args[0]) {
            char buf[128]; int ok = 0;
            __try {
                const char* s = (const char*)(size_t)r->args[0];
                int j = 0;
                while (j < 120 && s[j]) {
                    buf[j] = (s[j] >= 32 && s[j] < 127) ? s[j] : '.';
                    j++;
                }
                buf[j] = 0; ok = 1;
            } __except (1) { ok = 0; }
            if (ok) fprintf(g_out, "EVSTR %d %s\n", i, buf);
        }
        // registrar callees: the float value lives at args[1]
        if ((strstr(low, "00430ff0") || strstr(low, "00575370")) && r->args[1]) {
            unsigned bits = 0; int ok = 0;
            __try { bits = *(unsigned*)(size_t)r->args[1]; ok = 1; } __except (1) { ok = 0; }
            if (ok) fprintf(g_out, "EVAUX %d F32AT1 %08x\n", i, bits);
        }
        // atexit: args[0] points at a stub; decode its id -> symbol name
        if (!strcmp(nm, "_atexit") && r->args[0]) {
            int id = -1;
            __try {
                const unsigned char* p = (const unsigned char*)(size_t)r->args[0];
                if (p[0] == 0x6A) id = p[1];
                else if (p[0] == 0x68) id = (int)*(const unsigned*)(p + 1);
            } __except (1) { id = -1; }
            if (id >= 0 && id < g_nfuncs)
                fprintf(g_out, "EVAUX %d STUBNAME %s\n", i, g_funcs[id].name);
            else
                fprintf(g_out, "EVAUX %d STUBNAME ?id=%d\n", i, id);
        }
    }
    if (g_st->log_overflow) fprintf(g_out, "EVOVERFLOW\n");
}

static int hexval(const char* s, unsigned* out) {
    return sscanf(s, "%x", out) == 1;
}
static void apply_hex(char* dst, const char* hex) {
    size_t n = strlen(hex);
    for (size_t i = 0; i + 1 < n; i += 2) {
        unsigned v; char t[3] = { hex[i], hex[i + 1], 0 };
        sscanf(t, "%x", &v); dst[i / 2] = (char)v;
    }
}

static long long qpc_ns(LARGE_INTEGER t0, LARGE_INTEGER t1, LARGE_INTEGER fr) {
    return (long long)((t1.QuadPart - t0.QuadPart) * 1000000000LL / fr.QuadPart);
}

int main(int argc, char** argv) {
    if (argc < 4) { fprintf(stderr, "usage: driver2 stubmap cases out [map] [unitobj]\n"); return 2; }
    if (argc >= 6) { g_map_path = argv[4]; g_unit_obj = argv[5]; }
    g_arena = (char*)VirtualAlloc(0, ARENA_SIZE, MEM_COMMIT | MEM_RESERVE | MEM_WRITE_WATCH, PAGE_READWRITE);
    if (!g_arena) { fprintf(stderr, "arena alloc failed\n"); return 2; }
    g_log = (EvRec*)(g_arena + LOG_OFF);
    g_st = (State*)(g_arena + STATE_OFF);
    g_pgaddr = (void**)(g_arena + (41u << 20));
    g_pglist = (unsigned*)(g_arena + (42u << 20));
    g_armed = 1;
    fprintf(stderr, "step: stubmap\n"); fflush(stderr);
    if (!load_stubmap(argv[1])) { fprintf(stderr, "stubmap load failed\n"); return 2; }
    fprintf(stderr, "step: tls geometry (nfuncs=%d ndatas=%d ntlss=%d bss=%u)\n",
            g_nfuncs, g_ndatas, g_ntlss, (unsigned)g_bss_size); fflush(stderr);
    init_tls_geometry();
    fprintf(stderr, "step: regions (tls_total=%u anchor_off=%u block=%p)\n",
            (unsigned)tls_template_total, (unsigned)tls_anchor_off, tls_block_base()); fflush(stderr);
    build_regions();
    fprintf(stderr, "step: regions done n=%d snap=%u\n", g_nregions, (unsigned)g_snap_total); fflush(stderr);
    if (g_snap_total > SNAP_CAP) { fprintf(stderr, "snapshot too big: %u\n", (unsigned)g_snap_total); return 2; }

    FILE* cf = fopen(argv[2], "r");
    if (!cf) { fprintf(stderr, "cases open failed\n"); return 2; }
    g_out = fopen(argv[3], "w");
    fprintf(g_out, "HDR bss=%u tls=%u regions=%d snap=%u\n",
            (unsigned)g_bss_size, (unsigned)g_tls_tmpl_size, g_nregions, (unsigned)g_snap_total);

    LARGE_INTEGER fr; QueryPerformanceFrequency(&fr);
    char line[8192];
    CaseDef cur; int have_case = 0;
    // pending SET lines are applied when the CASE they follow executes;
    // we execute a case immediately at its CASE line, then SET lines that
    // follow belong to it (they were written after CASE in the file by the
    // generator: CASE first, then its SET lines, then RUN).
    while (fgets(line, sizeof(line), cf)) {
        if (!strncmp(line, "ROW ", 4)) {
            fprintf(g_out, "%s", line);
        } else if (!strncmp(line, "CASE ", 5)) {
            memset(&cur, 0, sizeof(cur));
            have_case = 1;
            char* p = line + 5;
            char cw[16], fill[16];
            int n = sscanf(p, "%63s %31s %15s %15s", cur.id, cur.target, cw, fill);
            if (n >= 4) { hexval(cw, &cur.cw); hexval(fill, &cur.fill); }
            // remaining tokens: args
            char* tok = strtok(p, " \t\r\n");
            int skip = 0;
            cur.nargs = 0;
            while (tok) {
                if (skip < 4) { skip++; tok = strtok(0, " \t\r\n"); continue; }
                ArgTok* a = &cur.args[cur.nargs];
                memset(a, 0, sizeof(*a));
                if (!strncmp(tok, "f64:", 4)) { strcpy(a->kind, "f64"); a->d = _strtoui64(tok + 4, 0, 16); a->u = (unsigned)a->d; }
                else if (!strncmp(tok, "f32:", 4)) { strcpy(a->kind, "f32"); hexval(tok + 4, &a->u); }
                else if (!strncmp(tok, "u16:", 4)) { strcpy(a->kind, "u16"); a->u = (unsigned)atoi(tok + 4); }
                else if (!strncmp(tok, "i32:", 4)) { strcpy(a->kind, "i32"); a->i = atoi(tok + 4); a->u = (unsigned)a->i; }
                else if (!strncmp(tok, "out64:", 6)) { strcpy(a->kind, "out64"); a->u = (unsigned)atoi(tok + 6); }
                else if (!strncmp(tok, "ptr:", 4)) { strcpy(a->kind, "ptr"); a->u = (unsigned)atoi(tok + 4); }
                else if (!strcmp(tok, "null")) { strcpy(a->kind, "ptr"); a->u = 0xFFFFFFFF; }
                cur.nargs++;
                tok = strtok(0, " \t\r\n");
            }
            // reset state areas (watch regions: dirty pages only)
            watch_fill((int)cur.fill);
            memset(tls_block_base() + tls_anchor_off, (int)cur.fill, g_tls_tmpl_size);
            g_st->log_count = 0; g_st->log_overflow = 0;
        } else if (!strncmp(line, "SET ", 4) && have_case) {
            char kind[4], name[3800], hex[4096];
            if (sscanf(line, "SET %3s %3800s %4096s", kind, name, hex) == 3) {
                DataEnt* e = find_data(name, kind[0] == 'T');
                if (e) {
                    char* dst = (kind[0] == 'T') ? tls_addr(e) : e->addr;
                    apply_hex(dst, hex);
                } else {
                    fprintf(g_out, "SETERR %s\n", name);
                }
            }
        } else if (!strncmp(line, "NAMESTR ", 8) && have_case) {
            char* dst = g_arena + FIX_OFF + NAMESTR_OFF;
            const char* src = line + 8;
            size_t j = 0;
            while (src[j] && src[j] != '\n' && src[j] != '\r' && j < 400) { dst[j] = src[j]; j++; }
            dst[j] = 0;
        } else if (!strncmp(line, "SETFIX ", 7) && have_case) {
            unsigned off; char hex[4096];
            if (sscanf(line, "SETFIX %u %4096s", &off, hex) == 2)
                apply_hex(g_arena + FIX_OFF + off, hex);
        } else if (!strncmp(line, "STUBRET ", 8)) {
            int id; char eaxs[32], edxs[32], f64s[32];
            if (sscanf(line, "STUBRET %d %31s %31s %31s", &id, eaxs, edxs, f64s) == 4
                && id >= 0 && id < g_nfuncs + 8) {
                unsigned v;
                if (hexval(eaxs, &v)) g_stubret_eax[id] = (int)v;
                if (hexval(edxs, &v)) g_stubret_edx[id] = (int)v;
                if (strcmp(f64s, "-")) {
                    unsigned long long b = _strtoui64(f64s, 0, 16);
                    memcpy(&g_stubret_f64[id], &b, 8);
                    g_stubret_usefpu[id] = 1;
                }
            }
        } else if (!strncmp(line, "RUN", 3) && have_case) {
            char* snapA = g_arena + SNAP1_OFF;
            char* snapB = g_arena + SNAP2_OFF;
            LARGE_INTEGER t0, t1, t2;
            QueryPerformanceCounter(&t0);
#if defined(UNIT_S_CA) || defined(UNIT_S_CE) || defined(UNIT_S_F4)
            { const SRowDef* srow = find_srow(cur.target); if (srow) s_presnapshot(srow); }
#endif
            snapshot_full(snapA);
            watch_prep_scan(snapA);
            CallRes r;
            LARGE_INTEGER c0, c1;
            QueryPerformanceCounter(&c0);
            int ok = call_target(&cur, &r);
            QueryPerformanceCounter(&c1);
            snapshot_full(snapB);
            watch_run_scan(snapA, snapB);
            QueryPerformanceCounter(&t1);
            fprintf(g_out, "CASE %s target=%s cw=%04x\n", cur.id, cur.target, cur.cw);
            if (!ok) {
                fprintf(g_out, "RETERR unknown-target\n");
            } else if (r.exc) {
                fprintf(g_out, "RET exc=%08x\n", r.exc);
            } else {
                fprintf(g_out, "RET eax=%08x edx=%08x", r.eax_v, r.edx_v);
                if (r.has_f32) fprintf(g_out, " f32=%08x", r.f32bits);
                if (r.has_f64) fprintf(g_out, " f64=%016I64x", r.f64bits);
                if (r.has_out64) fprintf(g_out, " out64=%016I64x", r.out64bits);
                fprintf(g_out, "\n");
            }
            emit_events();
            calib_gb(&cur);
#if defined(UNIT_S_CA) || defined(UNIT_S_CE) || defined(UNIT_S_F4)
            { const SRowDef* srow = find_srow(cur.target); if (srow) s_objread(srow, g_out); }
#endif
            emit_all_diffs(snapA, snapB);   // before -> after
            fprintf(g_out, "TIME %s call_ns=%I64d case_ns=%I64d\n", cur.id,
                    qpc_ns(c0, c1, fr), qpc_ns(t0, t1, fr));
            fprintf(g_out, "ENDCASE\n");
            fflush(g_out);
        }
    }
    fclose(cf);
    fclose(g_out);
    return 0;
}
