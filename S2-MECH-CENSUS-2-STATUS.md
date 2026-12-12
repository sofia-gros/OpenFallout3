# S2-MECH-CENSUS-2 — STATUS

Lane: S2-MECH-CENSUS-2 (VM-side READ-ONLY census, NO implementation)
Started: 2026-12-06 07:01 JST
Scope: cluster the remaining work rows (field 5 ∈ {関数がない未実装, 関数あるが中身が違う},
brief total 23,600) by structural signature; for each candidate family ≥20 rows,
sample-disassemble ≥5 bodies from the canon exe and MEASURE the generatable
fraction. NO code generation, NO ledger flips, NO STEP2-STATUS.md edits.
Scratch: ~/workspace/openfallout3/step2-scratch-mech-census-2/ only.

## Verified at start
- Exe MD5: cca1519163124089e768cfe336c416a5 ✓ (matches brief) —
  ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe (playercam-work copy identical)

## Prior censuses (build on, do not redo)
- GEN-FAMILIES-1 (2026-12-05): step2-scratch-gen-families-1/FAMILY-CENSUS.md —
  12 families; RTTI 429, INI 422, F3BLK-CA 1,395 etc. since consumed.
- GEN-FAMILIES-2: step2-scratch-gen-families-2/FAMILY-CENSUS-2.md — f005_0 219/219,
  single-load/const accessors 609 pool, ExtraData getters ~76, scalar-deleting
  headline NOT reproduced (~6 strict), S052 non-RTTI not generatable, traps T1–T5.
- GEN-FAMILIES-3: step2-scratch-gen-families-3/FAMILY-CENSUS-3.md — setters 206 pure,
  stdcall no-ops 38, dtor teardown core 112, dtors 302 semi, Create ~50–70/138,
  stream-named 90 semi, clone/copy 42 semi, SEH f3blk_00ce0000 123 identity-blocked,
  get/set residue NOT a family, opcode bodies NOT a family.
- Since GEN-3: GEN-SETTERS (129/206 flipped), GEN-DTORCORE (101/103), GEN-F005,
  GEN-ACC-1..6, GEN-THUNK (~664) consumed large parts of those pools — this census
  re-extracts from the LIVE ledgers so consumed rows are absent by construction.

## Exclusions (per brief)
- F4/N6 programme rows (step2-scratch-f4-n6-prep/SPEC.md: 58 HELD rows, N6 slices)
- GEN-THUNK remainder (parallel adjudication lane)
- S001 model-wait rows
- Anything already flipped (by construction: only current work-verdict rows extracted)

## Progress
- [x] STATUS written (early-status rule)
- [x] Prior censuses read (GEN-1/2/3)
- [x] Exe MD5 verified
- [x] Work-row extraction: **23,600 exactly** (22,946 未実装 + 654 中身が違う, 302 ledgers) — brief denominator reproduces to the row
- [x] Full capstone skeleton sweep (23,494 unique VAs; 797 non-code excluded per GEN-2 T3) + clustering
- [x] Exclusions applied: N6 58 VA-matched, F4-census 244 flagged, GEN-THUNK remainder = S025's 44 G-D rows, S001 model-wait 33 already 合格 (absent by construction) + 197 open S001 rows flagged → clean set 23,115
- [x] Per-family sample-disassembly (≥5 bodies/family, trace-vs-binary) + fractions measured
- [x] CENSUS.md written (ranked) — DONE

## Headline results (deliverable: step2-scratch-mech-census-2/CENSUS.md)
- Newly measured generatable supply: **1,323 rows** in 8 families + 123 identity-blocked.
  SHORT ≤3-insn bodies 727 (727/727 skeleton-exact) · THUNK-JMP forwarding thunks 253 ·
  INI2 registered-setting initializers 2nd wave 108/108 · OPADAPT S008 opcode adapters 78/78 ·
  APPEND string-append tail 59/59 · DELDTOR shells 43 (37 strict) · CMDINIT S028 34/34 · VECINIT G041 21/21.
- Blocked: SEH-00ce 123 (S028) — template-exact but identity-gated (#28), fraction 0 until identification.
- Measured negatives (do not re-propose): ctors 858 (749 distinct skels), Havok 1,499,
  opcode bodies 1,312, RTDynamicCast prologue 64, IsEqual prefix 139 (prologue artifact),
  staging prefix clusters 1,120/1,004 rows = 849/968 distinct skeletons (bespoke proof).
- Recommended order: SHORT → THUNK-JMP (confirm GEN-THUNK-ADJ boundary first) → OPADAPT + INI2 → CMDINIT → APPEND → VECINIT → DELDTOR (modelled cores only) → SEH after identification.
