# S2-RA-F004-2 status — re-audit SECOND HALF of f004_0 (ledger-S038, 422 rows)

Lane: S2-RA-F004-2. VM-side only. No PC builds/tests, no ledger flips.
Scope: commit a83ed73 on A:\Project\openfo3-s2-w02 (port/s2-w02),
crates/fo3_ui/src/registered_float_settings.rs — entries 212–422 of
ALL_FLOAT_SETTINGS (file order), 211 rows. Sibling lane owns 1–211.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-f004-2/
Started 2026-12-05 07:52 JST. DONE 2026-12-05.

## Method
- Code fetched via PC `git archive a83ed73` (single tar, scp with inline
  quoted options), SHA-256 e9df002d3c3cf594624271f57bfebe79d20eadee1d7903e250115922a971aca0
  verified identical on PC and VM before extraction. PC HEAD confirmed
  a83ed738745ab41cf186efff9b8712ce86ee1d3b.
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5
  cca1519163124089e768cfe336c416a5 (matches prep record).
- Script audit_f004_2.py (capstone): for EACH of the 211 rows it independently
  re-extracted from exe bytes — the 37-byte initializer body at the init VA
  (fld [value_VA]; push ecx; fstp [esp]; push name_VA; mov ecx, object_VA;
  call ctor; push thunk_VA; call atexit-entry; pop ecx; ret — body length
  measured 37 for all 211), the name string at name_VA, the f32 bits at
  value_VA, and the atexit thunk body (mov ecx, object; jmp dtor) — then
  compared exe vs parameter table vs port (static's name/bits/kind/doc-object-VA
  + the initialize_* fn at the same position: doc init VA + referenced static).
  Full per-row record: audit_results.json in the scratch dir.

## Evidence notes (binary arbitrates)
- atexit is NOT an IAT import in this exe: the initializers' second call goes
  to the statically-linked CRT atexit entry 0x00c00d1f
  (bytes ff742404 e8bbffffff f7d8 1bc0 f7d8 59 48 c3 =
  push [esp+4]; call register-routine; neg/sbb/neg/dec success→0; pop ecx; ret).
  All 211 rows call exactly 0x00c00d1f.
- Thunk jmp targets are uniform per kind in this half: registered_base →
  dtor 0x004310a0 (×204), native_setting → dtor 0x00491490 (×7). Every thunk's
  mov ecx equals its row's object VA. (Observation: the prep record cites
  0x0043109c as row 0's dtor target; the exe bytes show 0x43109c is int3
  padding and row 0's thunk also jumps to 0x004310a0. The port encodes no
  thunk target, so this is a prep-record nit, not a port defect.)
- Zero-fill-tail values: NONE in this half. All 6 known .data zero-fill rows
  are listener_base kind, and this half contains 0 listener_base rows, so
  there was nothing to verify here; the tail-check code path ran and found
  no value VA in the .data virtual tail among the 211.

## Result: PASS 211 / 211 — NOT-PASS: none

Per-row PASS, compactly by init-VA range (all rows in each range PASS):
- entries 212–238: 0x00ceac00–0x00ceb2f0 (27)
- entries 239–248: 0x00ceb510–0x00ceb790 (10)
- entries 249–265: 0x00ceba10–0x00cebd60 (17)
- entries 266–269: 0x00cf1710–0x00cf17a0 (4)
- entries 270–273: 0x00cf1c60–0x00cf1cf0 (4)
- entries 274–294: 0x00cf1f60–0x00cf2320 (21)
- entries 295–298: 0x00cf4a50–0x00cf4ae0 (4)
- entry 299: 0x00cf4ef0 (1)
- entries 300–301: 0x00cf5310–0x00cf5340 (2)
- entries 302–307: 0x00cf5fc0–0x00cf6250 (6)
- entries 308–312: 0x00cf7dd0–0x00cf7ef0 (5)
- entries 313–315: 0x00cf84a0–0x00cf8500 (3)
- entries 316–340: 0x00cf8c00–0x00cf9330 (25)
- entries 341–343: 0x00cfad60–0x00cfadc0 (3)
- entries 344–346: 0x00cfb370–0x00cfb410 (3)
- entry 347: 0x00cfc360 (1)
- entries 348–349: 0x00cfc7c0–0x00cfc7f0 (2)
- entries 350–365: 0x00cfe4b0–0x00cfe7e0 (16)
- entries 366–396: 0x00d02000–0x00d02900 (31)
- entries 397–399: 0x00d02dc0–0x00d02e20 (3)
- entries 400–406: 0x00d82d60–0x00d82eb0 (7)
- entry 407: 0x00d83a40 (1)
- entry 408: 0x00d85340 (1)
- entries 409–418: 0x00d85640–0x00d85a10 (10)
- entries 419–422: 0x00d85d10–0x00d85da0 (4)
First row: entry 212, init 0x00ceac00, fScrollKnobIncrement:Pipboy.
Last row: entry 422, init 0x00d85da0, fForegroundMouseAccelBase:Controls.

## Structural checks
- Per-kind counts in this half (from exe ctors): registered_base 204,
  native_setting 7, listener_base 0, blend_setting 0. Consistent with the
  family totals 393/13/9/7: the sibling half must hold 189/13/9/0 (=211),
  and all 7 native_setting rows are in this half (entries 322, 338, 339,
  411, 412, 413, 414).
- Per-kind slices in the port: REGISTERED_BASE_SETTINGS 393,
  LISTENER_BASE_SETTINGS 13, BLEND_SETTINGS 9, NATIVE_SETTINGS 7 — each
  exactly the ALL_FLOAT_SETTINGS-order filter of its kind. Half membership:
  204 / 0 / 0 / 7.
- ALL_FLOAT_SETTINGS order == parameter-table (initializer) order for the
  whole 422-row module; initialize_* doc-VA order == table row order.
- Ledger traces (ledger-S038.tsv): the canon_trace parameters (object, ctor,
  name VA, value VA, thunk) agree with table+exe for all 211 rows, 0 mismatches.
- Naming grep on the committed file (FUN_/DAT_/Cls_/GlobalObjectO2): 0 hits.

## Flip-ready list (this half)
All 211 rows, entries 212–422 of ALL_FLOAT_SETTINGS — init VAs as ranged
above (full per-row list in audit_results.json). No exclusions.

No tool result was flagged during this lane. No ledger edits made.
