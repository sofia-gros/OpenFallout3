# S2-RA-SYNTAX-B4B — independent element re-audit, SYNTAX-RECHECK class B4 rows 5–8 (VM, READ-ONLY)

- Lane: S2-RA-SYNTAX-B4B. Date: 2026-12-05. VM only. READ-ONLY audit: no commits, no ledger edits, no code edits, no builds/tests.
- Standard: owner 2026-12-05 09:35 trace-not-syntax ruling — PASS only when every computation-trace element is proven identical (condition evaluation + order, iteration count + order, assignment/computation/call order, side effects, constants, short-circuit / early-exit placement, base case vs exit condition, overflow semantics). Syntactic form alone does not fail; differing result values / evaluation order / short-circuit do.
- Class source: S2-SYNTAX-RECHECK-1-STATUS.md §B4 (8 IsEqual rows, ledger-G072.tsv). Sibling lane B4A takes rows 1–4 in listed order.
- Binary arbiter: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified by this lane), disassembled with capstone (scratch/disasm.py, scratch/disasm-mine.txt).
- Port read: fo3_nif/src/blocks/particles.rs whole file (port snapshot in scratch/port/particles.rs, identical for all four audited structs to the w2-particle-impl tree; the only diff vs that tree is an unrelated NiParticleSystem load hunk). f3_decomp cross-checked per file (nipsysgravitymodifier.cpp @fnv 0x00c235f0, nipsysboxemitter.cpp @fnv 0x00c20170 + nipsysvolumeemitter.cpp @fnv 0x00c31b80, nipsysagedeathmodifier.cpp @fnv 0x00c2ef80, nipsyscollider.cpp @fnv 0x00c326b0, nipsysmodifier.cpp @fnv 0x00c31830).

## Exact scope — rows 5–8 of the B4 list, in the record's listed order (stated BEFORE auditing)

| # in B4 | Ledger | Ledger line | VA | Canon function (ledger col 2) | Canon source file | Port location |
|---|---|---|---|---|---|---|
| 5 | ledger-G072.tsv | 192 | 00ac3060 | ?IsEqual@FUN_00c235f0_cls@@QAE_NPAU1@@Z | src/gamebryo2.2/corelibs/niparticle/nipsysgravitymodifier.cpp | fo3_nif/src/blocks/particles.rs NiPSysGravityModifier (derived PartialEq) |
| 6 | ledger-G072.tsv | 148 | 00abfc60 | ?IsEqual@EmitterHack@@QAE_NPAUNiObject@@@Z | src/gamebryo2.2/corelibs/niparticle/nipsysboxemitter.cpp | fo3_nif/src/blocks/particles.rs NiPSysBoxEmitter (derived PartialEq) |
| 7 | ledger-G072.tsv | 380 | 00acf3e0 | ?FUN_00c2ef80@BC2EF80Emitter@@QAE_NPAVBC2EF80Object@@@Z | src/gamebryo2.2/corelibs/niparticle/nipsysagedeathmodifier.cpp | fo3_nif/src/blocks/particles.rs NiPSysAgeDeathModifier (derived PartialEq) |
| 8 | ledger-G072.tsv | 435 | 00ad1f10 | ?FUN_00c326b0@C326B0Modifier@@QAE_NPAVC326B0Object@@@Z | src/gamebryo2.2/corelibs/niparticle/nipsyscollider.cpp | fo3_nif/src/blocks/particles.rs NiPSysCollider (derived PartialEq) |

## Shared port fact (whole-file context, proven)

