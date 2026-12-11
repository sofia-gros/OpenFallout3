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
        } else if (line[0] == 'D' || line[0] == 'I') {
            unsigned off; char name[3800];
            if (sscanf(line + 1, "%u %3800s", &off, name) == 2 && g_ndatas < capd) {
                g_datas[g_ndatas].name = xstrdup(name);
                g_datas[g_ndatas].off = off;
                g_datas[g_ndatas].addr = &_harness_data_base + off;
                g_datas[g_ndatas].is_tls = 0;
                g_ndatas++;
            }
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
extern "C" void __cdecl stub_log(int id, unsigned ecx_v, unsigned edx_v, unsigned* args) {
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
struct Region { const char* name; char* base; size_t size; };
static Region g_regions[16];
static int g_nregions;
static size_t g_snap_total;

static void build_regions() {
    g_nregions = 0;
    g_regions[g_nregions].name = "bss";
    g_regions[g_nregions].base = &_harness_data_base;
    g_regions[g_nregions].size = g_bss_size;
    g_nregions++;
    g_regions[g_nregions].name = "tls";
    g_regions[g_nregions].base = tls_block_base();
    g_regions[g_nregions].size = tls_template_total;
    g_nregions++;
    // image writable sections, excluding the stub BSS / TLS template ranges
    char* base = (char*)GetModuleHandleA(NULL);
    IMAGE_DOS_HEADER* dos = (IMAGE_DOS_HEADER*)base;
    IMAGE_NT_HEADERS* nt = (IMAGE_NT_HEADERS*)(base + dos->e_lfanew);
    IMAGE_SECTION_HEADER* sec = IMAGE_FIRST_SECTION(nt);
    for (int i = 0; i < nt->FileHeader.NumberOfSections; i++, sec++) {
        if (!(sec->Characteristics & IMAGE_SCN_MEM_WRITE)) continue;
        char* sb = base + sec->VirtualAddress;
        size_t ss = sec->Misc.VirtualSize;
        if (sb <= &_harness_data_base && &_harness_data_base < sb + ss) continue;
        if (sb <= &_harness_tls_base && &_harness_tls_base < sb + ss) continue;
        char nm[16]; memcpy(nm, sec->Name, 8); nm[8] = 0;
        g_regions[g_nregions].name = xstrdup(nm);
        g_regions[g_nregions].base = sb;
        g_regions[g_nregions].size = ss;
        g_nregions++;
    }
    g_regions[g_nregions].name = "arena";
    g_regions[g_nregions].base = g_arena + FIX_OFF;
    g_regions[g_nregions].size = FIX_SIZE;
    g_nregions++;
    g_snap_total = 0;
    for (int i = 0; i < g_nregions; i++) g_snap_total += g_regions[i].size;
}

static void snapshot(char* dst) {
    for (int i = 0; i < g_nregions; i++) {
        memcpy(dst, g_regions[i].base, g_regions[i].size);
        dst += g_regions[i].size;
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

#include <new>
// ---------------------------------------------------------------- targets (UNIT_M, generated)
struct FUN_005a50f0_Owner {
    virtual int FUN_005a50f0();
};
struct FUN_005ad6c0_T {
    virtual int FUN_005ad6c0();
};
struct FUN_005ad6d0_Owner {
    virtual int FUN_005ad6d0();
};
struct FUN_005ad6e0_owner {
    virtual int FUN_005ad6e0();
};
struct FUN_005ad730_Owner {
    virtual void FUN_005ad730(int);
};
namespace f3m_005a3b30 {
    struct Owner005a3b30 {
        void FUN_005a3b30(bool);
    };
}
namespace f3m_005a3ba0 {
    struct Foo {
        unsigned char FUN_005a3ba0();
    };
}
namespace f3m_005a3bb0 {
    struct Foo {
        unsigned char FUN_005a3bb0();
    };
}
namespace f3m_005a49f0 {
    struct Foo {
        bool FUN_005a49f0();
    };
}
namespace f3m_005a4a20 {
    struct Foo {
        char FUN_005a4a20();
    };
}
namespace f3m_005a50b0 {
    struct Foo5a50b0 {
        int FUN_005a50b0();
    };
}
namespace f3m_005a50d0 {
    struct Foo {
        int FUN_005a50d0();
    };
}
namespace f3m_005a67e0 {
    struct Kind005a67e0 {
        bool FUN_005a67e0();
    };
}
namespace XZ {
    namespace QAE {
        namespace f3m_005ab260 {
            struct FUN_005ab260 {
                FUN_005ab260();
            };
        }
    }
}
namespace f3m_005abc60 {
    struct C5abc60 {
        int FUN_005abc60(int);
    };
}
namespace f3m_005acd80 {
    struct Foo5acd80 {
        int FUN_005acd80();
    };
}
namespace f3m_005acda0 {
    struct S_005acda0 {
        int FUN_005acda0();
    };
}
namespace f3m_005acdb0 {
    struct C5acdb0 {
        void FUN_005acdb0(int);
    };
}
namespace f3m_005acdc0 {
    struct Foo {
        int FUN_005acdc0();
    };
}
namespace f3m_005acdd0 {
    struct C5acdd0 {
        int FUN_005acdd0();
    };
}
namespace f3m_005ada50 {
    struct Kind005ada50 {
        int FUN_005ada50();
    };
}
namespace f3m_005af3c0 {
    struct Accumulator {
        bool FUN_005af3c0(float);
    };
}

// ---------------------------------------------------------------- S batch
#if defined(UNIT_S_CA) || defined(UNIT_S_CE) || defined(UNIT_S_F4)
struct SRowDef {
    const char* target;                 // case target id, e.g. "SCA1"
    void (__cdecl* fn)();               // the canon thunk
    const char* cell_sym;               // setting object cell (ca rows only)
    int kind;                           // 0 = ca (Setting ctor), 1 = ce, 2 = f4
};
#ifdef UNIT_S_CA
void __cdecl FUN_00caa980(); void __cdecl FUN_00ca8040();
void __cdecl FUN_00ca7050(); void __cdecl FUN_00cac840();
void __cdecl FUN_00ca4950(); void __cdecl FUN_00ca3870();
namespace f3m_00caab00 { void __cdecl FUN_00caab00(); }
namespace f3m_00ca7b60 { void __cdecl FUN_00ca7b60(); }
namespace f3m_00ca65d0 { void __cdecl FUN_00ca65d0(); }
static const SRowDef kSRows[] = {
    {"SCA1", FUN_00caa980, "?DAT_00f5f918@f3m_00caa980@@3USetting@1@A", 0},
    {"SCA2", FUN_00ca8040, "?DAT_00f5f3f0@f3m_00ca8040@@3USetting@1@A", 0},
    {"SCA3", FUN_00ca7050, "?DAT_00f5f148@f3m_00ca7050@@3USetting@1@A", 0},
    {"SCA4", f3m_00caab00::FUN_00caab00, "?DAT_00f5f948@f3m_00caab00@@3USetting@1@A", 0},
    {"SCA5", FUN_00cac840, "?DAT_00f5fcf0@f3m_00cac840@@3USetting@1@A", 0},
    {"SCA6", f3m_00ca7b60::FUN_00ca7b60, "?DAT_00f5f354@f3m_00ca7b60@@3USetting@1@A", 0},
    {"SCA7", FUN_00ca4950, "?DAT_00f5ec28@f3m_00ca4950@@3USetting@1@A", 0},
    {"SCA8", f3m_00ca65d0::FUN_00ca65d0, "?DAT_00f5eff8@f3m_00ca65d0@@3USetting@1@A", 0},
    {"SCA9", FUN_00ca3870, "?DAT_00f5ea0c@f3m_00ca3870@@3USetting@1@A", 0},
};
#endif
#ifdef UNIT_S_CE
void __cdecl FUN_00ce6ed0();
static const SRowDef kSRows[] = {
    {"SCE1", FUN_00ce6ed0, 0, 1},
};
#endif
#ifdef UNIT_S_F4
void __cdecl FUN_00ceaea0(); void __cdecl FUN_00ceaff0();
void __cdecl FUN_00ce6a60(); void __cdecl FUN_00c85df0();
void __cdecl FUN_00c8c9c0(); void __cdecl FUN_00cf2170();
void __cdecl FUN_00ce4fc0(); void __cdecl FUN_00c8efa0();
void __cdecl FUN_00c9da50();
static const SRowDef kSRows[] = {
    {"SF41", FUN_00ceaea0, 0, 2}, {"SF42", FUN_00ceaff0, 0, 2},
    {"SF43", FUN_00ce6a60, 0, 2}, {"SF44", FUN_00c85df0, 0, 2},
    {"SF45", FUN_00c8c9c0, 0, 2}, {"SF46", FUN_00cf2170, 0, 2},
    {"SF47", FUN_00ce4fc0, 0, 2}, {"SF48", FUN_00c8efa0, 0, 2},
    {"SF49", FUN_00c9da50, 0, 2},
};
#endif
static const SRowDef* find_srow(const char* target) {
    for (size_t i = 0; i < sizeof(kSRows) / sizeof(kSRows[0]); i++)
        if (!strcmp(kSRows[i].target, target)) return &kSRows[i];
    return 0;
}
// name string scratch (fixture area offset), filled by the NAMESTR line
static void s_presnapshot(const SRowDef* row) {
    if (row->kind != 0) return;
    DataEnt* e = find_data(row->cell_sym, 0);
    if (!e) return;
    // name pointer = fixture scratch holding the NAMESTR text
    char* scratch = g_arena + FIX_OFF + NAMESTR_OFF;
    *(unsigned*)(e->addr + 8) = (unsigned)(size_t)scratch;
}
static void s_objread(const SRowDef* row, FILE* out) {
    if (row->kind != 0) return;
    DataEnt* e = find_data(row->cell_sym, 0);
    if (!e) { fprintf(out, "OBJERR %s\n", row->cell_sym); return; }
    unsigned vtbl = *(unsigned*)(e->addr + 0);
    unsigned value = *(unsigned*)(e->addr + 4);
    const char* np = *(const char**)(e->addr + 8);
    char buf[160]; int j = 0;
    __try {
        while (j < 150 && np[j]) { buf[j] = (np[j] >= 32 && np[j] < 127) ? np[j] : '.'; j++; }
    } __except (1) { j = 0; }
    buf[j] = 0;
    fprintf(out, "OBJ vtbl=%08x value=%08x name=%s\n", vtbl, value, buf);
}
#endif

// ---------------------------------------------------------------- cases
struct ArgTok { char kind[8]; unsigned u; int i; };
struct CaseDef {
    char id[64]; char target[32]; unsigned cw; unsigned fill;
    ArgTok args[8]; int nargs;
};
static FILE* g_out;

static float bits_f32(unsigned u) { float f; memcpy(&f, &u, 4); return f; }

struct CallRes {
    unsigned eax_v, edx_v, f32bits; unsigned long long f64bits;
    int has_f32, has_f64; unsigned exc; unsigned long long out64bits; int has_out64;
};

static unsigned call_guarded(void (*fn)(CaseDef*, CallRes*), CaseDef* c, CallRes* r) {
    __try { fn(c, r); } __except (1) { return GetExceptionCode(); }
    return 0;
}

static void do_m005ab260(CaseDef* c, CallRes* r) {
    XZ::QAE::f3m_005ab260::FUN_005ab260* obj = (XZ::QAE::f3m_005ab260::FUN_005ab260*)(g_arena + FIX_OFF);
    new (obj) XZ::QAE::f3m_005ab260::FUN_005ab260();
    r->eax_v = 0; r->edx_v = 0;
}
static int call_target(CaseDef* c, CallRes* r) {
    memset(r, 0, sizeof(*r));
    unsigned short cw_old, cw_new = (unsigned short)c->cw;
    __asm { fnstcw cw_old }
    __asm { fldcw cw_new }
    __try {
        if (0) { }
        else if (!strcmp(c->target, "M005a3b30")) {
            f3m_005a3b30::Owner005a3b30* obj = (f3m_005a3b30::Owner005a3b30*)(g_arena + FIX_OFF);
            obj->Owner005a3b30::FUN_005a3b30((c->args[0].u != 0));
            r->eax_v = 0; r->edx_v = 0;
        }
        else if (!strcmp(c->target, "M005a3ba0")) {
            f3m_005a3ba0::Foo* obj = (f3m_005a3ba0::Foo*)(g_arena + FIX_OFF);
            unsigned char v = obj->Foo::FUN_005a3ba0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            r->eax_v &= 0xFF;
            (void)v;
        }
        else if (!strcmp(c->target, "M005a3bb0")) {
            f3m_005a3bb0::Foo* obj = (f3m_005a3bb0::Foo*)(g_arena + FIX_OFF);
            unsigned char v = obj->Foo::FUN_005a3bb0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            r->eax_v &= 0xFF;
            (void)v;
        }
        else if (!strcmp(c->target, "M005a49f0")) {
            f3m_005a49f0::Foo* obj = (f3m_005a49f0::Foo*)(g_arena + FIX_OFF);
            bool v = obj->Foo::FUN_005a49f0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            r->eax_v &= 0xFF;
            (void)v;
        }
        else if (!strcmp(c->target, "M005a4a20")) {
            f3m_005a4a20::Foo* obj = (f3m_005a4a20::Foo*)(g_arena + FIX_OFF);
            char v = obj->Foo::FUN_005a4a20();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            r->eax_v &= 0xFF;
            (void)v;
        }
        else if (!strcmp(c->target, "M005a50b0")) {
            f3m_005a50b0::Foo5a50b0* obj = (f3m_005a50b0::Foo5a50b0*)(g_arena + FIX_OFF);
            int v = obj->Foo5a50b0::FUN_005a50b0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005a50d0")) {
            f3m_005a50d0::Foo* obj = (f3m_005a50d0::Foo*)(g_arena + FIX_OFF);
            int v = obj->Foo::FUN_005a50d0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005a50f0")) {
            FUN_005a50f0_Owner* obj = (FUN_005a50f0_Owner*)(g_arena + FIX_OFF);
            int v = obj->FUN_005a50f0_Owner::FUN_005a50f0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005a67e0")) {
            f3m_005a67e0::Kind005a67e0* obj = (f3m_005a67e0::Kind005a67e0*)(g_arena + FIX_OFF);
            bool v = obj->Kind005a67e0::FUN_005a67e0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            r->eax_v &= 0xFF;
            (void)v;
        }
        else if (!strcmp(c->target, "M005ab260")) {
            { unsigned e = call_guarded(do_m005ab260, c, r); if (e) r->exc = e; }
        }
        else if (!strcmp(c->target, "M005abc60")) {
            f3m_005abc60::C5abc60* obj = (f3m_005abc60::C5abc60*)(g_arena + FIX_OFF);
            int v = obj->C5abc60::FUN_005abc60((int)c->args[0].i);
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005acd80")) {
            f3m_005acd80::Foo5acd80* obj = (f3m_005acd80::Foo5acd80*)(g_arena + FIX_OFF);
            int v = obj->Foo5acd80::FUN_005acd80();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005acda0")) {
            f3m_005acda0::S_005acda0* obj = (f3m_005acda0::S_005acda0*)(g_arena + FIX_OFF);
            int v = obj->S_005acda0::FUN_005acda0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005acdb0")) {
            f3m_005acdb0::C5acdb0* obj = (f3m_005acdb0::C5acdb0*)(g_arena + FIX_OFF);
            obj->C5acdb0::FUN_005acdb0((int)c->args[0].i);
            r->eax_v = 0; r->edx_v = 0;
        }
        else if (!strcmp(c->target, "M005acdc0")) {
            f3m_005acdc0::Foo* obj = (f3m_005acdc0::Foo*)(g_arena + FIX_OFF);
            int v = obj->Foo::FUN_005acdc0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005acdd0")) {
            f3m_005acdd0::C5acdd0* obj = (f3m_005acdd0::C5acdd0*)(g_arena + FIX_OFF);
            int v = obj->C5acdd0::FUN_005acdd0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005ad6c0")) {
            FUN_005ad6c0_T* obj = (FUN_005ad6c0_T*)(g_arena + FIX_OFF);
            int v = obj->FUN_005ad6c0_T::FUN_005ad6c0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005ad6d0")) {
            FUN_005ad6d0_Owner* obj = (FUN_005ad6d0_Owner*)(g_arena + FIX_OFF);
            int v = obj->FUN_005ad6d0_Owner::FUN_005ad6d0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005ad6e0")) {
            FUN_005ad6e0_owner* obj = (FUN_005ad6e0_owner*)(g_arena + FIX_OFF);
            int v = obj->FUN_005ad6e0_owner::FUN_005ad6e0();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005ad730")) {
            FUN_005ad730_Owner* obj = (FUN_005ad730_Owner*)(g_arena + FIX_OFF);
            obj->FUN_005ad730_Owner::FUN_005ad730((int)c->args[0].i);
            r->eax_v = 0; r->edx_v = 0;
        }
        else if (!strcmp(c->target, "M005ada50")) {
            f3m_005ada50::Kind005ada50* obj = (f3m_005ada50::Kind005ada50*)(g_arena + FIX_OFF);
            int v = obj->Kind005ada50::FUN_005ada50();
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            (void)v;
        }
        else if (!strcmp(c->target, "M005af3c0")) {
            f3m_005af3c0::Accumulator* obj = (f3m_005af3c0::Accumulator*)(g_arena + FIX_OFF);
            bool v = obj->Accumulator::FUN_005af3c0(bits_f32(c->args[0].u));
            { unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }
            r->eax_v &= 0xFF;
            (void)v;
        }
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

static void emit_diff(const char* snapA, const char* snapB) {
    size_t off = 0;
    for (int ri = 0; ri < g_nregions; ri++) {
        Region* rg = &g_regions[ri];
        const unsigned char* a = (const unsigned char*)snapA + off;
        const unsigned char* b = (const unsigned char*)snapB + off;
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
        off += rg->size;
    }
}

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


// ---- calibration GB readback hook (patched table below) ----
struct GbEntM { const char* target; const char* sym; const char* key; int size; int tls; };
static const GbEntM GB_TABLE_M[] = {
    {"", "", "", 0, 0},  // no resolved globals
};
static void calib_gb_m(CaseDef* c) {
    for (unsigned i = 0; i < sizeof(GB_TABLE_M)/sizeof(GB_TABLE_M[0]); i++) {
        if (strcmp(c->target, GB_TABLE_M[i].target)) continue;
        DataEnt* e = find_data(GB_TABLE_M[i].sym, GB_TABLE_M[i].tls);
        if (!e) { fprintf(g_out, "GBERR %s\n", GB_TABLE_M[i].key); continue; }
        fprintf(g_out, "GB %s ", GB_TABLE_M[i].key);
        const unsigned char* p = (const unsigned char*)e->addr;
        for (int j = 0; j < GB_TABLE_M[i].size; j++)
            fprintf(g_out, "%02x", p[j]);
        fprintf(g_out, "\n");
    }
}

int main(int argc, char** argv) {
    if (argc < 4) { fprintf(stderr, "usage: driver stubmap cases out\n"); return 2; }
    g_arena = (char*)VirtualAlloc(0, ARENA_SIZE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!g_arena) { fprintf(stderr, "arena alloc failed\n"); return 2; }
    g_log = (EvRec*)(g_arena + LOG_OFF);
    g_st = (State*)(g_arena + STATE_OFF);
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
                if (!strncmp(tok, "f32:", 4)) { strcpy(a->kind, "f32"); hexval(tok + 4, &a->u); }
                else if (!strncmp(tok, "u16:", 4)) { strcpy(a->kind, "u16"); a->u = (unsigned)atoi(tok + 4); }
                else if (!strncmp(tok, "i32:", 4)) { strcpy(a->kind, "i32"); a->i = atoi(tok + 4); a->u = (unsigned)a->i; }
                else if (!strncmp(tok, "out64:", 6)) { strcpy(a->kind, "out64"); a->u = (unsigned)atoi(tok + 6); }
                else if (!strncmp(tok, "ptr:", 4)) { strcpy(a->kind, "ptr"); a->u = (unsigned)atoi(tok + 4); }
                else if (!strcmp(tok, "null")) { strcpy(a->kind, "ptr"); a->u = 0xFFFFFFFF; }
                cur.nargs++;
                tok = strtok(0, " \t\r\n");
            }
            // reset state areas
            fprintf(stderr, "case %s: memset bss %u at %p\n", cur.id, (unsigned)g_bss_size, &_harness_data_base); fflush(stderr);
            memset(&_harness_data_base, (int)cur.fill, g_bss_size);
            fprintf(stderr, "  bss ok, tls memset %u at %p\n", (unsigned)g_tls_tmpl_size, tls_block_base() + tls_anchor_off); fflush(stderr);
            memset(tls_block_base() + tls_anchor_off, (int)cur.fill, g_tls_tmpl_size);
            fprintf(stderr, "  tls ok, fixture memset\n"); fflush(stderr);
            memset(g_arena + FIX_OFF, (int)cur.fill, FIX_SIZE);
            g_st->log_count = 0; g_st->log_overflow = 0;
            fprintf(stderr, "  memsets ok\n"); fflush(stderr);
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
            fprintf(stderr, "run %s target=%s nargs=%d\n", cur.id, cur.target, cur.nargs); fflush(stderr);
            char* snapA = g_arena + SNAP1_OFF;
            char* snapB = g_arena + SNAP2_OFF;
            LARGE_INTEGER t0, t1, t2;
            QueryPerformanceCounter(&t0);
#if defined(UNIT_S_CA) || defined(UNIT_S_CE) || defined(UNIT_S_F4)
            { const SRowDef* srow = find_srow(cur.target); if (srow) s_presnapshot(srow); }
#endif
            snapshot(snapA);
            fprintf(stderr, "  snapped A\n"); fflush(stderr);
            CallRes r;
            LARGE_INTEGER c0, c1;
            QueryPerformanceCounter(&c0);
            int ok = call_target(&cur, &r);
            QueryPerformanceCounter(&c1);
            fprintf(stderr, "  called ok=%d exc=%x\n", ok, r.exc); fflush(stderr);
            snapshot(snapB);
            QueryPerformanceCounter(&t1);
            fprintf(g_out, "CASE %s target=%s cw=%04x\n", cur.id, cur.target, cur.cw);
            if (!ok) {
                fprintf(g_out, "RETERR unknown-target\n");
            } else if (r.exc) {
                fprintf(g_out, "RET exc=%08x\n", r.exc);
            } else {
                fprintf(g_out, "RET eax=%08x edx=%08x", r.eax_v, r.edx_v);
                if (r.has_f32) fprintf(g_out, " f32=%08x", r.f32bits);
                if (r.has_out64) fprintf(g_out, " out64=%016I64x", r.out64bits);
                fprintf(g_out, "\n");
            }
            emit_events();
#if defined(UNIT_S_CA) || defined(UNIT_S_CE) || defined(UNIT_S_F4)
            { const SRowDef* srow = find_srow(cur.target); if (srow) s_objread(srow, g_out); }
#endif
            emit_diff(snapA, snapB);
            calib_gb_m(&cur);   // before -> after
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
