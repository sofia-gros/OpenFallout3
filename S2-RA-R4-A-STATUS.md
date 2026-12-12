# S2-RA-R4-A — STATUS: COMPLETE — ALL 3 ROWS PASS
Lane: S2-RA-R4-A (VM re-audit, READ-ONLY — no code/ledger edits).
Subject: commit e52a6b9e29e01511079397c87d6ba204b71a3a2d on port/s2-w83 (PC A:\Project\openfo3-s2-w83), base b6192dc. New module crates/fo3_nif/src/bhk_runtime_dtors.rs (605 lines) + 1 lib.rs line. Rows: bhkShape / bhkConvexShape / bhkBvTreeShape destructors (ledger-G051.tsv, repair-round-4 slice R4-A). Judged against the BINARY only.

## Provenance / integrity
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (p12-3-scratch/Fallout3.exe) ✓
- All bodies disassembled by THIS lane (objdump, intel): step2-scratch-ra-r4a/disasm/body_{008f73e0,0090c430,00910d50,008f7ef0,008f7ff0,0090c370,004e5cb0,004e5fd0,005692c0}.txt; RTTI via own run of rtti_wrap.py copy.
- Port file fetched from PC worktree: git ls-tree at e52a6b9 gives blob b2cd17e8be9039fef83571e65c65574b4a89eecd for bhk_runtime_dtors.rs; scp'd copy (inline quoted options) hash-object = b2cd17e8be9039fef83571e65c65574b4a89eecd ✓, 605 lines ✓. lib.rs diff at e52a6b9 = exactly +1 line `pub mod bhk_runtime_dtors;` ✓. Commit stat: 2 files, +606/−0 — new module + 1 line only, so no previously flipped row's code can have regressed ✓.

## Binary facts (own disassembly)
- Shared teardown 0x8f7ef0: `cmp dword [esi+0x08],0; je skip` → gated: `eax=[esi]; edx=[eax+0x8c]; push 0; call edx` (ecx=this unchanged). Then re-read `eax=[esi]; edx=[eax+0xa4]; push 1; mov ecx,esi; call edx` — UNCONDITIONAL, arg 1. No other reads/writes; member @+0x08 only null-tested, never dereferenced.
- All three bodies: SEH prologue → `[this]=<own table>` → call 0x8f7ef0 → `sub dword [counter],1` (opcode 83 2d, NO lock prefix, NO test/saturation) → base call → SEH epilogue, ret.
- RTTI (vtable−4 COL → TD, own run): 0xdcdbac→`.?AVbhkShape@@`; 0xdcdfec→`.?AVbhkConvexShape@@`; 0xde6ebc→`.?AVbhkBvTreeShape@@`; base tables 0xdc0444→`.?AVbhkSerializable@@` (body 0x8f7ff0 resets to it ✓), 0xdcdf0c→`.?AVbhkSphereRepShape@@` (body 0x90c370 resets to it, itself calls 0x8f7ef0, subs [0x10f3258], calls 0x8f73e0 ✓).
- Deleting wrappers (own disasm): bhkShape 0x4e5cb0 calls 0x8f73e0, test flag&1, push 0x14 → 0x89ec10; bhkConvexShape 0x4e5fd0 calls 0x90c430, push 0x14; bhkBvTreeShape 0x5692c0 calls 0x910d50, push 0x14. All extents 0x14 ✓.

## Per-row verdicts

### G051:81 bhkShape (0x8f73e0) — PASS
| element | canon (binary) | port | match |
|---|---|---|---|
| vtable reset | [this]=0xdcdbac (8f7408) | destroy_havok_shape sets state.vtable=BHK_SHAPE_TABLE_WORD=0xdcdbac first, before all effects | ✓ |
| shared teardown | call 0x8f7ef0 (gated +0x8c arg0 iff [+0x08]≠0; unconditional +0xa4 arg1) | teardown_havok_shape_members: if !member_ptr_0x08.is_null() gated_release(state,0); final_release(state,1) always | ✓ |
| counter | sub dword [0x10f3174],1 plain | hook fn(&mut u32); canonical decrement_bhk_instance_counter = wrapping_sub(1) on u32, run in position (after teardown, before base) | ✓ |
| base call | call 0x8f7ff0 = bhkSerializable dtor (reset 0xdc0444→TD bhkSerializable) | base_destroy hook, last step; named entry docs + test hook recording_base_serializable | ✓ (hook-supplied per M5 precedent) |
| extent | wrapper 0x4e5cb0 frees 0x14 | BHK_SHAPE_EXTENT=0x14 const, asserted in test | ✓ |

