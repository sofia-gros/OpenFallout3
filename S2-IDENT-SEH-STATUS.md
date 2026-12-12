# S2-IDENT-SEH — SEH-00ce identification pass (123 rows, ledger-S028) — COMPLETE

VM-side binary analysis only. No implementation written, no ledger edited,
STEP2-STATUS.md untouched, no PC access. Exe: VM copy
`p12-3-scratch/Fallout3.exe`, MD5 re-verified `cca1519163124089e768cfe336c416a5` ✓.
Scratch: `~/workspace/openfallout3/step2-scratch-ident-seh/` (probe.py, probe2.py,
analyze_seh.py, analyze2.py, analyze3.py, analyze4.py, build_table.py,
seh_rows.json, **seh_identification.tsv / .json** = the 123-row deliverable).

## Row-list reconciliation

Cluster definition recovered exactly from MECH-CENSUS-2's own data
(`rows_clustered.json`): ledger-S028 work rows whose exact skeleton is the
24-insn string `push IMM; push IMM; mov eax,MEM; push eax; mov eax,MEM;
xor eax,esp; push eax; lea eax,MEM; mov MEM,eax; mov MEM,IMM; call IMM;
mov ecx,MEM; mov eax,MEM; mov edx,MEM; push IMM; call edx; push IMM;
call IMM; add esp,IMM; mov ecx,MEM; mov MEM,ecx; pop ecx; add esp,IMM; ret`.
Count = **123 exactly** ✓ (S028 work total 239 = INI2 76 + CMDINIT 34 +
SEH-00ce 123 + 6 misc, matching the census). All 123 still carry verdict
関数がない未実装 in the current ledger (lines 3–506).

## What these functions ARE (identified, 123/123)

Every body is an **MSVC CRT dynamic initializer (`.CRT$XCU`) for one static
`SettingT<GameSettingCollection>` game-setting object** — the Fallout 3
"game settings" (GMST-style) registry. Full element trace, identical in all
123 bodies except the four per-row parameters (EH handler, object, EH scope
data, atexit thunk):

1. EH3 prologue: `push -1; push <eh_handler>; mov eax,fs:[0]; …` plus the
   GS security cookie (`[0x0106ab70] xor esp`). The handler stub (per-row,
   e.g. 0x00c5ba5a) is the compiler's EH trampoline: cookie check via
   0x00c0018c, `mov eax,<EH scope data in .rdata>`, `jmp 0x00bffe4e`
   (__CxxFrameHandler3). Scope data verified per row: magic 0x19930522,
   maxState 1, one unwind-map entry whose funclet (at handler−0xa) does
   `mov ecx,<own object>; jmp 0x00401e90` (base `Setting` cleanup: reset
   vtable to 0x00db389c, free name if it begins with 'S') — 123/123.
2. `call 0x00403080` = **GameSettingCollection lazy-singleton ensure**:
   if `[0x010701a8]==0`, allocate 0x120 bytes via the memory manager
   (0x1090a78 / 0x0086b930), construct via 0x00402fb0, set vtable
   0x00db3a64 (RTTI `.?AVGameSettingCollection@@`), store the singleton.
3. `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>;
   call edx` = **Register(setting)**: vtable+4 resolves statically to
   0x00402ef0, which inserts the setting into the collection's map at
   this+0x10c keyed by its name string ([obj+8]); on a duplicate key it
   prints `"DEFAULT: Setting key '%s' already used in map.\nSetting keys
   must be unique.\n"` (string @0x00db3a08).
4. `push <atexit_thunk>; call 0x00c00d1f` (_atexit): the thunk is
   `mov ecx,<own object>; jmp 0x00403170` — the `SettingT` destructor,
   which re-ensures the singleton, unregisters via vtable+8 = 0x00402ba0,
   resets the vtable to base `Setting` (RTTI `.?AVSetting@@`, vtable
   0x00db389c) and frees a heap name — 123/123.
5. EH teardown, `ret`.

