# S2-RA-SYNTAX-B4A — Independent element re-audit, SYNTAX-RECHECK class B4, FIRST HALF (VM, READ-ONLY)

- Lane: S2-RA-SYNTAX-B4A. Date: 2026-12-05. VM only. READ-ONLY audit: no commits, no ledger edits, no code edits, no builds/tests.
- Standard: owner 2026-12-05 trace-not-syntax ruling — PASS only when every element is proven trace-equal (comparison order, short-circuit order, recursion base case vs loop exit, side effects, constants). Form difference alone does not fail; result-value / evaluation differences do.
- Binary arbiter: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified by this lane), capstone 5.0.7. Disassembly scratch: ~/workspace/openfallout3/step2-scratch-ra-syntax-b4a/ (disasm.py, disasm-all.txt, disasm-base.txt, port/particles.rs).
- Port read at PC HEAD **0865b66c5718b03d8a08e8b45982f57b573be767** (A:\Project\openfo3-int6, clean tree; note: newer than the 2413b32 snapshot in STEP2-STATUS.md). Whole-tree `git grep` confirms NO explicit `is_equal` exists anywhere for the 4 scoped structs — their only equality surface is derived `PartialEq` (particles.rs lines 603/758/830/874 derives; explicit `is_equal` exists only for NiPSysModifier, NiPSysEmitterCore, NiPSysCylinderEmitter, NiPSysMeshEmitter). `Vector3` (fo3_nif/src/types.rs) is derived PartialEq (component-wise f32 ==).
- Source record: S2-SYNTAX-RECHECK-1-STATUS.md, class B4 (8 rows). Sibling lane B4B takes rows 5–8.

## Exact scope (rows 1–4 of the B4 list, in the SYNTAX-RECHECK record's order)

| # | Ledger | Ledger line | VA |
|---|---|---|---|
| 1 | ledger-G072.tsv | 286 | 00aca760 (NiPSysGrowFadeModifier IsEqual) |
| 2 | ledger-G072.tsv | 262 | 00ac9ce0 (NiPSysPlanarCollider IsEqual) |
| 3 | ledger-G072.tsv | 358 | 00acd990 (NiPSysColliderManager IsCompatibleWith) |
| 4 | ledger-G072.tsv | 375 | 00acef50 (NiPSysBombModifier IsEqual) |

## Shared canon facts proven from the binary

- **Base modifier IsEqual @ 00ac5f20** (called by rows 1, 3, 4): call 008258d0 (NiObject::IsEqual = RTTI class-name string compare, null other → false) → cmp dword [+0x08] (name) → cmp dword [+0x0C] (order) → cmp byte [+0x14] (active) → true. **The dword at +0x10 (target pointer) is never compared.** Port `NiPSysModifier::is_equal` reproduces exactly this set — but none of the 4 scoped structs call it; their derived PartialEq compares `NiPSysModifier` field-by-field INCLUDING `target: i32`.
- **Base collider IsEqual @ 00ad1f10** (called by row 2): 008258d0 → f32 bounce [+0x08] (fucompp idiom) → byte [+0x0C] spawn_on_collide → byte [+0x0D] die_on_collide → link [+0x10] presence-match + recursive vcall [vtable+0x5C] IsEqual → link [+0x24] **presence ONLY** (no call, no identity) → link [+0x28] presence-match + recursive vcall IsEqual.
- **Point3 inverted compare @ 00914770**: compares components [+0],[+4],[+8] with the fucompp/test ah,0x44/jp idiom; returns 1 iff any component differs or is unordered (NaN), 0 iff all equal. Callers treat nonzero as "different". Result semantics ≡ negation of port `Vector3` derived == (component f32 ==; NaN component → not equal, same as canon). Axis compares are therefore NOT a differing element in rows 2/4.
- **Float compares** in all canon bodies use fucompp + `test ah,0x44` + `jp` → false on unequal OR unordered; port f32 `==` is false on unequal OR NaN. Result semantics equal; not a differing element.
- Canon short-circuit: every element is an early `je/jne/jp → return false` in the listed order; no side effects in any of the 4 bodies (pure reads + the recursive IsEqual calls, which are themselves pure).

## Per-row verdicts — FAIL 4 / PASS 0 / PENDING 0 (ledger MISMATCH stands for all 4; none is a form-only case)