None of the four audited structs has an explicit `is_equal`; equality is the derived `PartialEq` (`#[derive(Clone, Debug, PartialEq)]` on each struct). Derived comparison evaluates fields in declaration order with short-circuit `&&`, and for the embedded `NiPSysModifier` field it uses that struct's **derived** PartialEq — which compares `target: i32` — NOT `NiPSysModifier::is_equal` (particles.rs:341), the inherent method that correctly excludes target (name_index + order + active only) and is used only by NiPSysEmitterCore / NiPSysCylinderEmitter / NiPSysMeshEmitter. Canon base IsEqual at VA 0x00ac5f20 (binary-verified) is: call 0x008258d0 (RTTI-name IsSameAs gate; false if other is null), then field +0x08, field +0x0c, byte +0x14 — offset +0x10 (target) is never read. So every row below carries the **target-inclusion difference**: a pair differing only in target compares equal in canon, unequal in the port.

## Row 5 — 00ac3060 NiPSysGravityModifier IsEqual — **FAIL**

Binary element sequence (0x00ac3060, capstone-verified):
1. call 0x00ac5f20 (base modifier IsEqual above; excludes target) — false ⇒ return false.
2. Gravity object at +0x18: presence XOR (either side null while the other is not ⇒ false); if both present, virtual call vtbl+0x5c (recursive sub-object IsEqual) — false ⇒ false.
3. Gravity axis at +0x1c: call 0x00914770 (inverted NiPoint3 compare: returns 1 iff any component differs, NaN-unordered ⇒ differs) — non-zero ⇒ false.
4. Sequential early-exit scalar compares, in order: f32 +0x28 (decay), f32 +0x2c (strength), i32 +0x30 (force_type), f32 +0x34 (turbulence), f32 +0x38 (turbulence_scale), byte +0x3c (world_aligned, final `sete`). Float compares are fucompp with unordered ⇒ false, matching Rust f32 `==` results (incl. NaN).

Port derived sequence: modifier (derived, incl. target), gravity_object i32, gravity_axis, decay, strength, force_type, turbulence, turbulence_scale, world_aligned — scalar order and float semantics match elements 3–4.

Differing elements (named):
- **(a) Target inclusion** (shared fact above): canon base never reads +0x10; port derived compares `modifier.target`.
- **(b) Gravity-object comparison semantics**: canon = presence match + recursive sub-object IsEqual (vtbl+0x5c); port = raw block-index equality. Distinct indices referencing distinct-but-equal gravity objects ⇒ canon true, port false; the recursive call and its short-circuit position (after presence XOR, before the axis compare) have no port counterpart at all. This is a result-value difference, not a form difference — the trace-not-syntax ruling does not rescue it.

## Row 6 — 00abfc60 NiPSysBoxEmitter IsEqual — **FAIL**

Binary element sequence (0x00abfc60, capstone-verified):
1. call 0x00ac6280 (volume-emitter IsEqual): first call 0x00ac2100 (NiPSysEmitter Equals = base 0x00ac5f20, then f32 +0x18..+0x2c in order, inverted colour compare at +0x30 via 0x0046c400, then f32 +0x40..+0x4c), then emitter object at +0x54: **presence only** (both null or both non-null; no identity, no recursive compare).
2. Sequential early-exit f32 compares: +0x58 (width), +0x5c (height), +0x60 (depth), fucompp unordered ⇒ false.

Port derived sequence: core (derived: modifier incl. target + all emitter scalars in the same order), emitter_object i32 raw, width, height, depth — scalar order matches.

Differing elements (named):
- **(a) Target inclusion** (shared fact): canon base excludes target; port core's derived modifier compare includes it.
- **(b) Emitter-object comparison semantics**: canon compares presence only at +0x54; port compares the raw block index. Two emitters whose emitter objects are both present but at different indices ⇒ canon can return true, port returns false. Result-value difference, not form.

