# S2-RA-DATALAYOUT-S5-2 — STATUS (complete)

Lane: S2-RA-DATALAYOUT-S5-2 (VM only, NO PC work). Light re-audit of the
2 FIX4 rows (commit e2c7fc3, branch datalayout-s5-draft) + identification
of DL-S5 rows affected by FIX4's 49 newly found non-class-5 drops.
Read-only audit: draft tree and ledgers NOT modified (only this STATUS
and scratch propagate.py were written; private cargo target dir deleted
after the run).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-s5-2/propagate.py.
Canon: f3_decomp @ f5bac1b, re-read by me directly.

## Task 1 — the 2 FIX4 rows: BOTH PASS

### G274:9 ConstraintInfo — PASS (every element proven)
Canon (hkppoweredchaindata_gs_ehsc_nogs_noehsc_variant.cpp):
- Vector (lines 178–190): only member is a declarator-less union
  { __m128 simd; struct { float x, y, z, w; }; } → size 16, align 16
  (simd @0/16; x @0/4, y @4/4, z @8/4, w @12/4). Vector is NOT itself a
  selected/landed struct in this file; its computed 16/16 is proven by
  the landed ConstraintInfo record: struct align 16 and all four Vector
  fields size 16 (pre-fix they were size 0, struct 16/4).
- ConstraintInfo (lines 238–246): Vector pivotA, pivotB; Vector target,
  targetB; void* motors[3]; unsigned char switched; unsigned char unk4d;
  short unk4e. MSVC layout at align 16: pivotA @0/16, pivotB @16/16,
  target @32/16, targetB @48/16, motors @64/12, switched @76/1,
  unk4d @77/1, unk4e @78/2 → size 80, align 16.
- Landed record (extract_out idx 143) matches name/type/offset/size for
  all 8 fields exactly. No divergent element.

### G285:8 NativeGotoSchema — PASS (every element proven)
Canon (hkpconstraintsolversetup.cpp:2149–2157): union { float header;
struct { unsigned char type, b1, b2, b3; }; }; int relative; → header
@0/4 (float), type @0/1, b1 @1/1, b2 @2/1, b3 @3/1, relative @4/4 (int),
size 8, align 4. Landed record (idx 224, 6 fields) matches exactly.
No divergent element.

### FIX4 diff claim — VERIFIED independently
My own diff of FIX4's before-image vs the committed extract_out.txt:
excluding the 298 newly added CENSUS report lines (a reporting addition,
not landed data), the ONLY differing lines are the idx 143 record
(1 STRUCT + 8 FIELD lines), the idx 224 record (1 STRUCT + 1→6 FIELD
lines) and the TOTAL line (fields 2213→2218, known-offset 2153→2158).
Claim confirmed as stated.

### Literal tests — VERIFIED independent + mutation evidence sound
Both tests are hand-written literal arrays embedded in gen_port.py
(constraint_info_powered_variant_literals: all 8 fields name/offset/size
+ size 80/align 16 + motors type void*/array_len 3;
native_goto_schema_literals: all 6 fields name/type/offset/size +
size 8/align 4) — not parsed from extractor output, so they are
independent of the manifest they check. FIX4's mutation evidence is
sound in both directions (literal-side 80→79 fails only that test;
manifest-side relative offset 4→5 fails both the manifest-diff test and
the literal test), and the final restored run was green.

### Scoped suite re-run by me
`cargo test -p fo3_physics` (flock -w 1800, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR, toolchain 1.99.1): **49 passed, 0 failed** (46 lib +
1 + 2), exit 0 — identical to FIX4's reported 49/0. Private target dir
deleted afterwards.

## Task 2 — rows affected by the 49 non-class-5 drops

Method: FIX4 diag_out.txt itemizes 42 blocks (49 dropped declarators;
the 43rd pre-fix mismatch block was NativeGotoSchema, class-5, now
fixed). Each block's struct idx → file idx → ledger row via the
committed extract_out.txt FILE lines, cross-checked against the S5
per-row table (step2-scratch-datalayout-s5-draft/per_row_table.md,
45 rows). Drop counts below sum to exactly 49. I additionally scanned
ALL landed structs/fields for propagation (by-value field type or base
class naming an affected block): the only cross-row propagation is via
hkpConstraintData (idx 54, G263:17), the slice's only landed block of
that name, landed size 8 (base hkReferencedObject 8 + 0 fields) vs
correct 12 (m_ulUserData, unsigned long, dropped behind `public:`).
Two derived structs in other rows were computed from the corrupted
base size 8: WheelConstraintLayout (G269:5, first field landed @8;
canon field name `unknown0c` encodes offset 0x0c=12) and
S00d4f170_StandIn (G275:7, first field landed @8; canon name `unk0C`
encodes 12). Both rows are therefore affected even though their own
blocks' censuses reconcile. (The remaining field references to affected
names are same-row by-value uses — hkTransformCBE7 in G261:7 — or
pointers, which carry no size effect; all other base references are
same-row.)

