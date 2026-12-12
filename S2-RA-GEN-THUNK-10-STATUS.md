# S2-RA-GEN-THUNK-10 STATUS — RA GEN-THUNK slice 10 COMMITTED part only (step-0 fix + 2 G-E rows)

Lane: S2-RA-GEN-THUNK-10 (VM, READ-ONLY re-audit)
Scope: commit 30ef9dbb392dbc22d1f4d594197045ff9020c756 on PC worktree
A:\Project\openfo3-s2-w30 (branch port/s2-w30, parent e738c2f5 GEN-THUNK-8),
ONE file crates/fo3_ui/src/setting_collection.rs (+290/-3): (a) STEP-0
wording fix, (b) 2 G-E array-register rows (ledger-S025 lines 299, 689).
44 G-D rows STOPPED by lane, NOT in commit — NOT audited here (coordinator
deferral adjudication in STEP2-STATUS.md stands outside this lane).
Exe: playercam-work/Fallout3.exe MD5 re-verified this lane =
cca1519163124089e768cfe336c416a5 ✓ (exe arbitrates over ledger/briefs/prose)
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-10/
(audit.py, exe_dump.txt, extra.txt, committed.rs, parent.rs, diff_raw.txt,
added_lines.txt)

## VERDICT
- **Step-0 fix: CORRECT** (evidence below; no behaviour change beyond the
  diagnostic text + one doc comment).
- **G-E line 299 (VA 0x00c8b8c0): PASS**
- **G-E line 689 (VA 0x00c9be60): PASS**
- **SEAM-GE1: NON-BLOCKING** — **SEAM-GE2: NON-BLOCKING** (reasons below,
  GE2 with a latent note on the TESForm base-ctor fields).

## Commit / diff proof
- PC w30 git log: HEAD 30ef9dbb392dbc22d1f4d594197045ff9020c756, parent =
  e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d (GEN-THUNK-8) ✓; git status clean;
  git show --stat = 1 file, +290 / −3 (setting_collection.rs only) ✓.
- Fetched committed file SHA-256 =
  3f43a2fe335266e4774e31e4753c2014aad38b2c205a4c639135f73297a1e743 —
  identical to the PC certutil hash of the git-show blob AND to the lane's
  claimed transfer hash (cross-proof) ✓, no CRLF in transit.
- Parent file SHA-256 =
  f39f42bf4fbbaf9da08736ecc5a80791f2d748f4463f5090705da03b04e233c5
  = RA-GEN-THUNK-8's committed-file hash ✓ (slice-8 anchor).
- Every changed line accounted (per-hunk): header G-E doc +2; step-0
  +24/−3 (list-format const +5, collection field +2, new()/new_family()
  +11, register() push line +1/−1, family-ensure comment+code +5/−2);
  G-E block +221; tests +43. Total +290/−3 ✓. All 3 deletions are step-0
  lines. Everything outside these hunks is byte-identical to the parent —
  the GEN-THUNK-8 (and all prior) prefix is untouched apart from the
  step-0 fix lines + G-E additions ✓.

## STEP-0 FIX — CORRECT
Strings read from exe .rdata byte-exact by this lane:
- @0x00db3a08: "DEFAULT: Setting key '%s' already used in map.\nSetting
  keys must be unique.\n" ✓ as claimed (G-A)
- @0x00db8270: "DEFAULT: Setting key '%s' already used in list.\nSetting
  keys must be unique.\n" ✓ as claimed (G-B)
(a) Both byte-exact, differing only in map./list. ✓
(b) Per-family genuinely implemented, traced in committed code:
  SettingCollection gains `duplicate_message_format: &'static str`;
  new() sets it to the map format, new_family() to the list format, and
  the two constructors are otherwise identical (same 401-bucket map,
  same empty diagnostics). register() pushes
  `self.duplicate_message_format.replace("%s", name)`.
  Construction sites (grep, production code): the G-A singleton is built
  ONLY by ensure_setting_collection() via new() → "map." ✓ (unchanged
  from parent); ALL family collections (the single
  VALUE_SETTING_COLLECTIONS[3] array for families A/B/C) are built ONLY
  by ensure_value_setting_collection() via new_family() → "list." ✓.
  Default delegates to new(). No other struct-literal or constructor
  site exists in production code.
(c) Doc-comment correction accurate: the old "バケット数 401 で生成"
  line is replaced by a comment stating canon family collections have
  no bucket array and manage names by a head field + node chain, with
  the port reproducing observable Register/Remove behaviour via the
  shared machinery — exactly RA-GEN-THUNK-7's exe finding (0x114-byte
  collections, head/node chain at +0x10c/+0x110, no buckets) ✓.
