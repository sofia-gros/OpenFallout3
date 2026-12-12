# S2-RA-GEN-THUNK-7 STATUS — RA G-B slice 7 (100 rows)

Lane: S2-RA-GEN-THUNK-7 (VM, READ-ONLY re-audit)
Scope: GEN-THUNK slice 7, first 100 G-B rows ledger-S025 lines 104–711
(97 中身が違う + 3 未実装), commit fa190db26fe9f41c711e78d1cefc80842aab15a8.
Exe: playercam-work/Fallout3.exe MD5 re-verified =
cca1519163124089e768cfe336c416a5 ✓ (exe arbitrates; generation follows binary)
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-7/
(audit.py, mydis.py, exe_rows.json, committed.rs, parent.rs, added_lines.txt,
ctors.txt, dtors.txt, coll_fns.txt, mapfns.txt)

## VERDICT: 100/100 PASS (per-row, exe bytes vs committed code)
No row FAIL. Three seam judgements below: GB1 NON-BLOCKING (with one
latent flag), GB2 NON-BLOCKING, GB3 NON-BLOCKING. Two lane-prose
undercounts flagged (not code defects).

## Commit / diff proof
- PC w30: HEAD fa190db, parent = 01cb09954a5d9b400ee3db06e10846949ae7cd8a
  (GEN-THUNK-6) ✓; git show --stat = 1 file, +1148 / −0
  (crates/fo3_ui/src/setting_collection.rs only) ✓.
- Fetched file CRLF-normalised SHA-256 =
  4446351fa944eaf889dddf96a35fcfde51be3279e2be760984e3e2b8f52d6a5c —
  identical to PC certutil hash of the git-show output AND to the lane's
  claimed transfer hash (cross-proof) ✓.
- Diff vs parent = pure insertions in 3 hunks (2 module-doc lines +
  1077 + 69); zero deleted/changed lines. The 522 G-A entries are
  byte-identical (parent file's 522 GameSetting names re-extracted =
  522, all untouched) ✓.