### HELD — 23 rows (flip must wait for FIX5 + re-audit)
Direct (21 rows, 42 blocks, 49 drops):
- G259:6 — 1 block (hkpMassChangerModifierConstraintAtomq), 1 drop
- G261:7 — 4 blocks (FUN_00cbe1d0_cls, hkTransformCBE7, FUN_00cbe750_C,
  hkpHingeTransforms), 4 drops
- G262:8 — 2 blocks (FUN_00cb8a80_cls, hkObjCB90), 3 drops
- G263:11 — 2 blocks (FUN_00e47e50_class, CurveSmoothingGetter), 2 drops
- G263:17 — 1 block (hkpConstraintData), 1 drop
- G265:7 — 2 blocks (hkObjD4FD, hkpPrismaticTransforms), 2 drops
- G268:6 — 1 block (S00d4f0c0), 1 drop
- G270:6 — 3 blocks (GenericConstraintAtomScheme, FUN_00d4df30,
  hkpBreakableConstraintDataD4E0), 9 drops
- G271:5 — 1 block (FUN_00d53d90), 1 drop
- G272:6 — 1 block (hkpConstraintFramesD52F), 1 drop
- G273:5 — 2 blocks (hkpPhantomOverlapDD04,
  hkpConstraintChainInstanceAction), 2 drops
- G274:7 — 2 blocks (hkBaseE3B8, FUN_00e3b8f0), 2 drops
- G276:4 — 1 block (hkpStiffSpringChainDataConstraintInfo), 1 drop
- G279:13 — 2 blocks (hkpEntityCF3D, hkpPairCF3D), 2 drops
- G282:3 — 4 blocks (S00d862a0_Ref/_Motor/_Limited/_Spring), 4 drops
- G283:3 — 1 block (hkpLimitedForceConstraintMotor_d861), 1 drop
- G287:17 — 4 blocks (hkpEntityC9C3, hkpEntityExtendedListeners,
  hkpEntityC9C0, hkpEntityC9C7), 4 drops
- G289:12 — 2 blocks (FUN_00c86490_Class, hkReferencedObjectC864F),
  2 drops
- G290:4 — 2 blocks (hkReferencedObjectD1E8, hkReferencedObjectD1E6F),
  2 drops
- G290:8 — 2 blocks (FUN_00d1ecc0_Class, hkpSphereMotionX), 2 drops
- G290:29 — 2 blocks (hkReferencedObjectD1E41, hkReferencedObjectD1E5A),
  2 drops
Propagation (2 rows, via corrupted hkpConstraintData base size):
- G269:5 — WheelConstraintLayout offsets/size computed from base 8,
  correct base 12
- G275:7 — S00d4f170_StandIn offsets computed from base 8, correct
  base 12 (its struct size was already −1 held; its landed field
  offsets are the affected elements)

### Flip-eligible — 22 rows
G260:4, G264:7, G266:6, G266:8, G267:7, G273:9, G274:9 (FIX4-fixed,
re-audited PASS above), G277:5, G277:20, G278:11, G279:5, G280:9,
G281:3, G284:6, G285:8 (FIX4-fixed, re-audited PASS above), G285:10,
G286:3, G287:30, G288:3, G288:8, G290:13, G290:25.
**DL-S5 flip-eligible count: 22 of 45.** (Eligibility is in the same
sense as the earlier RA pass: these rows are untouched by either the
class-5 defect or the 49 non-class-5 drops; their previously recorded
held sub-elements — offset −1 fields, −1 struct sizes, unmatched trace
names — stand as before and are not re-judged here.)

## Census coverage statement
Task 1: 2 of 2 FIX4 rows, every field of both structs (8 + 6) plus
both struct size/align values, proven against canon text I read myself;
diff claim checked over the full extract_out (298 structs / 2,218
fields). Task 2: all 42 itemized blocks mapped (49/49 drops accounted,
per-row drop counts sum to 49); propagation scan covered all 298
landed structs' bases and all 2,218 landed fields' types. Nothing
outside this scope was re-audited; no other row's PASS is re-asserted
beyond the drop-impact question asked.
