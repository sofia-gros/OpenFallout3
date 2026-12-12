# S2-GEN-THUNK-10 STATUS — GEN family #3, slice 10 (G-D onexit-only 44 + G-E array-register 2) + step-0 wording fix

Lane: S2-GEN-THUNK-10 (generation + implementation, PC, fo3_ui, ledger-S025,
canon f3blk_00c80000)
Scope: 46 rows — G-D onexit-only family (44 rows, binary skeleton
push,call,pop,ret: push thunk; call 0x00c00d1f; pop ecx; ret) + G-E
array-register family (2 rows, skeleton push x5,call,push,call,pop,ret:
call 0x00c01f76 then onexit). PLUS step 0: RA-GEN-THUNK-7 latent-flag
wording fix (per-family duplicate-registration diagnostic + the "401
buckets" doc comment correction) — flips nothing by itself.
OUT of scope: G-C family (103 rows, adjudicated modernisation-layer
substrate by the coordinator 2026-12-05) — not touched.
Baseline: worktree A:\Project\openfo3-s2-w30, branch port/s2-w30,
HEAD verified this lane = e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d
(GEN-THUNK-8), git status clean, GEN-THUNK-9 committed nothing
(verified via git log: e738c2f on top of fa190db GEN-THUNK-7).
Baseline tests: fo3_ui 75 passed / 0 failed (GEN-THUNK-8 record).
Target file: crates/fo3_ui/src/setting_collection.rs (522 G-A + 140
G-B/G-B' entries at baseline).
Exe: playercam-work/Fallout3.exe, MD5 re-verified this lane =
cca1519163124089e768cfe336c416a5 (matches required value).
Method: generation from exe bytes only (capstone sweep of each body +
thunk bodies + helper bodies), never from ledger traces (prep defects
D1/D2 honoured; all strings/array data byte-exact from the exe).
Scratch: ~/workspace/openfallout3/step2-scratch-gen-thunk-10/

## Stage
Stage: COMPLETE for step-0 + G-E (committed locally, no push, no
ledger flips). G-D 44 rows STOPPED per the brief's stop rule (see the
stoppage section above) — coordinator adjudication required.

## COMMIT (local only, no push, no ledger flips)
30ef9dbb392dbc22d1f4d594197045ff9020c756 on branch port/s2-w30,
parent = e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d (GEN-THUNK-8, as
required). 1 file changed, 290 insertions, 3 deletions
(crates/fo3_ui/src/setting_collection.rs only). Tree clean after
commit. The full 46-row candidate table is above (G-E implemented;
G-D stopped with per-row evidence). Step-0 fix description: added the
canon G-B duplicate diagnostic format ("...already used in list.\n
Setting keys must be unique.\n", exe @0x00db8270) as a per-collection
format — SettingCollection gained a duplicate_message_format field,
new() keeps the G-A canon wording ("...in map...", exe @0x00db3a08),
new_family() uses the list wording, ensure_value_setting_collection
now builds family collections with new_family(), and its doc comment
no longer claims a 401-bucket construction for the family
collections (canon: no bucket array, head field + node chain).
Step-0 line delta: +24 / -3 of the commit's +290 / -3 (all 3
deletions are step-0 lines); header G-E doc +2; G-E block +221;
tests +43.

## Build / test (PC, w30, CARGO_TARGET_DIR=A:\tmp\s2t-w30, CARGO_BUILD_JOBS=3)
Telemetry before: RAM 49.7% in use, GPU temp ~44 C, A: free 107.9 GB,
C: free 30.9 GB (both >= 30 GB floor, OK). No cargo/rustc running
before the run or before committing. File transferred by scp,
SHA-256 verified identical both sides
(3f43a2fe335266e4774e31e4753c2014aad38b2c205a4c639135f73297a1e743).
cargo check -p fo3_ui: exit 0. cargo test -p fo3_ui: lib 74 + 1 + 2
+ 0 = 77 passed / 0 failed total = baseline 75 + 2 new slice-10
tests, exactly the pre-stated expectation.

## Generation self-check
Generator (generate10.py) re-run reproduces the final file
byte-for-byte (SHA-256 above). Naming grep
(FUN_/DAT_/Cls_/GlobalObjectO2): clean.
Fresh vs replaced: G-E 2 rows fresh (both 未実装); step-0 modifies
existing G-B machinery (no rows flipped by itself, per the brief);
G-D 44 rows not generated (stopped).

## Remaining S025 scope (after this slice)
Only the 3 bespoke rows remain as work rows (0x00c85c80, 0x00c955d0,
0x00c99510), plus the adjudicated G-C 103 rows (modernisation-layer
substrate, out of scope), the 44 STOPPED G-D rows above (pending
coordinator adjudication on the unbound-object question), and the
ledger's DATA / modernisation-layer / port-only rows.
Generated file: insertions + G-E block + tests, apart from the step-0
fix lines and 2 header doc lines. Diff vs baseline: +290 / -3.
Step-0 fix line delta (separate accounting): +24 / -3 (new list-format
const +5, collection field +2, new()/new_family() +11, register() push
line 1 changed, family-ensure comment +4/-1, family-ensure constructor
call 1 changed). Header G-E doc +2. G-E block +221. Tests +43.
Generator self-check: re-run of generate10.py reproduces the final
file byte-for-byte (SHA-256
3f43a2fe335266e4774e31e4753c2014aad38b2c205a4c639135f73297a1e743).
Naming grep (FUN_/DAT_/Cls_/GlobalObjectO2): clean.

## Expected test count (stated BEFORE running)
Baseline fo3_ui = 75 passed / 0 failed at e738c2f.
New slice-10 tests = 2 (step-0 family diagnostic wording, G-E array
construction/cleanup census).
EXPECTED post-change: cargo test -p fo3_ui = 77 passed / 0 failed.

## Step-0 strings (read from exe .rdata, byte-exact, this lane)
- G-A format @0x00db3a08: "DEFAULT: Setting key '%s' already used in
  map.\nSetting keys must be unique.\n"
- G-B format @0x00db8270: "DEFAULT: Setting key '%s' already used in
  list.\nSetting keys must be unique.\n"
The two wordings DIFFER (map. vs list.) — the fix proceeds: per-family
diagnostic format on SettingCollection; family collections use the
list wording; the G-A collection keeps the map wording. Plus the
family-ensure doc comment correction (canon 0x114 family collections
have no bucket array: head field + node chain at +0x10c/+0x110; the
port models Register/Remove behaviour with the shared machinery).

## G-E semantics (from exe bytes, this lane)
Helper 0x00c01f76(array, elem_size, count, ctor, dtor) is the CRT
vector-constructor iterator: SEH-guarded loop calling ctor (thiscall,
ecx = element) for elements 0..count-1 in order, advancing by
elem_size. A completion flag is set only after the loop; the unwind
funclet (0x00c01fc3) destroys the already-constructed prefix with dtor
(via 0x00c0073b, reverse order) ONLY if construction did not complete
(exception path). Exit thunks call 0x00c00799(array, size, count, dtor)
= vector-destructor iterator: destroys elements in REVERSE order
(last to first). NOTE vs brief: row 2's elem size is 0x54 = 84, not 24
(binary wins).
- Row 1 (line 299, VA 0x00c8b8c0): array 0x0106e350, 24 bytes x 20,
  ctor 0x004580f0, dtor 0x00458160, exit thunk 0x00d87ca0. Element
  RTTI type name TESModel: ctor writes vtable, empties the +0x04
  string member (buffer/len/cap zeroed), zeroes bytes +0x0c/+0x14 and
  pointer +0x10; dtor frees the +0x10 pointer and the string buffer.
- Row 2 (line 689, VA 0x00c9be60): array 0x01072598, 84 bytes x 2,
  ctor 0x00517010, dtor 0x00519960, exit thunk 0x00d8a270. Element
  RTTI type name Script: ctor (after base ctor) writes vtable, byte
  +0x04 = 0x11, zeroes dword fields +0x18..+0x50 and stores 0.0f at
  +0x34/+0x38/+0x3c; dtor frees pointers +0x2c/+0x30, runs sub-dtors
  and list teardowns on the +0x44/+0x4c list heads.
- Both arrays lie in .data's ZERO-FILL region (offset >= raw size
  0x126800): their static contents are all zero — the elements are
  zero-initialised storage constructed in place at startup. (An early
  read of file bytes past the raw section suggested text contents;
  that was an artefact of reading past .data raw data and is NOT
  canon data.)
