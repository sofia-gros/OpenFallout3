# S2-DATALAYOUT-S6B-FIX — STATUS (fix complete, ready for re-audit)

Lane: S2-DATALAYOUT-S6B-FIX (VM only; owner's PC untouched — gaming ban
respected). Target: RA-DATALAYOUT-S6B audit of DL-S6b draft commit
`6baa510` — verdict 13 PASS / 10 FAIL, 17 silently dropped fields.
Fix commit: **`6cea0f4`** on branch `datalayout-s6b-draft` (on top of
6baa510, local only, no push). Worktree:
~/workspace/openfallout3/step2-scratch-datalayout-s6b-draft/work.
Scratch (census script + output, pre-fix snapshots, element re-diff):
~/workspace/openfallout3/s2-datalayout-s6b-fix-scratch/.

## 1. Grammar changes (tools-datalayout-s6b/extract_filescope.py only)

1. **Hex-length arrays (15 dropped fields):** the field declarator
   regex now accepts `0x…` lengths as well as decimal, in the first
   declarator and in extra declarators; lengths convert with
   `int(v, 0)`. Multi-dimension declarators are accepted and multiply
   out (future-proofing; the audit proved none occur in this slice).
2. **`::`-scoped types (1 field):** the wholesale skip of statements
   containing `::` is removed. Type resolution resolves a scoped type
   by its last component (`hkpMoppCode::CodeInfo` → the in-file nested
   block `CodeInfo`), same-file preferred via the existing `_resolve`.
3. **`struct`-keyword-prefixed types (1 field):** `struct` / `class` /
   `union` / `enum` are removed from the statement skip list; leading
   elaborated-type keywords are stripped before parsing
   (`struct S_00d27820_Node** data` → type `S_00d27820_Node**`). A
   statement reduced to a bare (possibly scoped) type name is a
   forward declaration of a nested type and is still skipped — that
   guard replaces the blanket skip. Nested type *definitions* still
   carry `{` and are skipped as before.