The object itself is a **12-byte statically-initialised `.data` record**
{vtable = 0x00db3a94 (RTTI `.?AV?$SettingT@VGameSettingCollection@@@@`),
value union, name `char*` into `.rdata`}. The value field decodes by the
name's first letter: `i…` = int32 (62 rows), `f…` = float32 bits (32),
`s…` = `char*` default string (29, resolved per row, e.g.
sActionPointsPunch → "Punch"). All 123 names resolved from `.rdata`
(iCollFreq, iLowDamp, …, full list in the TSV). Each initializer VA appears
exactly once as a dword in the `.rdata` `.CRT$XCU` table (slots
0x00da18c8–0x00da6cf0 region, interleaved with other ledgers' initializers),
in ascending-VA order — confirming dynamic-initializer placement.
Object addresses form 13 stride-12 runs between 0x00f660d0 and 0x00f70e0c
(gaps are other collections' setting records, not this cluster).
Object-level cross-check vs INI2: **SEH objects ∩ INI2 objects = ∅**
(INI2's objects are zero-initialised records at 0x0106ce58… constructed by
0x0043b7f0 — a different collection), consistent with INI2-PREP's VA-level ∅.

Note on the ledger traces: they attribute 0x00403080 and the Register call
as "inside Setting::Setting()" — the binary shows there is no per-object
ctor call at all; the object is static data, and both calls sit directly in
the initializer body. The traces' identities are stand-ins, as GEN-3 said.

## Classification counts

| Class | Rows |
|---|---|
| IDENTIFIED | **123** |
| GROUPED | 0 (no row needs the weaker class — every row is individually identified; sub-families below are drafting groups, not identification fallbacks) |
| MODERNIZATION-CANDIDATE | 0 — argued negative: the SEH/cookie frame is substrate, but the payload (lazy-singleton creation, name-keyed Register with duplicate warning, atexit Unregister) is game-visible computation with observable effects; the row cannot be dropped as pure CRT substrate |
| STILL-BLOCKED | 0 |

## Sub-family structure (for drafting, all one skeleton)

- By value type: **I-62** (int settings — XP reward/level tables, skill
  thresholds, Havok iCollFreq/iLowDamp/iHighDamp/iUpdateGroups…),
  **F-32** (float settings — ActionPoints costs, fHavokTauRatio,
  fTargetSearchRadius, projectile/pathing…), **S-29** (string settings —
  sActionPoints* labels, sCrimeType*, sSkillLevel*, s*Text UI strings).
- By theme in CRT order: Havok defaults (5) · ActionPoints (38) · XP
  kill/hack/lock/speech tables (51) · crime/skill labels+thresholds (15) ·
  UI message-box texts (8) · tail misc (6).

## Draft-slice proposal

One generation slice, **SEH-GSC-1 (123 rows)**, reusing the INI programme's
shape: model `GameSettingCollection` (lazy singleton, name-keyed map,
Register with the duplicate-key warning, Unregister) + the 123 records as a
static table generated from `seh_identification.tsv` (name + typed default
per row), each row's initializer = ensure-singleton → register → atexit-hook
equivalent. Placement candidate: a new game-settings module in **fo3_ui**
beside `ini.rs` / `ini_registry.rs` (the port's only existing settings
machinery, per the ledger's own port-search text) — e.g.
`crates/fo3_ui/src/game_settings.rs`. Split tests by sub-family:
I-62 / F-32 / S-29 value-decode tests (~1/row) + registration-order test
(CRT order = ascending VA) + duplicate-key warning test + unregister/atexit
test + lazy-singleton test. **Estimated tests: ~130–250** (~1–2/row).
Prerequisite modelling decisions: none beyond the collection model itself
(no equivalent of CMDINIT's FUN_00401db0 open question — Register's target
and semantics are fully read from the binary above).

Deliverable: `step2-scratch-ident-seh/seh_identification.tsv` (+ `.json`) —
123 rows × VA, ledger line, identity, setting name, typed default value,
object/EH/atexit/CRT-slot addresses, placement candidate, evidence.