NEW SEAMS (named for the RA):
- SEAM-GE1: the two arrays are modelled as typed element statics in
  this module with an explicit construction state; the initializer
  constructs elements in index order and registers one exit cleanup
  per array in the module's LIFO array-cleanup registry; the cleanup
  destroys in reverse index order (canon 0x00c00799). The exception
  unwind path of the constructor iterator (destroy-constructed-prefix
  on ctor failure) is not modelled — port constructors do not fail.
- SEAM-GE2: element internals are modelled only at the ctor/dtor
  observable field level (TESModel: string member + flag bytes +
  owned pointer presence; Script: flag byte 0x11 + zeroed fields +
  0.0f slots). Sub-object constructions inside the Script base ctor
  and the dtors' sub-dtor/list-teardown calls have no port
  counterpart objects and are not modelled (same class as
  SEAM-GBPRIME1).

## G-D STOPPAGE (per the brief's stop rule — reported, NOT invented)
All 44 G-D rows are 関数がない未実装 in the current ledger. Every row's
thunk was disassembled from the exe. Findings:
- Only 21/44 thunks have the brief's assumed shape (mov ecx, obj;
  jmp dtor). The other 23 are INLINE cleanup bodies: 17 heap-object
  virtual-dtor dispatches (read pointer global; if non-null, validity
  check via an imported function, then call [vtable+4]), 4 string-
  object frees (free buffer via the shared pool, then zero the
  object's fields), 1 special (vtable reset + member free, object in
  .rdata-adjacent storage), 1 EMPTY thunk (just ret — cleanup is a
  no-op).
