# RA-DATALAYOUT-S5 — independent re-audit STATUS (READ-ONLY, VM only, PC untouched)

Target: S2-DATALAYOUT-S5-DRAFT commit 6891df6, branch `datalayout-s5-draft`.
Auditor scratch: ~/workspace/openfallout3/ra-s5-scratch/ (my_audit.py, checks23.py, repro/).
Exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓. Canon tree f3_decomp @ f5bac1b ✓.

## Item 1 — Independent layout recompute: ELEMENTS PASS, CENSUS COUNT FAIL (off by one)
My own fresh parser (ra-s5-scratch/my_audit.py: canon block parser + 32-bit MSVC
fixpoint, independent selection) recomputed all layouts and element-diffed against
BOTH the committed extract_out.txt AND the Rust manifest parsed directly from
havok_file_data.rs: **0 differing elements**.
- My totals: 283 structs, 2,123 fields (2,074 known-offset, 49 at −1), 18 size −1,
  **89 globals**, 22 unmatched, 6 atom cases, threshold 23.
- Draft census claims 90 globals / 2,503 total. **The 90th global does not exist**:
  extract_out.txt has 89 `GLOBAL ` lines; the 90th grep hit is the header line
  `GLOBAL_FN_VA_COUNT 61152`. True census = **2,502 elements** (2,123+283+89+6+1),
  0 differing among transcribed. No element is missing — the draft STATUS total is
  a counting artifact only. Per-row table in the draft STATUS: all 45 rows match
  my recompute exactly (structs/fields/known/globals/unmatched).
- Spot checks ✓: ConstraintNode size 24, offsets [0,2,4,8,12,16,20]; atom cases
  0x17→flag 8, 0x18→+0x50/1, 0x19→0x10, 0x1a→+0x50/4, 0x1b→recurse, 0x1c→+0xd0/2;
  chain threshold 23; velocity-motor chain sizes 8/12/16/28 reproduced.

## Item 2 — G259 cross-check adjudication: RESTING ON CANON SOURCE IS ACCEPTABLE
My own bounded scan (own PE parse; global VA set harvested from all canon
@f3/@fnv annotations = 61,152 VAs): VA 0x00d22090, next global VA 0x00d220a0,
16 bytes `b4 3f e4 00 b9 1c 07 11 01 e8 02 e8 c8 ff c3 cc` → decodes to unrelated
code (mov ah,0x3f; in al,0; mov ecx,0x111071c; call; ret; int3); **0 of the 6 case
immediates present** — draft's scan statement is accurate in every particular.
The `@fnv 0x00d22090` annotation exists exactly once (hkpconstraintatom.cpp) and
does not map onto this build. SPEC §2.1 ranks canon source (a) first; binary
cross-check (b) overrides only where it disagrees — here (b) yields no evidence
at all, so there is no disagreement. My independent canon-source parse of the
switch and the `while (node->type >= 23)` walker reproduces all 6 cases + the
threshold exactly (and the ledger trace, used only as a check, agrees).
**Verdict: values need NOT be held; canon-source resting is correct here.**

## Item 3 — Held sub-elements: MOSTLY GENUINE, THREE ROWS NOT GENUINE
- 49 offset −1 fields + 18 size −1 structs: GENUINE. Neg types are template
  instantiations with no canon body under the exact name (hkArray<…>,
  ConstraintArray<…>, hkArr<…>), stand-ins (FUN_00cdf190_Vec), exact-name-absent
  types (hkVector4/hkRotation — only address-tagged variants hkVector4DEE7 /
  hkRotation:hkMatrix3{} exist), hkpConeLimit/TwistLimitConstraintAtom (no block
  in any of the 45 files), plus primitive fields downstream of an unknown field
  (legitimate offset propagation). All 18 size −1 structs contain a −1 field or
  have an unsized base (hkpConstraintChainInstanceAction: 0 fields, base
  hkpAction unsized).
- G267:7: GENUINE. Canon file (2,001 bytes) contains only hkBool_ret {char} +
  method-host helpers; the trace itself states the rotational data layout lives
  in the Havok header and is NOT reconstructed in this file.
