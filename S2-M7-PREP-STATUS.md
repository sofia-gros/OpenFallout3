# S2-M7-PREP — GEN-ACC-6 (w51) integration recipe (READ-ONLY, VM lane) — COMPLETE

Started: 2026-12-06 02:33 JST. Finished: 2026-12-06 ~02:45 JST.
Scope: exact integration recipe for the 6 GEN-ACC-6 rows on w51 @ 2060ec0
into int6 @ ac24495b532fdc39639610b6811e0188226bea59 (port/int-20261205,
HEAD verified live on PC this lane). No code edits, no ledger edits, no
merges performed. Scratch evidence: ~/workspace/openfallout3/step2-scratch-m7-prep/
(havok_base.rs / havok_w51.rs / havok_int6.rs / havok_resolved.rs + diffs).

## VERDICT: Route (a) — sequenced merge with a named, purely mechanical
## resolution (concatenate the two EOF appends). No behavioural judgement
## is required anywhere. Route (b) re-home is unnecessary; keep it only as
## fallback if the merge presents any hunk beyond the single one mapped here.

---

## 1. The 6 rows (verified from GAP-AUDIT backlog-rows.tsv + BATCH/GEN records)

Impl commit: **2060ec00045736bbc71ae7efdee61387a83acdda** on port/s2-w51
(worktree A:\Project\openfo3-s2-w51, base 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5).
Commit diff = 4 files, +237/−0, insertions only (diffstat in scratch).

| ledger:line | canon VA | canon body | accessor implemented (w51) | file |
|---|---|---|---|---|
| ledger-S006.tsv:340 | 004f0760 | mov eax,224 (0xe0) — bhkRigidBody | `BhkRigidBodyState::constant_int_224(&self) -> i32 = 224` | fo3_physics/src/havok_accessors.rs |
| ledger-G014.tsv:115 | 005eaa50 | mov al,1; ret 0x10 — FindTriangleForLocationWaterFilter@PathBuilder | `PathBuilderState::find_triangle_for_location_water_filter(&self, i32, i32, i32, i32) -> bool = true` | fo3_navigation/src/path_accessors.rs (NEW) + 1 mod line in lib.rs |
| ledger-S020.tsv:401 | 007bc2e0 | mov eax,[ecx+0xc8] — Explosion | `ExplosionState::field_0xc8(&self) -> i32` | fo3_combat/src/explosion.rs |
| ledger-G031.tsv:211 | 00a48490 | lea eax,[ecx+0x38] — hkXmlPackfileReader | `HkXmlPackfileReaderState::field_0x38_ref(&self) -> &i32` | fo3_physics/src/havok_accessors.rs |
| ledger-G349.tsv:398 | 00a498c0 | mov eax,[ecx+0x14] — hkPackfileReader | `HkPackfileReaderState::field_0x14(&self) -> i32` | fo3_physics/src/havok_accessors.rs |
| ledger-G349.tsv:328 | 009b0620 | mov eax,[ecx+0x14] — hkClass (PROBABLE→CONFIRMED by GEN-ACC-6 predecessor) | `HkClassState::field_0x14(&self) -> i32` | fo3_physics/src/havok_accessors.rs |

## 5. Ledger state (checked FIRST-hand this lane, audit/chunks/*.tsv)
All 6 rows: field 5 = **合格**, NF=8 — S006:340 ✓, G014:115 ✓, S020:401 ✓,
G031:211 ✓, G349:398 ✓, G349:328 ✓. No discrepancy; nothing unflipped.
(These rows are flipped-but-unintegrated: the flip is already done, the
integration lane must NOT re-flip anything.)

## 2. The interleave map — havok_accessors.rs (the only conflicting file)

Measured three-way (base 2b5a302 = 111 lines; files in scratch):

- **Base (111 lines)** ends with `mod acc5_tests` closing at line 111.
  Contents: HkpRigidBodyState, HkpShapePhantomState (+ their Default impls,
  accessors, acc5_tests).
- **int6 side @ ac24495 vs base: +36 lines, ONE pure EOF append** (lines
  112–147 of the int6 file): blank line + `HkpMotionState` struct +
  `impl Default for HkpMotionState` + `set_field_0xcc` impl +
  `mod gen_setters_tests` (1 test: `hkpmotionstate_setters`).
  (This is the ACC-5-lineage addition INT-34 called "ACC-5".)
- **w51 side @ 2060ec0 vs base: +144 lines, ONE pure EOF append** (lines
  112–255 of the w51 file): blank line + 4 structs, each with its OWN
  `impl Default for <that type>` + accessor impl — `HkClassState`
  (field_0x14), `HkPackfileReaderState` (field_0x14),
  `HkXmlPackfileReaderState` (field_0x38_ref), `BhkRigidBodyState`
  (constant_int_224) — + `mod acc6_tests` (3 tests:
  acc6_hk_class_field, acc6_packfile_reader_fields,
  acc6_bhk_rigid_body_constant).

**Why it conflicts, precisely:** both sides append at the SAME anchor —
immediately after base line 111 (EOF) — so git sees one add/add conflict
hunk at EOF. INT-34's "interleaved around the shared Default impl" is the
conflict rendering: the two sides' near-identical `impl Default for …`
boilerplate blocks alternate inside the hunk. **There is no shared Default
impl** — there are 5 distinct `impl Default for <Type>` blocks in the hunk
(1 int6-side for HkpMotionState, 4 w51-side, one per new struct), each for
a different type. No line of either side modifies, moves, or depends on any
line of the other; the appends share zero symbols.