### G051:104 bhkConvexShape (0x90c430) — PASS
| element | canon | port | match |
|---|---|---|---|
| vtable reset | [this]=0xdcdfec (90c458) | BHK_CONVEX_SHAPE_TABLE_WORD=0xdcdfec, first step | ✓ |
| shared teardown | call 0x8f7ef0, same gate/args as above | same shared fn | ✓ |
| counter | sub dword [0x10f3264],1 plain | &mut u32 wrapping_sub(1) hook, in position | ✓ |
| base call | call 0x90c370 = bhkSphereRepShape dtor (reset 0xdcdf0c→TD bhkSphereRepShape) | base_destroy hook, last; test hook recording_base_sphere_rep_shape | ✓ |
| extent | wrapper 0x4e5fd0 frees 0x14 | BHK_CONVEX_SHAPE_EXTENT=0x14 | ✓ |

### G051:120 bhkBvTreeShape (0x910d50) — PASS
| element | canon | port | match |
|---|---|---|---|
| vtable reset | [this]=0xde6ebc (910d78) | BHK_BV_TREE_SHAPE_TABLE_WORD=0xde6ebc, first step | ✓ |
| shared teardown | call 0x8f7ef0, same gate/args | same shared fn | ✓ |
| counter | sub dword [0x10f32c0],1 plain | &mut u32 wrapping_sub(1) hook, in position | ✓ |
| base call | call 0x8f73e0 = bhkShape's own body (row 1 of this slice; identity confirmed: resets 0xdcdbac→TD bhkShape) | base_destroy hook supplied as the bhkShape teardown (destroy_bhk_shape exists in the same module); test hook recording_base_shape | ✓ |
| extent | wrapper 0x5692c0 frees 0x14 | BHK_BV_TREE_SHAPE_EXTENT=0x14 | ✓ |

## Width audit (Window 60 gate) — PASS
Implementer's slot-width table verified against the code line-by-line: table word = `vtable: usize` (BhkShapeTableWords.own_vtable: usize, consts usize); member pointer field named member_ptr_0x08: *mut u8, only null-tested, never dereferenced/written; reserved regions [u8;4] @0x04 and [u8;8] @0x0c untouched; counter = &mut u32 with plain wrapping_sub(1) — NO interlocked/atomic semantics (grep: no atomic/fetch_sub in the module; only test-harness Mutex), NO saturating/checked arithmetic, no width invention. Slot args are u32 flag words fixed 0 / 1 at the call sites.

## Counter-wrap judgment — wrapping IS canon
Canon decrement is the raw instruction `sub dword ptr [counter], 0x1` (83 2d … 01) in all three bodies: plain 32-bit subtraction with no saturation, clamp, or zero test. x86 `sub` on a dword is modulo-2^32 arithmetic, so decrementing 0 yields 0xFFFF_FFFF by the instruction's own semantics. The port's wrapping_sub(1) and the per-class empty-state tests (counter 0 → u32::MAX) pin CANON behaviour, not an invented one. PASS on this element for all 3 rows.

## Tests — PASS (as trace pins)
12 #[test] in the module (grep count = 12), exactly the brief's set: per class ×3 = full order (each hook event records the table word held at that moment, pinning the reset at the head: e.g. gated_release:flag=0:table=dcdbac → final_release:flag=1 → counter_decrement → base_…:table=dcdbac; counter 5→4; member + unmodelled regions untouched), null-member gate-off variant (only gated release absent), empty-state wrap variant (0→0xFFFF_FFFF, final release + counter + base still fire); +2 direct shared-teardown tests (gated-then-final order/args; member-null final-only; teardown itself writes neither table nor member word); +1 extent/table-word const test (all extents 0x14, all three table words). Test names match the implementer's PC log list (130 = 118 baseline + 12, reported there; this lane is read-only/VM and did not re-run the PC suite).

## Naming grep — PASS
No FUN_ / DAT_ / Cls_ / GlobalObject / O2 / ?? mangled names anywhere in the diff (grep NONE). Names are semantic (destroy_bhk_shape, teardown_havok_shape_members, decrement_bhk_instance_counter, …).

## Disclosed modelling note (not a divergence under the hook model)
Canon 0x8f7ef0 re-reads [this] before the +0xa4 call, so a gated entry that rewrote the table word would change which +0xa4 entry runs. The port supplies both slots as one caller-provided pair and states this explicitly in the module doc ("observable only if the first entry rewrites the table word; no modelled entry does"). All elements in the brief's element list (gate, slots, arg values 0/1, order, counter, base, reset) match; recorded here for the coordinator's awareness, not scored as a FAIL.

## Verdict summary
- bhkShape (G051:81): **PASS**
- bhkConvexShape (G051:104): **PASS**
- bhkBvTreeShape (G051:120): **PASS**
No FAILs. No diverging element on any input class exercised (live member / null member / zero counter).