### Row 1 — 00aca760 NiPSysGrowFadeModifier — **FAIL**
Canon (binary 00aca760, decomp nipsysgrowfademodifier.cpp @fnv 0x00c2a2f0 agrees): base 00ac5f20 → f32 grow_time [+0x18] → u16 grow_generation [+0x1C] → f32 fade_time [+0x20] → f32 base_scale [+0x28] → u16 fade_generation [+0x24].
Port (derived PartialEq): modifier{name_index, order, **target**, active} → grow_time → grow_generation → fade_time → fade_generation → base_scale.
- **Decisive differing element: `target`.** Canon base excludes the target pointer (+0x10 never read); port derived PartialEq compares `target: i32`. Counterexample: two GrowFade modifiers identical except target index → canon returns true, port returns false. Result values differ — a computation difference, not form.
- Secondary (non-decisive, disclosed): the last two pure compares are swapped (canon base_scale before fade_generation; port fade_generation before base_scale). Both are side-effect-free value compares that must both hold, so this swap alone changes no result; it is not the basis of the verdict.

### Row 2 — 00ac9ce0 NiPSysPlanarCollider — **FAIL**
Canon (binary 00ac9ce0, decomp nipsysplanarcollider.cpp @fnv 0x00c29870 agrees): base collider 00ad1f10 (elements above) → link [+0x2C] presence-match + recursive vcall [vtable+0x5C] IsEqual → f32 width [+0x30] → f32 height [+0x34] → x_axis [+0x38] inverted Point3 (00914770) → y_axis [+0x44] inverted Point3.
Port (derived PartialEq): collider{bounce, spawn_on_collide, die_on_collide, **spawn_modifier raw i32, parent raw i32, next_collider raw i32, collider_object raw i32**} → width → height → x_axis == → y_axis ==.
- **Differing element A: recursive sub-object IsEqual vs raw index** for the links at canon +0x10 (spawn_modifier), +0x28 (next_collider) and +0x2C (collider_object). Counterexample: distinct block indices resolving to IsEqual-equal sub-objects → canon true, port false.
- **Differing element B: presence-only vs raw index** for the link at canon +0x24 (manager slot; cf. ledger row 00ad1f10 "the manager by presence only"). Counterexample: both sides present but different indices → canon element passes, port fails.
- Width/height/axis elements are result-equal (see shared facts).

### Row 3 — 00acd990 NiPSysColliderManager — **FAIL**
Canon (binary 00acd990, decomp nipsyscollidermanager.cpp @fnv 0x00c2d4f0 agrees; binary arbitrates the base call as 00ac5f20, not the decomp placeholder FUN_00c31830): base modifier 00ac5f20 (target excluded) → first-collider [+0x18] presence-match → if both present, recursive vcall [vtable+0x5C] IsEqual → true. Nothing else is compared.
Port (derived PartialEq): modifier{name_index, order, **target**, active} → **collider raw i32**.
- **Differing element A: `target`** — canon excludes, port compares (same counterexample as row 1).
- **Differing element B: first collider raw index vs presence + recursive IsEqual.** Counterexample: distinct indices resolving to IsEqual-equal colliders → canon true, port false; also canon's presence step is pointer-nullness on resolved objects, port's is raw i32 equality (a -1-vs-other-absent encoding difference is subsumed by B).

### Row 4 — 00acef50 NiPSysBombModifier — **FAIL**
Canon (binary 00acef50, decomp nipsysbombmodifier.cpp @fnv 0x00c2eaf0 agrees; base call arbitrated as 00ac5f20): base modifier → bomb_object [+0x18] presence-match + recursive vcall [vtable+0x5C] IsEqual → bomb_axis [+0x1C] inverted Point3 (00914770) → f32 decay [+0x28] → f32 delta_v [+0x2C] → u32 decay_type [+0x30] → u32 symmetry_type [+0x34].
Port (derived PartialEq): modifier{name_index, order, **target**, active} → **bomb_object raw i32** → bomb_axis == → decay → delta_v → decay_type → symmetry_type.
- **Differing element A: `target`** — canon excludes, port compares.
- **Differing element B: bomb_object raw index vs presence + recursive IsEqual** (distinct-but-equal counterexample as row 3).
- Axis/float/enum elements are result-equal and in the same order.

## Bottom line
0 of the 4 rows is certifiable under the trace-not-syntax standard. In every row the SYNTAX-RECHECK B4 diagnosis is confirmed by fresh binary disassembly at the current port HEAD: the port's derived PartialEq performs raw-index (and, via the embedded NiPSysModifier, target) comparisons whose RESULT VALUES differ from canon's presence/recursive sub-object comparisons on distinct-but-equal inputs. These are computation differences, not syntax/form differences. No unproven markers: every element above is cited to a binary address, a decomp body, or a port file/line. No ledger edits made (read-only lane).

S2-RA-SYNTAX-B4A done.