(d) New test slice10_step0_family_duplicate_diagnostic_uses_list_wording
  asserts BOTH wordings byte-exactly (family → "…already used in list.\n
  Setting keys must be unique.\n" for 'sEnvReduceColor:Weather', and
  new() → the "map." wording), plus registered_count stays 1 ✓.
No-behaviour-change check: the diff inside pre-existing code is exactly
the field add, the two constructor bodies, the one register() push
line, and the ensure_family comment+call line. Registration semantics
(find-by-name → diagnostic + no insert; else insert) are line-identical
to the parent apart from the format source. ✓

## G-E ROWS — exe evidence (all disassembled by this lane, exe_dump.txt)
Helper 0x00c01f76 (vector-constructor iterator, ret 0x14 = 5 args
array/size/count/ctor/dtor): SEH frame; loop i = 0..count-1 calling
ctor (thiscall, ecx = current element), advancing the cursor by
elem_size each step — construction IN INDEX ORDER; completion flag
[ebp-0x20] set to 1 only after the loop. Unwind funclet 0x00c01fc3:
if flag == 0, calls 0x00c0073b(array_cursor, size, constructed_count,
dtor), which walks BACKWARD (ptr -= size before each call, count
decremented) — destroys the constructed prefix in REVERSE order, only
on the exception path ✓ as the lane described.
Exit helper 0x00c00799 (vector-destructor iterator): cursor =
array + size*count, then loop count times { cursor -= size; call
dtor } — destroys in REVERSE order (last to first) ✓.
Zero-fill: .data raw data ends at VA 0x0106c800 (raw size 0x126800,
virtual size 0x2316188). Both array VAs are >= that and inside .data's
virtual extent → BSS-style zero-initialised storage ✓.

### Line 299, VA 0x00c8b8c0 — PASS
Body (10 insns, byte-exact): push 0x00458160 (dtor); push 0x004580f0
(ctor); push 0x14 (count 20); push 0x18 (elem size 24); push
0x0106e350 (array); call 0x00c01f76; push 0x00d87ca0 (thunk); call
0x00c00d1f (onexit); pop ecx; ret ✓ all 5 pushes + both calls as claimed.
Exit thunk 0x00d87ca0: push dtor 0x00458160, 20, 24, 0x0106e350; call
0x00c00799 ✓ (reverse destruction).
Element ctor 0x004580f0: [obj] = 0x00dbd850, whose RTTI TypeDescriptor
name = ".?AVTESModel@@" ✓; string member at +0x04 emptied (buffer ptr
[+0x04] = 0, words [+0x08]/[+0x0a] = 0); byte [+0x0c] = 0; dword
[+0x10] = 0; byte [+0x14] = 0. (Its one call, to 0x004019c0, is gated
on the string buffer being non-null AFTER it was just zeroed — dead
branch.) Dtor 0x00458160: resets vtable, frees [+0x10] via pool
0x86ba60 if non-null, frees the +0x04 string buffer if non-null,
zeroes +0x04/+0x08/+0x0a/+0x0c/+0x10.
Port TesModelObject: construct() writes exactly empty text, flag
(+0x0c) false, owned (+0x10) None, tail_flag (+0x14) false, plus
constructed=true standing for the vtable write; destroy() frees the
owned/string members by dropping them and returns to the zeroed
state. Every ctor/dtor-observable write of THIS element type is
reproduced ✓. Array modelled as [TesModelObject; 20], zeroed ✓.