4. **`mutable` qualifier (1 wrongly-held field):** `mutable` is
   stripped alongside `const` / `volatile`, both in the recorded field
   type (`_clean_type`) and in `type_size_align`. hkReferencedObject's
   `mutable hkInt16 m_referenceCount` now lands at offset 2 / size 2,
   type recorded as `hkInt16`; hkReferencedObject size −1 → 4
   (base hkBaseObject size 0 + hkUint16 @0 + hkInt16 @2, under the
   layout engine's existing base rules — unchanged by this fix).

Nothing else in the grammar, selection, layout engine or generator
changed. Regeneration through the pipeline; re-runs byte-identical:
extract_out.txt md5 `68bcff664c3da6c334442bd881b12717`,
havok_filescope_g302_data.rs md5 `ce6482249fed03797cb2aa080337c86c`
(both verified across two consecutive runs).

## 2. Completeness proof — independent text-level census

Own census (scratch/census.py; statement-level enumeration of the
selected canon blocks by brace-matching scan + greedy in-order name
matching; token/declarator-based counting that shares nothing with the
extractor's field grammar — hex lengths, multi-dimension arrays,
`::`-scoped, elaborated and qualified types all count; functions,
typedefs, statics, nested definitions and forward declarations do
not). Field **names** were compared per struct, not just counts.

- Census over the 639 automatically matched structs: **found 6,415 /
  landed 6,415 / dropped 0**, per-file diff 0 for all 23 rows, and no
  per-struct name mismatches.
- The 4 template blocks the block-finder cannot match (same 4 the
  audit's finder missed) were hand-censused from the canon text:
  S_00cb5d00_Array in G302:43 = 3/3 (m_data, m_iElementCount,
  m_iCapacityState), same in G302:45 = 3/3, S00daac40_RayArgument in
  G306:4 = 1/1 (value), MergeArray in G309:3 = 3/3 (data, size,
  capacity) — identical to the audit's hand census.
- **Total: found 6,425 = landed 6,425, dropped 0** (pre-fix census:
  6,430 found / 6,413 landed / 17 dropped). Of the landed, **30 fields
  are named holds at offset −1** (G302:17 8, G302:43 8, G302:45 8,
  G305:8 4, G306:4 2 — exactly the audit-verified genuinely
  indeterminable set: template-type fields and expression-length
  arrays; G308:41's spurious `mutable` hold is gone) and **8 structs
  remain size −1** for containing them.
- Reconciliation of the total change (6,430 → 6,425 found): +17
  dropped fields now landed, −5 because one previously *selected*
  block is no longer selected (next item). No other delta.

## 3. Per-row re-diff (element-level, pre-fix vs post-fix extract_out)

All 10 audit-FAIL rows come clean; every corrected size equals the
audit's canon expectation:

| row | result |
|---|---|
| G302:9 | Ctx7a6d70 8→36 (pad arr=28 @0; entries/count →28/32), Island 8→100 (pad arr=92 @0; arr/count →92/96) |
| G302:17 | S_00d27820_Arr 4→8 (+ `data` @0), S_00d27820_Node 196→200 (arr field 4→8 @180; unkbc →188, buf →192) |
| G302:43 | Box 6→26, Holder 4→52; **structs 41→40** — see Holder note below |
| G302:45 | Box 6→26, Holder 4→52 |
| G303:3 | FUN_00d0a4f0 20→32 (pad arr=12 @4; pointers shift +12) |
| G306:4 | ThisClass 104→272 (pad arr=24 @8, pad2 arr=144 @80) |
| G306:7 | ThisClass 104→272 (same) |
| G307:4 | S00dfa940_Simplex 48→9,720 (m_usTrailingValue arr=186 @32, size 9,672) |
| G308:41 | Node 8→72 (pad arr=64 @0), FUN_00e06c40_class 4→20 (pad arr=16 @0), hkpMoppDefaultAssembler 76→92 (+ m_codeInfo @40 size 16, type `hkpMoppCode::CodeInfo`; m_params →56), hkReferencedObject −1→4 (m_referenceCount @2 size 2) |
| G308:43 | FUN_00e06c40_class 4→20 |

**Holder selection note (G302:43, the only structural removal):** the
canon file holds two `Holder` blocks — the 2-field one
(`char pad[0x30]; Box* box;`) and a 5-field one in the audio-stream
section. The trace's only Holder entry states 2 fields. Under the
buggy grammar neither block parsed to 2, so the documented
no-exact-match fallback swept in both; with the grammar fixed, the
2-field block exact-matches the trace entry and is the selected one,
and the 5-field block — named by no trace entry — is no longer landed
for this row. This is a selection correction caused by the grammar
fix, not a dropped declaration: the census above enumerates the
selected blocks and reconciles exactly.

**13 PASS rows: zero landed elements changed** (element-level diff of
every struct size/align and every field name/type/arr/offset/size
across all 23 rows shows changes only in the 10 FAIL rows above —
the newly landed fields alter only their own structs and, in
G302:17, the embedding S_00d27820_Node).

New totals: 643 structs / 6,425 fields / 6,395 known-offset / 204
globals / 0 enums; holds 30 fields / 8 structs (was 31 / 9).

## 4. Draft-STATUS census wording corrections

Appended as a CORRECTION section to
~/workspace/openfallout3/S2-DATALAYOUT-S6B-DRAFT-STATUS.md (original
claims preserved): the 17-drop finding and corrected totals/sizes,
the Holder selection note, G302:14 "27 unique" → **24 unique**
(re-counted from rows286.tsv: 40 entries, 24 unique names), and the
claimed row totals (151/254/196/81/147/118/77) **do not appear in the
trace text** (re-verified for all 7 rows) — that part of the
truncation wording is withdrawn as unverified.

## 5. Tests (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under the lane scratch)

- `cargo test -p fo3_physics` → **exit 0; 46 passed, 0 failed**
  (43 lib + 1 + 2), including the regenerated manifest test
  `manifest_matches_extractor_output` and both literal pins
  (hkpConstraintInstance 52/13, BufferRequirements 32/8).
- Warnings in touched files: **0** (fresh `cargo check -p fo3_physics`
  output greps clean for havok_filescope_g302_data.rs and lib.rs;
  lib.rs itself unchanged by this fix).
- Decompiler identifiers in the generated module: 0 hits outside the
  test's existing `concat!` obfuscation (unchanged from the draft).

## Bottom line for the parent

The 10 FAIL rows (G302:9, G302:17, G302:43, G302:45, G303:3, G306:4,
G306:7, G307:4, G308:41, G308:43) now land every canon declaration:
census found = landed = 6,425, dropped = 0, remaining holds are the
30 audit-verified genuine ones. One judgment call to surface at
re-audit: G302:43 lands one fewer struct than the draft (the 5-field
audio-section `Holder`, swept in pre-fix only by the no-exact-match
fallback; the trace's 2-field entry now exact-matches the true
Holder). Ready for independent re-audit of the changed rows.
