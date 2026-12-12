# S2-DATALAYOUT-S3-FIX — STATUS

Lane: S2-DATALAYOUT-S3-FIX (VM only, PC untouched). Fixes the 3 FAILs from
RA-DATALAYOUT-S3 (37/40 PASS) on branch `datalayout-s3-draft`.
New commit: **76e2dfc** on top of c505c77, local only, no push. Worktree clean.

## Fix 1 — AnimData 9th field (G012:417 + G018:195)

- Naming evidence: the canon consumer code (f3_decomp) defines this table's
  record five times — `Entry` (f3blk_00440000_o2.cpp:26119), `BlendGroupInfo`
  (same file:50575), `GroupInfo` (f3blk_006e0000_o2.cpp:84278), `Entry460af0`
  (f3blk_00460000_o2.cpp:9147), `PAnimDesc` (f3blk_00700000_o2.cpp:41251) —
  and in **all five** the +0x20 word is unnamed (`unk20` / `u20`). Named fields
  exist only for +0x00 (section/channel/kind) and +0x04 (kind/action). My own
  capstone xref scan of the binary (MD5 cca1519163124089e768cfe336c416a5,
  asserted) found no absolute reference to 0xf5acc8 (base+0x20) either. So
  canon gives the field no semantic name; following the port's existing
  convention for the other unnamed fields (field2..field6), it is added as
  **`field8`**, with a doc comment recording that canon carries it unnamed and
  that its values are 0/1 with 1 exactly on the action-type groups (all
  Attack*/AttackSpin* groups, BlockHit, Recoil, JamA–JamK, Stagger, Death).
- Generator: the anim regex now captures the 9th value; `AnimGroupRecord`
  gains `pub field8: i32`. Regenerated table: **75 records with field8 = 1,
  107 with 0** — exactly the binary distribution RA measured.
- Test: `anim_records_match_extractor` now asserts `fields.len() == 9` and
  compares `rec.field8` against `fields[8]` for every record (previously only
  `fields[..7]` — the root cause of the miss).
- Mutation check: flipping record 25 ("AttackLeft") field8 1→0 in the
  generated file makes the test fail with
  `assertion left == right failed: anim 25 field8, left: 0`. File then
  restored by re-running the generator (byte-identical regeneration verified).

## Fix 2 — G300:10 vtable-pointer slots

- Verified from the binary myself (own PE-section parse, MD5 asserted):
  0x010ccf7c / 0x010ccf8c / 0x010ccfac lie in `.data` beyond its raw size
  (BSS zero-fill) = **0**; 0x00e86ec8 lies in `.rdata` = **0x00a649d0**.
  Matches RA exactly. (Evidence script:
  ~/workspace/openfallout3/s2-datalayout-s3-fix/verify_g300.py)
- The extractor already emitted these as `vtable_slot` sections in
  extract_out.txt; the generator never consumed them. gen_port.py now parses
  them and emits `AABB_TREE_MANAGER_VTABLE_SLOTS: [(u32, u32); 4]` =
  (0x010ccf7c, 0), (0x010ccf8c, 0), (0x010ccfac, 0), (0x00e86ec8, 0x00a649d0)
  in fo3_physics canon_data_tables.rs, doc-noted that the deleting-destructor
  vtable addresses (code immediates) remain held-named.
- New physics census test `aabb_tree_manager_vtable_slots_match_extractor`
  parses the extractor's vtable_slot lines and element-diffs the port table.
- The draft STATUS's "all zero / transcribed" claim is explicitly corrected
  in the appended Correction section (see Fix 4).

## Fix 3 — Census, wording, provenance

- Census: draft claim 3,313 → honest before-fix verified **3,308** (RA's
  recount: −4 phantom G300:10, −1 S025:816 overcount). After fixes:
  **3,494** = 3,308 + 182 AnimData 9th-field values + 4 G300:10 slot values,
  0 differing.
- S025:816: parameter lists hold **20 names** (recounted from extractor
  output: 1+2+3+2+2+3+3+2+2), not 21.
- G296:26 wording corrected to f32 bits **0x7f7fffee** (was "0x7f7fffff" in
  the draft STATUS prose; the port value itself never changed).
- TOI provenance (SPEC §3): two defects fixed — extract_tables2.py printed
  the bits byte-swapped (`bits=0x{raw.hex()}` → `bits=0xeeff7f7f`), and
  gen_port.py ignored the parsed bits and recomputed the value from a
  decimal literal. Extractor now prints the true little-endian bits;
  re-running it changes exactly one line of extract2_out.txt
  (bits=0x7f7fffee). gen_port.py now uses the parsed bits directly
  (`f32::from_bits(0x7f7fffee)` — value unchanged). The physics TOI test now
  parses `bits=0x…` from the extractor output and compares `to_bits()`,
  instead of asserting the decimal literal.

## Fix 4 — Correction section

Appended to ~/workspace/openfallout3/S2-DATALAYOUT-S3-DRAFT-STATUS.md
(original claims preserved, nothing erased): 9th-field root cause
(test compared fields[..7]), G300:10 non-landing + false "all zero",
census recount 3,313 → 3,308 → 3,494, G296:26 bits wording, TOI provenance.

## Verification (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=…/step2-scratch-datalayout-s3-draft/target-fix)

- Scoped suites `cargo test -p fo3_gamebryo_core -p fo3_physics -p fo3_script
  -p fo3_esm -p fo3_ui`: **1,973 passed, 0 failed** (draft: 1,972; +1 = the
  new vtable-slots census test). DL-S3 census tests: gamebryo 12, physics 8
  (was 7), script 5, esm 1, ui 1 = 27.
- `cargo check --all-targets` on the 5 crates: **0 warnings in all touched
  files** (pre-existing warnings in untouched files left as-is).
- Reproducibility: re-running all three extractors reproduces all three
  committed outputs byte-identically (cmp); re-running gen_port.py
  reproduces the generated .rs files byte-identically.
- No decompiler identifiers (FUN_/DAT_/Cls_) in the generated port code
  (grep, 0 hits).
- Mutation check on the AnimData 9th field: fails as required (see Fix 1).

Scratch (audit scripts, repro outputs) kept under
~/workspace/openfallout3/s2-datalayout-s3-fix/.