- The 21 mov/jmp objects (0x0106c778..0x010728f8) are NOT GameSettings:
  zero overlap with all 522 G-A object VAs and all 139 G-B object VAs
  (mechanical check), none of the 5 reached dtors is a setting family
  dtor, and all objects are statically zero (file-backed zeros or
  .data zero-fill) — they are zero-initialised objects CONSTRUCTED BY
  OTHER CANON UNITS whose construction sites are not in these rows
  (the rows only register the exit cleanup).
- Dtor classes reached: 0x006c8220 x13 (recursive linked-list
  teardown: destroys the node chain at +0x04, freeing each node,
  then zeroes +0x00), 0x00bd12d0 x5 (container clear: iterates the
  container at +0x00, unlinks/clears each element, zeroes fields),
  0x004051c0 x1 (composite: member dtor call, then the 0x006c8220
  list teardown on the same object), 0x005e4e20 x1 (member dtor,
  then virtual-dtor dispatch on the heap pointer at +0x00),
  0x00565db0 x1 (linked-list teardown with link field +0x28 and a
  per-element dtor call, then zeroes +0x00).
- Binding check: tree-wide content grep of the whole w30 worktree
  (all .rs) for the objects' identities found NO entry for any of
  the 44 objects anywhere in the tree (they are owned by other canon
  units not yet ported in this tree). Per the brief — "if a row's
  object has NO entry anywhere in the tree, STOP and report that row
  instead of inventing one" — all 44 G-D rows are STOPPED here and
  reported for coordinator adjudication. No G-D code was generated.