### Line 689, VA 0x00c9be60 — PASS
Body (10 insns, byte-exact): push 0x00519960 (dtor); push 0x00517010
(ctor); push 2 (count); push **0x54 (elem size 84 — read from the push
immediate by this lane; the brief's 24 was wrong, the lane correctly
followed the binary)**; push 0x01072598 (array); call 0x00c01f76;
push 0x00d8a270 (thunk); call 0x00c00d1f; pop ecx; ret ✓.
Exit thunk 0x00d8a270: push dtor 0x00519960, 2, 0x54, 0x01072598;
call 0x00c00799 ✓.
Element ctor 0x00517010: calls base ctor 0x00456190 first, then
[ obj ] = 0x00dd3d0c, RTTI TypeDescriptor ".?AVScript@@" ✓; byte
[+0x04] = 0x11 ✓; zeroes dwords +0x18,+0x1c,+0x20,+0x24,+0x28,+0x2c,
+0x30,+0x40,+0x44,+0x48,+0x4c,+0x50 (12 dwords); fldz stores 0.0f at
+0x34/+0x38/+0x3c ✓; also a TLS byte store ([tls+0x250] = 0, global
side effect, not an element field). Dtor 0x00519960: resets vtable,
frees [+0x30] then [+0x2c] via the pool, calls sub-dtors 0x00519660 /
0x005196e0 (list teardowns on the +0x4c / +0x44 heads), 0x006c8220 on
both list heads, then base dtor 0x00455a70 ✓ as the lane described.
Port ScriptObject: construct() writes flag = 0x11, floats = [0.0; 3],
words = [0; 12] — the 12 zeroed dwords are EXACTLY the derived ctor's
12 zeroed dword offsets (the +0x18..+0x50 range minus the 3 float
slots), counted from the exe by this lane ✓ — plus constructed=true
for the vtable. Array modelled as [ScriptObject; 2], zeroed ✓.
Construction/destruction ORDER (both rows): port initializers
construct in index order, then register one exit cleanup (canon:
helper loop, then onexit push); run_startup_array_exit_cleanups runs
registrations in LIFO order and destroys each array in reverse index
order (canon 0x00c00799) ✓.

## Seam judgements
- SEAM-GE1 (ctor-exception unwind of 0x00c01f76 not modelled):
  **NON-BLOCKING**. (1) TESModel ctor cannot throw on this path: it
  performs only stores; its single call is on a branch that is dead
  because the string buffer was zeroed two instructions earlier, and
  it allocates nothing — the unwind funclet's flag==0 branch is
  unreachable for array 1. (2) Script's derived ctor after the base
  call performs only stores and cannot throw; a throw could only
  originate inside the TESForm base ctor's external calls, and a
  throw during static initialization leaves no post-init observable
  state (no constructed array, no registered cleanup, process init
  fails) — there is no success-path trace element for the port to
  diverge from. (3) The port's constructors are infallible field
  stores, so its success path is element-identical to canon's only
  observable path; the registered exit cleanup exists in canon only
  when construction completed, which the port reproduces.
- SEAM-GE2 (element internals only at ctor/dtor-observable field
  level): **NON-BLOCKING**. For TESModel the port writes EXACTLY the
  ctor's observable writes (enumerated above — no field missed). For
  Script the port writes exactly the DERIVED ctor's observable writes
  (0x11 flag, 12 zeroed dwords, 3 float slots, vtable-as-constructed).
  What is not modelled is the TESForm BASE ctor 0x00456190's writes
  (vtable 0x00dbd194 → RTTI ".?AVTESForm@@"; [+0x10]=[+0x14]=0;
  byte [+0x04]=0, later overwritten by 0x11; dword [+0x08]=8; dword
  [+0x0c] computed from global state, 0 or 0x800 path; plus its global
  registry/counter side effects) and the dtors' sub-dtor/list
  teardowns — sub-object construction belonging to TESForm's own
  canon unit, with no port counterpart object, the same accepted
  class as SEAM-GBPRIME1. For freshly constructed elements the lists
  are empty and the freed pointers null, so none of it changes these
  two rows' observable construction/destruction outcomes.
  LATENT NOTE (not a blocker for these rows): when TESForm's own
  rows are ported/audited, its ctor fields (+0x08 = 8, +0x0c computed)
  must be modelled there; a future Script user that reads +0x08/+0x0c
  before that port exists would diverge.

## Naming grep over added lines (290)
FUN_ / DAT_ / Cls_ / GlobalObjectO2: 0 hits. Canon VA-style hex
(>= 4 hex digits / addresses): 0 hits — the only 0x literals in added
lines are field OFFSETS in comments (+0x04/+0x0c/+0x10/+0x14/+0x18/
+0x34/+0x38/+0x3c/+0x2c/+0x30, layout data of the same accepted class
as prior slices) and the value constant 0x11. Type names TESModel /
Script in port code (TesModelObject / ScriptObject) are canon RTTI
type names read from the exe TypeDescriptors (".?AVTESModel@@" /
".?AVScript@@", verified above) — canon DATA, not decompiler
identifiers or addresses. PASS.

## Stage
COMPLETE. READ-ONLY: no code changes, no ledger edits, no commits.
PC test counts (75 → 77) are the lane's claim, not re-run by this
lane; the verdict rests on the exe-bytes vs committed-code comparison.
