# S2-RA-R4-B — STATUS: COMPLETE — ALL 6 ROWS PASS
Lane: S2-RA-R4-B (VM re-audit, READ-ONLY — no code/ledger edits).
Subject: commit 81fcfab15eccf186d25486ab3f2466747ef2d754 on port/s2-w84 (PC A:\Project\openfo3-s2-w84), base e52a6b9. One file, append-only: crates/fo3_nif/src/bhk_runtime_dtors.rs (+616/−0). Rows: bhkTransformShape / bhkSphereShape / bhkCylinderShape / bhkConvexVerticesShape / bhkConvexTransformShape / bhkShapeCollection destructors (ledger-G051.tsv, repair-round-4 slice R4-B). Judged against the BINARY only.

## Provenance / integrity
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (p12-3-scratch/Fallout3.exe) ✓
- All bodies disassembled by THIS lane (objdump, intel): step2-scratch-ra-r4b/disasm/body_{8fd900,90e9b0,950100,950910,951610,96ab10,8f7ef0,8f73e0,90c430}.txt + wrap_{59fa60,4e95f0,9501d0,970d20,9516e0,8e9000,8ff270}.txt; RTTI via own run of rtti_wrap.py copy (step2-scratch-ra-r4b/rtti_check.txt).
- Port file fetched from PC worktree (scp, inline quoted options): worktree file is CRLF (autocrlf checkout); LF-normalised git hash-object = 1355f83ecf120f9fa43091ea5c3aaeb3e7845fb3 = PC `git ls-tree` blob at 81fcfab ✓. PC `git diff --stat e52a6b9 81fcfab` = 1 file, 616 insertions, 0 deletions ✓.
- Append-only / R4-A preservation: first 605 lines of the new file are BYTE-IDENTICAL (cmp) to the base file at e52a6b9 (whose own LF hash = b2cd17e8…, the R4-A blob) — so R4-A's three rows' code AND the shared parameterised destroy are byte-identical to base; no width or semantics change crept into the shared destroy (Window 60 gate: state it — confirmed by construction and re-read below).