## Ctor bodies (verified in exe, all 3, full disassembly in ctors.txt)
Instruction-identical shape confirmed per ctor: SEH frame; thiscall
ecx=obj; eax=[esp+0x20] (name, caller's 2nd push) → [obj+8];
ecx=[esp+0x24] (value, caller's 1st push) → [obj+4]; [obj+0]=family
vtable; lazy-create: if singleton null, alloc 0x114 via pool ecx=
0x01090a78 call 0x86b930, inline init [+0x108]=0, byte[+4]=0,
[+0x10c]=0, [+0x110]=0, [+0]=collection vtable, store singleton;
call [collection vtable+4] Register(obj); ret 8. Constants byte-exact:
- 0x0043b7f0: obj vt 0x00db8684 / singleton [0x0116d6f4] / coll vt 0x00db84ec
- 0x00491570: obj vt 0x00db8fd0 / singleton [0x0117957c] / coll vt 0x00db8d44
- 0x005752c0: obj vt 0x00de7728 / singleton [0x01072b18] / coll vt 0x00de76f4
Placement claim ✓: no G-B ctor touches the G-A singleton [0x010701a8]
(G-A ensure 0x00403080 allocs 0x120, coll vt 0x00db3a64 — distinct).
Full initializer bodies printed end-to-end for one row per ctor
(lines 104 / 248 / 705): push value first, push name second, mov ecx
obj, call ctor, push thunk, call 0x00c00d1f, pop ecx, ret ✓.
All 100 thunk bodies also verified: mov ecx = the row's obj; jmp =
the family dtor (0x4310a0 / 0x43ba00 / 0x575420 by ctor) — 100/100 ✓.

## Per-row audit (ALL 100, independent parse — audit.py)
Row set derived independently from prep sweep.json G-B skeleton sorted
by ledger line (lines 104–711, verdicts read from ledger-S025.tsv
directly: 97 differing + 3 unimplemented ✓). For each row: pushes,
mov ecx obj, ctor target, thunk, name cstring from .rdata byte-exact,
compared against the committed static + VALUE_SETTINGS_SLICE7 table
entry (family + order) + initializer fn (family):
- name / value bits / string value bytes: 100/100 MATCH (0 FAIL).
- String rule: name prefix s/S ⇔ arg2 is a .rdata cstring — 0
  mismatches (all 100 arg2 are push-imm; 34 string rows).
- Shared default string at 0x00db9388 read from exe =
  "No Default string.  Must be loaded from INIFile" — TWO spaces after
  "string." confirmed byte-exact in exe AND in all committed literals.
  NOTE: 11 slice rows point at 0x00db9388 (ledger lines 115–125), not
  8 as the lane status header (echoing prep D2) says — prose undercount
  only; every row's literal is byte-correct.
- Per-ctor split, counted independently from exe: 0x0043b7f0 ×82,
  0x00491570 ×11, 0x005752c0 ×7 (= lane's A 82 / B 11 / C 7; family
  mapping consistent: every row's committed family = its ctor's family,
  table order = ledger order, 100/100).
- Escapes verified byte-exact incl. "Data\\", "Saves\\", the \"%s\"
  string, and the CRLF-terminated string (line 130).

## Family dtors (verified in exe, all 3 — dtors.txt)
Identical shape: [obj]=family obj vtable; ensure SAME family
singleton (same 0x114 lazy-create); call [coll vtable+8] Remove(obj);
[obj]=0x00db389c (shared base vtable); name=[obj+8]; free name via
pool 0x86ba60 ONLY if name non-null AND first byte == 0x53 ('S',
uppercase only — cmp byte [esi],0x53). Which of the 100 names trigger
the free: NONE — 0 names start with 0x53; 34 start with lowercase 's'
(0x73), which does NOT pass the gate.

## Disjointness (mechanical)
- G-B 100 names ∩ G-A 522 names (parent file) = ∅ ✓
- G-B 100 names ∩ w05 S026 set (w05 setting_collection.rs @ 9b3c3e31,
  1,275 distinct names, same source RA-GEN-THUNK-6 used) = ∅ ✓
- Names unique within slice: 100/100 (hence unique per family).

## Generator provenance
Lane scratch gb_all_rows.json (first 100) compared field-by-field
(obj, ctor, thunk, name_ptr, name, value bits / value string, ledger
line) against MY independent exe reads: 100/100 MATCH, 0 mismatches
(full-table, stronger than the required sample).

## Naming grep over added lines (1,148)
FUN_ / DAT_ / Cls_ / GlobalObjectO2: 0 hits. Canon-address-style hex
outside the settings' own value-bit literals: 0 hits. PASS.

## Seam judgements
Collection facts from the exe (basis for GB1): all three G-B
collection vtables (0x00db84ec / 0x00db8d44 / 0x00de76f4) have IDENTICAL
entries — +4 Register = 0x0042b500 and +8 Remove = 0x0042b5e0 are the
same functions for every family (and different from G-A's 0x402ef0 /
0x402ba0). The G-B collection is 0x114 bytes with NO bucket array:
its map is a head-field + 8-byte node chain at +0x10c/+0x110
(insert 0x49fac0). Register walks the chain comparing name strings
(0xc009eb); on duplicate name it emits a diagnostic (push name, push
format @0x00db8270, call 0xa9d9e0) and does NOT insert; otherwise
inserts. Remove (0x421610) unlinks by POINTER identity.
- SEAM-GB1 (per-family singletons reuse SettingCollection; 0x114
  internals not modelled field-by-field): NON-BLOCKING for these 100
  rows. Reasons: (a) Register/Remove are literally the same canon
  functions across all 3 families, so one shared implementation is
  canon-shaped; (b) the observable outcomes for these rows — dedup-by-
  name on register, removal of the registered object, registered
  counts 82/11/7, name lookup result — are reproduced by the port's
  SettingCollection (register dedups by name; remove-by-name equals
  remove-by-pointer here because names are unique per family and each
  object registers once — both proven above); (c) no element of any of
  the 100 row bodies iterates the collection or exposes its internal
  layout/order, so list-vs-401-bucket internals are unobservable for
  these rows. TWO LATENT FLAGS (not triggered by any of the 100 rows;
  recommend a later lane fix before any duplicate-named G-B
  registration exists): (1) canon G-B duplicate diagnostic text is
  "DEFAULT: Setting key '%s' already used in list.\n…" (@0x00db8270)
  but the port records the G-A wording "…in map.\n…" (@0x00db3a08)
  for family collections too; (2) the port's family-ensure doc comment
  says "バケット数 401 で生成" — canon G-B collections have no buckets
  (comment-level only).
- SEAM-GB2 (per-family exit cleanups): NON-BLOCKING. Canon: each dtor
  ensures its own family singleton then Removes from it; port's
  run_value_setting_exit_cleanups does exactly ensure+remove per
  recorded family, in global LIFO (atexit) order. Unmodelled dtor side
  effects (vtable resets, 'S'-gated name free) are the same class as
  G-A's accepted seams — and the name free provably never fires for
  these 100 names (gate byte 0x53, 0 matches).
- SEAM-GB3 (statics + family initializers instead of ctor-written
  storage): NON-BLOCKING. Same representation G-A used; canon ctor's
  observable writes (value @+4, name @+8, registration into the family
  collection, atexit registration — in that order) are reproduced by
  the static + initialize_value_setting (ensure → register → cleanup
  registration). Per-family object-vtable identity is carried by the
  family argument, and the three canon object vtables differ only in
  their slot-0/slot-1 targets, which are not elements of these rows.

## Lane prose flags (no code impact)
1. Shared-default-string row count: lane says 8, exe shows 11 in this
   slice (lines 115–125). 2. Task brief's per-ctor listing order
   aside, lane's own A/B/C split (82/11/7) is correct.

## Stage
COMPLETE. READ-ONLY: no code changes, no ledger edits, no commits.
PC test counts (65→70) are the lane's claim, not re-run by this lane;
the verdict rests on the exe-bytes vs committed-code comparison.