- 22 unmatched trace names: 16 genuine (no determinable layout: hkVector4q,
  hkRotationD52F, DD05, m_vec, m_auiHeaderValues, union, C865, D1E5A, and names
  whose in-file blocks have scoped/unknown bases or unknown field types —
  G263:11, G273:5 ×2, G274:7, G279:13; note the draft's phrasing "no block in
  file" is imprecise for these — blocks exist but are not size-determinable).
  **6 NOT genuine** (see FAIL rows): the extractor's block grammar only accepts
  `: public <name>` inheritance, so it missed complete in-file bodies written
  with plain `: Base` inheritance, although the base sizes are already in the
  manifest and every field is a primitive/pointer:
  - G279:5: hkpSimpleContactConstraintAtom {u16,u16}, hkpAngConstraintAtom
    {u8,u8}, hkpAngFrictionConstraintAtom {u8,u8,u8} — all bodies in
    hkpconstraintdata.cpp itself, base hkpConstraintAtom size 2 already in the
    manifest → sizes 6 / 4 / 6 determinable. Draft STATUS's claim "these live
    in other rows' files" is factually wrong.
  - G286:3: Node858 {int,int,Object858*,float} and Breakable858
    {int,int,Object858*,int,float,u8,u8} — bodies in-file, base Object858
    size 16 in manifest → sizes 32 / 44 determinable. (Type2/6/7Object858
    additionally hinge on method-only Payload858 + expression array lengths —
    borderline; Node858/Breakable858 alone defeat the hold.)
  - G285:8: S88b50_Collidable — body in-file, base S88b50_CdBody in-file
    {ptr,u32,ptr,ptr}=16, last field S88b50_PtrArray in-file {ptr,int,int}=12,
    all other fields primitive → full layout determinable.

## Item 4 — Reproducibility: PASS
Re-ran the committed extractor + generator from copies in ra-s5-scratch/repro/:
extract_out.txt byte-identical (cmp ✓) and the generated havok_file_data.rs
byte-identical to the committed port module (cmp ✓).

## Item 5 — Test independence: PASS (one dead assertion noted)
The 4 tests in havok_file_data.rs: (1) manifest test re-reads the committed
extractor output via include_str! and element-diffs every field/struct/global
against it — expectations come from the extractor output, never from the
manifest under test; (2–4) literal tests pin independent constants
(ConstraintNode 24/[0,2,4,8,12,16,20]; the 6 atom cases + threshold 23;
velocity motor size 28 + base name). None computes expectations from
HAVOK_FILE_DATA. Note: the manifest test contains one tautological assertion
(`assert_eq!(entry.structs.len(), entry.structs.len())`), but struct count is
independently covered by the pos_of.len() check — no coverage gap.

## Item 6 — Scope: PASS
The 45 rows are exactly final_groups.json DL-HAVOK-FILEDATA (G259:6…G290:29);
286 locs across all groups are unique (no overlap, S5 ∩ others = ∅);
reconciliation 19+50+40+44+45+88 = 286 ✓.

## Per-row table (landed elements independently reproduced = PASS; FAIL = item-3 hold not genuine)
| row | verdict | note |
|---|---|---|
| G259:6 | PASS | atom switch + threshold verified (item 2) |
| G260:4 | PASS | |
| G261:7 | PASS | hkVector4q hold genuine |
| G262:8 | PASS | |
| G263:11 | PASS | hold genuine (stand-in base/unknown field types) |
| G263:17 | PASS | |
| G264:7 | PASS | |
| G265:7 | PASS | |
| G266:6 | PASS | |
| G266:8 | PASS | |
| G267:7 | PASS | hold genuine (trace-stated header-only layout) |
| G268:6 | PASS | |
| G269:5 | PASS | |
| G270:6 | PASS | |
| G271:5 | PASS | |
| G272:6 | PASS | hkRotationD52F hold genuine |
| G273:5 | PASS | holds genuine-in-outcome (scoped/unknown bases) |
| G273:9 | PASS | |
| G274:7 | PASS | hold genuine-in-outcome (hkArray field type) |
| G274:9 | PASS | |
| G275:7 | PASS | |
| G276:4 | PASS | |
| G277:5 | PASS | trace field names, not structs — genuine |
| G277:20 | PASS | |
| G278:11 | PASS | |
| G279:5 | **FAIL** | 3 atom structs determinable from own file (item 3); all landed elements correct |
| G279:13 | PASS | ConstraintReference size genuinely undeterminable (Matrix4f) |
| G280:9 | PASS | |
| G281:3 | PASS | |
| G282:3 | PASS | |
| G283:3 | PASS | motor chain 8/12/16/28 verified |
| G284:6 | PASS | |
| G285:8 | **FAIL** | S88b50_Collidable fully determinable in-file (item 3); landed elements correct |
| G285:10 | PASS | |
| G286:3 | **FAIL** | Node858/Breakable858 determinable in-file (item 3); landed elements correct |
| G287:17 | PASS | |
| G287:30 | PASS | |
| G288:3 | PASS | |
| G288:8 | PASS | |
| G289:12 | PASS | C865 hold genuine |
| G290:4 | PASS | |
| G290:8 | PASS | |
| G290:13 | PASS | |
| G290:25 | PASS | |
| G290:29 | PASS | D1E5A hold genuine |

## Summary
42/45 rows PASS. 3 FAILs (G279:5, G285:8, G286:3) are completeness failures of
the hold classification, not data errors: every landed element in all 45 rows
reproduced with 0 diffs. Two draft-STATUS corrections needed: (a) census is
2,502 elements / 89 globals, not 2,503 / 90; (b) the "no block in file" reason
for the 22 unmatched names is inaccurate — several blocks exist in-file but
were missed by the extractor's `: public`-only inheritance grammar; for
G279:5/G285:8/G286:3 (6 names) the layouts are fully determinable and should
be landed, not held.