## Binary facts (own disassembly)
- Shared teardown 0x8f7ef0 (re-verified by this lane): `cmp dword [esi+0x08],0; je skip` → gated: `eax=[esi]; edx=[eax+0x8c]; push 0; call edx` (ecx=this). Then re-read `eax=[esi]; edx=[eax+0xa4]; push 1; mov ecx,esi; call edx` — UNCONDITIONAL, arg 1. Member @+0x08 only null-tested, never dereferenced. No other reads/writes.
- All six bodies: SEH prologue → `[this]=<own table>` → `call 0x8f7ef0` (direct e8 in every body — NO row calls the 0x8ff270 variant; that helper, disassembled separately, is `lea ecx,[esi+0x14]; call 0x5e3010; jmp 0x8f7ef0` and belongs to R4-D's bhkRigidBodyT) → `sub dword [counter],1` (opcode 83 2d, NO lock prefix — plain) → base `call` → SEH epilogue, ret.
- RTTI (vtable−4 COL → TD, own run): 0xdfcfd4→`.?AVbhkTransformShape@@`; 0xdce474→`.?AVbhkSphereShape@@`; 0xe7b6ec→`.?AVbhkCylinderShape@@`; 0xe7b7d4→`.?AVbhkConvexVerticesShape@@`; 0xe7b8b4→`.?AVbhkConvexTransformShape@@`; 0xe3348c→`.?AVbhkShapeCollection@@`. Base tables: 0xdcdbac→bhkShape (body 0x8f73e0, re-disassembled: resets 0xdcdbac, calls 0x8f7ef0, subs [0x10f3174], calls 0x8f7ff0 ✓); 0xdcdfec→bhkConvexShape (body 0x90c430 likewise re-verified ✓).
- Deleting wrappers (own disasm): 0x59fa60→calls 0x8fd900, test flag&1, push 0x14→0x89ec10; 0x4e95f0→0x90e9b0, 0x14; 0x9501d0→0x950100, 0x14; 0x970d20→0x950910, 0x14; 0x9516e0→0x951610, 0x14; 0x8e9000→0x96ab10, 0x14. All extents 0x14 ✓.
- Ledger f6 traces for all six rows (live ledger-G051.tsv) match the binary element-for-element.

## Shared port shape (prefix, byte-identical to R4-A)
`destroy_havok_shape`: state.vtable = own_vtable → teardown_havok_shape_members (if !member_ptr_0x08.is_null() gated_release(state,0); final_release(state,1) always) → decrement hook → base_destroy hook. Canonical counter hook `decrement_bhk_instance_counter` = wrapping_sub(1) on &mut u32. State: vtable: usize @+0x00, reserved_0x04 [u8;4], member_ptr_0x08: *mut u8 (only null-tested), reserved_0x0c [u8;8]. Each R4-B entry is a thin named fn passing only its own table-word const into this destroy; base/counter identity is hook-supplied (M5/R4-A precedent), with per-class base + counter VA documented in the appended header comment and pinned by the tests' hook wiring (see per-row tables).

## Per-row verdicts

### G051:98 bhkTransformShape (0x8fd900) — PASS
| element | canon (binary) | port | match |
|---|---|---|---|
| vtable reset | [this]=0xdfcfd4 @8fd928 (TD bhkTransformShape ✓) | destroy_bhk_transform_shape passes BHK_TRANSFORM_SHAPE_TABLE_WORD=0xdfcfd4; shared destroy sets it first | ✓ |
| shared teardown | call 0x8f7ef0 (gated +0x8c arg0 iff [+0x08]≠0; unconditional +0xa4 arg1) | shared teardown_havok_shape_members, same gate/args/order | ✓ |
| counter | sub dword [0x10f3210],1 plain (83 2d, no lock) | &mut u32 wrapping_sub(1) hook in position; VA documented in header comment | ✓ |
| base call | call 0x8f73e0 = bhkShape dtor (0xdcdbac→TD bhkShape) | base_destroy hook; tests wire recording_base_shape (shape_base_hooks) | ✓ |
| extent | wrapper 0x59fa60 frees 0x14 | BHK_TRANSFORM_SHAPE_EXTENT=0x14, asserted in const test | ✓ |

### G051:116 bhkSphereShape (0x90e9b0) — PASS
| element | canon | port | match |
|---|---|---|---|
| vtable reset | [this]=0xdce474 @90e9d8 (TD bhkSphereShape ✓) | BHK_SPHERE_SHAPE_TABLE_WORD=0xdce474, first step | ✓ |
| shared teardown | call 0x8f7ef0, same gate/args | same shared fn | ✓ |
| counter | sub dword [0x10f32ac],1 plain | &mut u32 wrapping_sub(1) hook, in position; VA documented | ✓ |
| base call | call 0x90c430 = bhkConvexShape dtor (0xdcdfec→TD bhkConvexShape) | base hook; tests wire recording_base_convex_shape | ✓ |
| extent | wrapper 0x4e95f0 frees 0x14 | BHK_SPHERE_SHAPE_EXTENT=0x14 | ✓ |

### G051:134 bhkCylinderShape (0x950100) — PASS
| element | canon | port | match |
|---|---|---|---|
| vtable reset | [this]=0xe7b6ec @950128 (TD bhkCylinderShape ✓) | BHK_CYLINDER_SHAPE_TABLE_WORD=0xe7b6ec | ✓ |
| shared teardown | call 0x8f7ef0 | same shared fn | ✓ |
| counter | sub dword [0x116923c],1 plain | &mut u32 wrapping_sub(1) hook, in position; VA documented | ✓ |
| base call | call 0x90c430 = bhkConvexShape | base hook; tests wire base_convex_shape | ✓ |
| extent | wrapper 0x9501d0 frees 0x14 | BHK_CYLINDER_SHAPE_EXTENT=0x14 | ✓ |

### G051:135 bhkConvexVerticesShape (0x950910) — PASS
| element | canon | port | match |
|---|---|---|---|
| vtable reset | [this]=0xe7b7d4 @950938 (TD bhkConvexVerticesShape ✓) | BHK_CONVEX_VERTICES_SHAPE_TABLE_WORD=0xe7b7d4 | ✓ |
| shared teardown | call 0x8f7ef0 | same shared fn | ✓ |
| counter | sub dword [0x1169248],1 plain | &mut u32 wrapping_sub(1) hook, in position; VA documented | ✓ |
| base call | call 0x90c430 = bhkConvexShape | base hook; tests wire base_convex_shape | ✓ |
| extent | wrapper 0x970d20 frees 0x14 | BHK_CONVEX_VERTICES_SHAPE_EXTENT=0x14 | ✓ |

### G051:136 bhkConvexTransformShape (0x951610) — PASS
| element | canon | port | match |
|---|---|---|---|
| vtable reset | [this]=0xe7b8b4 @951638 (TD bhkConvexTransformShape ✓) | BHK_CONVEX_TRANSFORM_SHAPE_TABLE_WORD=0xe7b8b4 | ✓ |
| shared teardown | call 0x8f7ef0 | same shared fn | ✓ |
| counter | sub dword [0x1169254],1 plain | &mut u32 wrapping_sub(1) hook, in position; VA documented | ✓ |
| base call | call 0x90c430 = bhkConvexShape | base hook; tests wire base_convex_shape | ✓ |
| extent | wrapper 0x9516e0 frees 0x14 | BHK_CONVEX_TRANSFORM_SHAPE_EXTENT=0x14 | ✓ |

### G051:137 bhkShapeCollection (0x96ab10) — PASS
| element | canon | port | match |
|---|---|---|---|
| vtable reset | [this]=0xe3348c @96ab38 (TD bhkShapeCollection ✓) | BHK_SHAPE_COLLECTION_TABLE_WORD=0xe3348c | ✓ |
| shared teardown | call 0x8f7ef0 | same shared fn | ✓ |
| counter | sub dword [0x11692b0],1 plain | &mut u32 wrapping_sub(1) hook, in position; VA documented | ✓ |
| base call | call 0x8f73e0 = bhkShape | base hook; tests wire recording_base_shape | ✓ |
| extent | wrapper 0x8e9000 frees 0x14 | BHK_SHAPE_COLLECTION_EXTENT=0x14 | ✓ |

## Width audit (Window 60 gate) — PASS
The shared R4-A state/destroy is reused UNCHANGED (605-line prefix byte-identical to base, cmp-verified): table word usize, member_ptr_0x08 *mut u8 only null-tested/never dereferenced or written, reserved [u8;4]@0x04 + [u8;8]@0x0c untouched, counter &mut u32 plain wrapping_sub(1) — no atomic/interlocked, no saturating/checked arithmetic anywhere in the appended code (grep clean). The six new entries add only usize table-word consts and u32 extent consts (0x14). No width or semantics change crept into the shared destroy.

## Counter-wrap judgment — wrapping IS canon
All six canon decrements are raw `sub dword ptr [counter],0x1` (83 2d … 01, no lock, no saturation/clamp/zero-test): modulo-2^32, so 0 → 0xFFFF_FFFF by the instruction's own semantics. The port's wrapping_sub(1) and the per-class empty-state tests pin canon behaviour. PASS on this element for all 6 rows.

## Tests — PASS (as trace pins)
19 #[test] in the appended chunk (grep count = 19): per class ×3 via shared runners — full order (each hook event records the table word held at that moment, pinning the reset at the head: gated_release:flag=0:table=<own> → final_release:flag=1:table=<own> → counter_decrement → base_<shape|convex_shape>:table=<own>; counter 5→4; member word + unmodelled regions untouched), null-member gate-off (only gated release absent), empty-state wrap (0→u32::MAX, final release + counter + base still fire) — with the correct per-class table hex and base label wired per test (Transform/Collection → base_shape; the other four → base_convex_shape) — plus 1 const test (all six extents 0x14, all six table words exact). Implementer reports PC run 149 passed / 0 failed = baseline 130 + 19 (this read-only VM lane did not re-run the PC suite).

## Naming grep — PASS
No FUN_ / DAT_ / Cls_ / GlobalObject / O2 / ?? mangled names in the appended diff (grep NONE); no reference to 0x8ff270. Names are semantic (destroy_bhk_transform_shape, BHK_*_TABLE_WORD, …).

## Disclosed modelling note (inherited from R4-A, not a divergence)
Canon 0x8f7ef0 re-reads [this] before the +0xa4 call; the port supplies both slots as one caller-provided pair (documented in the R4-A module doc). All brief-listed elements (gate, slots, args 0/1, order, counter, base, reset) match. Base/counter identity is hook-supplied per the M5 precedent, exactly as in R4-A; the appended header comment records each class's counter VA and base target, and the tests wire the canon-correct base hook per class.

## Verdict summary
- bhkTransformShape (G051:98): **PASS**
- bhkSphereShape (G051:116): **PASS**
- bhkCylinderShape (G051:134): **PASS**
- bhkConvexVerticesShape (G051:135): **PASS**
- bhkConvexTransformShape (G051:136): **PASS**
- bhkShapeCollection (G051:137): **PASS**
No FAILs. No diverging element on any input class exercised (live member / null member / zero counter).