## Candidate table (46 rows; verdict = ledger field 5, canonical
## ledger-S025.tsv; existing implementation = tree grep)
### G-E (2 rows — implemented this lane)
| line | row VA | verdict | parameters (exe) | existing impl |
|---|---|---|---|---|
| 299 | 0x00c8b8c0 | 関数がない未実装 | array 0x0106e350, 24 x 20, ctor 0x004580f0, dtor 0x00458160 | absent |
| 689 | 0x00c9be60 | 関数がない未実装 | array 0x01072598, 84 x 2, ctor 0x00517010, dtor 0x00519960 | absent |
### G-D (44 rows — STOPPED, see above)
| line | row VA | verdict | thunk | object | thunk/dtor class | existing impl |
|---|---|---|---|---|---|---|
| 25 | 0x00c832d0 | 関数がない未実装 | 0x00d86790 | 0x0106c778 | mov/jmp dtor 0x004051c0 | absent |
| 244 | 0x00c89ed0 | 関数がない未実装 | 0x00d876e0 | (inline/global) | INLINE string free | absent |
| 256 | 0x00c8abb0 | 関数がない未実装 | 0x00d877a0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 258 | 0x00c8adc0 | 関数がない未実装 | 0x00d878c0 | 0x0106e1e0 | mov/jmp dtor 0x006c8220 | absent |
| 259 | 0x00c8add0 | 関数がない未実装 | 0x00d878d0 | 0x0106e01c | mov/jmp dtor 0x006c8220 | absent |
| 260 | 0x00c8ae20 | 関数がない未実装 | 0x00d878f0 | 0x0106e1c4 | mov/jmp dtor 0x006c8220 | absent |
| 261 | 0x00c8ae30 | 関数がない未実装 | 0x00d87930 | (inline/global) | INLINE special | absent |
| 319 | 0x00c8d9f0 | 関数がない未実装 | 0x00d87e10 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 320 | 0x00c8daf0 | 関数がない未実装 | 0x00d886b0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 321 | 0x00c8db00 | 関数がない未実装 | 0x00d886e0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 362 | 0x00c8ee70 | 関数がない未実装 | 0x00d88980 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 365 | 0x00c8f000 | 関数がない未実装 | 0x00d889b0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 366 | 0x00c8f010 | 関数がない未実装 | 0x00d889e0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 367 | 0x00c8f020 | 関数がない未実装 | 0x00d88a10 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 368 | 0x00c8f030 | 関数がない未実装 | 0x00d88a40 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 369 | 0x00c8f040 | 関数がない未実装 | 0x00d88b60 | 0x0106ffc0 | mov/jmp dtor 0x00bd12d0 | absent |
| 370 | 0x00c8f050 | 関数がない未実装 | 0x00d88b30 | 0x0106fe64 | mov/jmp dtor 0x00bd12d0 | absent |
| 371 | 0x00c8f060 | 関数がない未実装 | 0x00d88b40 | 0x0106feb0 | mov/jmp dtor 0x00bd12d0 | absent |
| 372 | 0x00c8f070 | 関数がない未実装 | 0x00d88b50 | 0x0106ff10 | mov/jmp dtor 0x00bd12d0 | absent |
| 373 | 0x00c8f080 | 関数がない未実装 | 0x00d88a70 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 374 | 0x00c8f090 | 関数がない未実装 | 0x00d88aa0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 375 | 0x00c8f0a0 | 関数がない未実装 | 0x00d88ad0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 376 | 0x00c8f0b0 | 関数がない未実装 | 0x00d88b00 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 377 | 0x00c8f0c0 | 関数がない未実装 | 0x00d88b70 | 0x0106fe70 | mov/jmp dtor 0x00bd12d0 | absent |
| 379 | 0x00c8f170 | 関数がない未実装 | 0x00d88dd0 | 0x0106fffc | mov/jmp dtor 0x006c8220 | absent |
| 382 | 0x00c8f5e0 | 関数がない未実装 | 0x00d88de0 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 383 | 0x00c8f5f0 | 関数がない未実装 | 0x00d88e10 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 388 | 0x00c90020 | 関数がない未実装 | 0x00d88e40 | 0x01070338 | mov/jmp dtor 0x006c8220 | absent |
| 601 | 0x00c96ef0 | 関数がない未実装 | 0x00d89b60 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 612 | 0x00c974e0 | 関数がない未実装 | 0x00d89ce0 | 0x01071588 | mov/jmp dtor 0x006c8220 | absent |
| 613 | 0x00c974f0 | 関数がない未実装 | 0x00d89cf0 | 0x01071590 | mov/jmp dtor 0x006c8220 | absent |
| 614 | 0x00c97500 | 関数がない未実装 | 0x00d89c80 | 0x010715b0 | mov/jmp dtor 0x005e4e20 | absent |
| 615 | 0x00c97520 | 関数がない未実装 | 0x00d89c90 | (inline/global) | INLINE heap vdtor dispatch | absent |
| 628 | 0x00c985a0 | 関数がない未実装 | 0x00d89f60 | (inline/global) | EMPTY (ret only) | absent |
| 632 | 0x00c98bb0 | 関数がない未実装 | 0x00d89f80 | 0x01071bac | mov/jmp dtor 0x006c8220 | absent |
| 633 | 0x00c98bc0 | 関数がない未実装 | 0x00d89f90 | 0x01071bbc | mov/jmp dtor 0x006c8220 | absent |
| 634 | 0x00c98bd0 | 関数がない未実装 | 0x00d89fa0 | 0x01071bc8 | mov/jmp dtor 0x006c8220 | absent |
| 635 | 0x00c98be0 | 関数がない未実装 | 0x00d89fb0 | 0x01071bf0 | mov/jmp dtor 0x006c8220 | absent |
| 658 | 0x00c9ab90 | 関数がない未実装 | 0x00d8a0a0 | 0x01072254 | mov/jmp dtor 0x006c8220 | absent |
| 665 | 0x00c9b0a0 | 関数がない未実装 | 0x00d8a100 | (inline/global) | INLINE string free | absent |
| 681 | 0x00c9bab0 | 関数がない未実装 | 0x00d8a1f0 | (inline/global) | INLINE string free | absent |
| 682 | 0x00c9bac0 | 関数がない未実装 | 0x00d8a230 | (inline/global) | INLINE string free | absent |
| 690 | 0x00c9be90 | 関数がない未実装 | 0x00d8a290 | 0x01072678 | mov/jmp dtor 0x00565db0 | absent |
| 698 | 0x00c9cab0 | 関数がない未実装 | 0x00d8a380 | 0x010728f8 | mov/jmp dtor 0x006c8220 | absent |
No row is 合格 — no exclusions. Fresh vs replaced for the implemented
scope: step-0 fix modifies existing code (no rows); G-E 2 rows fresh.