(Note: the ledger's generic B4 phrasing "compares linked objects by sub-object IsEqual" is, for this row, refined by the binary: the +0x54 link is presence-only in canon. The FAIL rests on presence-vs-raw-index plus target, both binary-proven.)

## Row 7 — 00acf3e0 NiPSysAgeDeathModifier IsEqual — **FAIL**

Binary element sequence (0x00acf3e0, capstone-verified):
1. call 0x00ac5f20 (base modifier IsEqual; excludes target) — false ⇒ false.
2. Byte +0x18 (spawn_on_death) compare — unequal ⇒ false.
3. Spawn modifier at +0x1c: presence XOR ⇒ false; if both present, virtual call vtbl+0x5c (recursive sub-object IsEqual) — false ⇒ false; otherwise return true.

Port derived sequence: modifier (derived, incl. target), spawn_on_death, spawn_modifier i32 raw — element order matches.

Differing elements (named):
- **(a) Target inclusion** (shared fact).
- **(b) Spawn-modifier comparison semantics**: canon = presence match + recursive sub-object IsEqual; port = raw block-index equality. Distinct indices referencing distinct-but-equal spawn modifiers ⇒ canon true, port false. Result-value difference, not form.

## Row 8 — 00ad1f10 NiPSysCollider IsEqual (FUN_00c326b0) — **FAIL**

Binary element sequence (0x00ad1f10, capstone-verified):
1. call 0x008258d0 (NiObject RTTI-name IsSameAs gate; false if other is null). No other base fields are compared.
2. f32 +0x08 (bounce), fucompp unordered ⇒ false; byte +0x0c (spawn_on_collide); byte +0x0d (die_on_collide) — sequential early exits.
3. Spawn modifier at +0x10: presence XOR ⇒ false; if both present, virtual call vtbl+0x5c (recursive sub-object IsEqual) — false ⇒ false.
4. Manager at +0x24: **presence only** (XOR ⇒ false; no recursive call — binary-verified: the +0x24 block falls straight through to the +0x28 block).
5. Next collider at +0x28: presence XOR ⇒ false; if both present, virtual call vtbl+0x5c (recursive sub-object IsEqual) — false ⇒ false; otherwise return true.
6. Nothing else is read: the fields at +0x14..+0x20 (collision position / spawn rate, per the ctor at 0x00ad1fe0) and any collider-object link are **not compared**.

Port derived sequence: bounce, spawn_on_collide, die_on_collide, spawn_modifier i32 raw, parent i32 raw, next_collider i32 raw, collider_object i32 raw.

Differing elements (named):
- **(a) Spawn-modifier semantics**: canon presence + recursive IsEqual; port raw index.
- **(b) Manager/parent semantics**: canon presence only at +0x24; port raw index equality on `parent`. Both-present-but-different manager indices ⇒ canon true, port false.
- **(c) Next-collider semantics**: canon presence + recursive IsEqual; port raw index.
- **(d) Extra compared field**: port derived compares `collider_object`, which canon never reads in this function. A pair differing only in collider_object ⇒ canon true, port false.
All are result-value differences, not form differences.

## Summary

| Row | VA | Verdict | Decisive differing element(s) |
|---|---|---|---|
| 5 | 00ac3060 | FAIL | target included by port; gravity object raw index vs presence + recursive IsEqual |
| 6 | 00abfc60 | FAIL | target included by port; emitter object raw index vs presence only |
| 7 | 00acf3e0 | FAIL | target included by port; spawn modifier raw index vs presence + recursive IsEqual |
| 8 | 00ad1f10 | FAIL | spawn modifier & next collider raw index vs presence + recursive IsEqual; parent raw index vs presence only; port-only collider_object compare |

**0 PASS / 4 FAIL.** No row is rescued by the 2026-12-05 trace-not-syntax ruling: in all four rows the raw-index-vs-recursive contrast is not the syntactic vehicle for the same comparison — it changes which values are compared and can change the returned result, and each row additionally carries the target-inclusion difference (row 8 also the presence-only manager and the port-only collider_object element). The SYNTAX-RECHECK-1 exclusion of class B4 therefore stands on fresh binary evidence. No unproven markers are attached to any row; every element above is tied to a capstone-verified offset/call or to the port source as read. Rows remain `関数あるが中身が違う`; no ledger edits made.

S2-RA-SYNTAX-B4B done.
