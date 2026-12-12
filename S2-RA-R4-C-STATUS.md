# S2-RA-R4-C — READ-ONLY re-audit of d4a0025 (port/s2-w85) — COMPLETE

Subject: bhkSimpleShapePhantom, bhkCachingShapePhantom destructors (ledger-G051.tsv lines 113 / 132, field-2 class names)
Base 81fcfab → commit d4a00257cdcef6ea4721014f7a76e64260677e58, one file crates/fo3_nif/src/bhk_runtime_dtors.rs.
Exe: p12-3-scratch/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — VERIFIED by this lane.
All disassembly below is this lane's own objdump run (step2-scratch-ra-r4c/disasm_all.txt); RTTI chains resolved by this lane's own PE reader. Judged against the BINARY only; implementer/prep records were not used as source.

## Diff integrity
- PC ls-tree at d4a0025: blob 85cf032e6982fa913bf2a3397517f298b0e9a7c0; at 81fcfab: 1355f83ecf120f9fa43091ea5c3aaeb3e7845fb3.
- This lane fetched both revisions' file contents via git show and recomputed the git blob SHA-1 locally: BOTH MATCH the ls-tree values.
- Append-only CONFIRMED: git show stat = 1 file, +332/−0; and the base file is a byte-identical PREFIX of the d4a0025 file (+11,664 bytes appended, zero base bytes changed). Therefore R4-A/R4-B rows' code is byte-identical to base, and the shared BhkShapeRuntimeState / destroy_havok_shape / teardown_havok_shape_members are unchanged (Window 60 width audit: shared state UNCHANGED — explicitly stated; no width change in this slice).

## Canon facts (own disassembly)
- 0x90e490 (bhkSimpleShapePhantom): SEH prologue; `mov [esi],0xdce334` @90e4b8; `call 0x8f7ef0` @90e4c6; `sub dword [0x10f32a0],1` @90e4cb (plain, NOT interlocked); `call 0x90da10` @90e4dc; SEH epilogue; ret.
- 0x945800 (bhkCachingShapePhantom): SEH; `mov [esi],0xe3314c` @945828; `call 0x8f7ef0` @945836; `sub dword [0x1169150],1` @94583b (plain); `call 0x90da10` @94584c; ret.
- RTTI (vtable−4 → COL → TD name at TD+8, own reader): 0xdce334 → COL 0xec64a0 → TD .?AVbhkSimpleShapePhantom@@ ✓; 0xe3314c → COL 0xee1f10 → TD .?AVbhkCachingShapePhantom@@ ✓; base reset table 0xdce194 → COL 0xec63d8 → TD .?AVbhkShapePhantom@@ ✓ (so 0x90da10 IS bhkShapePhantom's dtor; its own body: reset 0xdce194, call 0x8f7ef0, sub [0x10f3270],1, call 0x90c250).
- Shared teardown 0x8f7ef0 (own disasm): `cmp [esi+0x08],0; je skip` → gated: load [esi] table, `call [table+0x8c]` with arg 0; then re-read [esi], `call [table+0xa4]` with arg 1, unconditional. Exactly the ledger/port shape.
- Deleting wrappers (own disasm): 0x4e6560 calls 0x90e490, `test flag,1`, on set `push 0x18; push this; call 0x89ec10` → extent 0x18 ✓. 0x8e8b10 calls 0x945800, identical flag-gated free of 0x18 ✓.
- Unmodelled-tail judgment (the disclosed +0x14..+0x18 note): VERIFIED SOUND. In both bodies the only object access is the [this] table-word store; in 0x8f7ef0 the only object accesses are the [this+0x08] null-test and [this] table loads (slot loads are through the TABLE, not the object). NO read or write at or beyond +0x0c exists in either body or the shared teardown — the +0x0c..+0x18 tail carries no computation, so modelling state only up to +0x14 with the 0x18 extent recorded as a per-class const is a faithful match. No FAIL element here.

## Per-row verdicts

### G051:113 bhkSimpleShapePhantom — PASS
- vtable reset 0xdce334 before any other effect ✓ (port: destroy_havok_shape sets state.vtable = BHK_SIMPLE_SHAPE_PHANTOM_TABLE_WORD = 0xdce334 first)
- shared teardown 0x8f7ef0: gated slot +0x8c arg 0 iff [+0x08]≠0, then unconditional slot +0xa4 arg 1 ✓ (shared teardown_havok_shape_members, unchanged from base)
- plain wrapping dword decrement of counter 0x10f32a0, in position after teardown, before base ✓ (port: caller-supplied u32 counter via decrement hook; decrement_bhk_instance_counter = wrapping_sub(1), u32 width)
- base call 0x90da10 = bhkShapePhantom dtor ✓ (port: base_destroy hook, last step)
- extent 0x18 ✓ (BHK_SIMPLE_SHAPE_PHANTOM_EXTENT = 0x18 const; wrapper-side, not in body — matches canon)
- No other elements in the canon body (SEH frame is compiler scaffolding, outside the trace convention of this family).

### G051:132 bhkCachingShapePhantom — PASS
- vtable reset 0xe3314c ✓ (BHK_CACHING_SHAPE_PHANTOM_TABLE_WORD = 0xe3314c)
- shared teardown 0x8f7ef0, same gated/unconditional pair ✓
- plain wrapping decrement of counter 0x1169150 ✓ (same hook mechanism, per-class counter cell)
- base call 0x90da10 = bhkShapePhantom dtor ✓
- extent 0x18 ✓ (BHK_CACHING_SHAPE_PHANTOM_EXTENT = 0x18)

## Tests (7 new, in appended mod s2_r4c_bhk_dtor_tests — counted by this lane: exactly 7 #[test])
Per class (×2): (1) full order — event sequence gated_release(flag=0) → final_release(flag=1) → counter_decrement → base_shape_phantom, with the reset table word (dce334 / e3314c) recorded INSIDE every hook event, counter 5→4, member word and patterned reserved regions untouched; (2) null-member gate-off — gated release absent, all other steps identical; (3) empty state — counter 0 wraps to 0xFFFF_FFFF, releases still run. Plus (7) extent/table-word const test: both extents 0x18, both table words exact and distinct. These pin trace-derived behaviour (order, gate, wrap, reset position, base identity). This lane did not re-run the suite (READ-ONLY VM lane; implementer reported 156 passed / 0 failed on PC = 149 base + 7 — consistent with the test count verified here).

## Naming grep on the appended diff
No FUN_ / DAT_ / Cls_ / GlobalObjectO2 / ?? mangled names in the +332 lines (grep clean). New symbols are plain descriptive names (destroy_bhk_simple_shape_phantom, destroy_bhk_caching_shape_phantom, per-class table-word/extent consts).

## Verdict
**R4-C: PASS / PASS** — both rows element-by-element identical to the binary; append-only and R4-A/R4-B byte-identity confirmed by blob SHA-1; shared state unchanged; disclosed unmodelled-tail note verified sound from the binary (no access ≥ +0x0c in either body or the shared teardown).