**Symbol-collision check on the concatenation (done on the constructed
resolved file):** 7 structs, each exactly once (HkpRigidBodyState,
HkpShapePhantomState, HkpMotionState, HkClassState, HkPackfileReaderState,
HkXmlPackfileReaderState, BhkRigidBodyState); 7 `impl Default for X`,
exactly one per struct; 3 test modules, each once (acc5_tests,
gen_setters_tests, acc6_tests). The only repeated method names
(`field_0x14` ×2, `field_0xa0_ref` ×2) are on *different* structs — legal,
and one of those pairs already exists in the base file.

## 3. Chosen route (a): sequenced merge + named resolution

Integration lane recipe (PC, clone-of-int6 lane like INT-34/35, NO push
unless briefed):

1. Fetch 2060ec0 from sibling A:\Project\openfo3-s2-w51 (local fetch by
   hash) into the integration tree at int6 @ ac24495; `git merge` it.
2. Expect EXACTLY ONE conflict, in crates/fo3_physics/src/havok_accessors.rs,
   a single EOF add/add hunk. The other 3 files merge cleanly — proven:
   between base 2b5a302 and int6 @ ac24495, explosion.rs and
   navigation/src/lib.rs are byte-identical to base and path_accessors.rs
   does not exist in int6 (ls-tree verified), so w51's changes there are
   one-sided (explosion.rs +43 EOF append: ExplosionState + acc6_tests;
   lib.rs +1 line `pub mod path_accessors;` after `pub mod path_handler;`;
   path_accessors.rs new file, 49 lines).
3. **Resolution (named, exact): in the conflict hunk keep BOTH appends,
   int6-side block first, then the w51-side block, verbatim, no edits.**
   I.e. the resolved file = base(111) + int6 append(36) + w51 append(144)
   = **291 lines**. This construction was built and verified locally this
   lane (scratch havok_resolved.rs): diff vs int6 file = exactly the w51
   append; diff vs w51 file = exactly the int6 append; both construction
   orders agree byte-for-byte.
4. If the merge presents ANY additional hunk or any hunk that is not this
   EOF append/append shape → STOP and fall back to route (b): hand-apply
   the same concatenation as a fresh commit on ac24495 (append
   scratch-identical w51 lines 112–255 of havok_w51.rs to the int6 file,
   plus the other 3 files' changes verbatim from the 2060ec0 diff). The
   payload is identical either way; (b) needs no judgement either, it is
   only slower.

**Post-merge function inventory of havok_accessors.rs (291 lines) — nothing
lost, nothing duplicated:**
- Base: HkpRigidBodyState (field_0x98_ref, field_0x98_ref_second,
  field_0xa0_ref, field_0xe0_ref), HkpShapePhantomState, acc5_tests.
- From int6 side: HkpMotionState + set_field_0xcc, gen_setters_tests
  (hkpmotionstate_setters).
- From w51 side: HkClassState::field_0x14, HkPackfileReaderState::field_0x14,
  HkXmlPackfileReaderState::field_0x38_ref, BhkRigidBodyState::constant_int_224,
  acc6_tests (acc6_hk_class_field, acc6_packfile_reader_fields,
  acc6_bhk_rigid_body_constant).

## 4. Verification plan for the integration lane

Baselines (run totals, 0 failed):
- int6 @ ac24495 (INT-35 full smoke, measured): fo3_physics **40**,
  fo3_combat **114**, fo3_navigation **3**.
- w51 @ 2060ec0 (BATCH-GEN-ACC-6 snapshot, measured on its old base):
  fo3_physics 24, fo3_combat 99, fo3_navigation 3 — its acc6 delta over its
  own base is +3 / +1 / +1 = the 5 acc6 tests.

Expected AFTER integration on ac24495 (state before running):
- fo3_physics **43**, fo3_combat **115**, fo3_navigation **4**, 0 failed.
- Flip-side name check (all 5 must be present and ok):
  acc6_hk_class_field, acc6_packfile_reader_fields,
  acc6_bhk_rigid_body_constant (physics); acc6_explosion_field (combat);
  acc6_water_filter_always_accepts (navigation).
- Preservation check: name-list diff per crate vs the ac24495 baseline —
  zero names lost (in particular hkpmotionstate_setters and all acc5_tests
  names in physics must survive the resolution).
- Scoped runs only: `cargo test -p fo3_physics -p fo3_combat -p
  fo3_navigation` with a private CARGO_TARGET_DIR (per standing rules);
  no other crate is touched by this merge (4 files, 3 crates).

## Notes / caveats
- INT-34 aborted this merge on w75@b373511-lineage; the conflict there is
  the same single EOF hunk (the +36 HkpMotionState append was already in
  that lineage). INT-35 has since landed the rest of the backlog into int6,
  which does not change this file's picture (verified: int6's delta vs base
  for all 4 w51 files is only the +36 havok append).
- VM has no rustc, so the constructed resolved file was verified by exact
  diff/symbol census, not by a standalone compile; the integration lane's
  scoped cargo test above is the compile gate.
- One earlier PC query this lane was interrupted by a service restart and
  was simply re-run (read-only git); no flagged-output stop occurred.
