# RA-DATALAYOUT-S3-2 — STATUS (confirmation re-audit of the DL-S3 fix, READ-ONLY, VM only, PC untouched)

Lane: RA-DATALAYOUT-S3-2. Target: FIX commit `76e2dfc` on branch `datalayout-s3-draft`
(worktree `~/workspace/openfallout3/step2-scratch-datalayout-s3-draft/work`, git status
clean before and after; nothing in the audited tree was modified — my mutation run used
my own local clone under `~/workspace/openfallout3/ra-datalayout-s3-2/clone`).
Method: my own extractor/differ (`~/workspace/openfallout3/ra-datalayout-s3-2/my_audit2.py`,
separate code from both the draft's and the FIX lane's) parsed the PE section table of the
canon exe itself and element-diffed binary bytes against the committed port literals.
Canon exe MD5 asserted in-script: `cca1519163124089e768cfe336c416a5` ✓.

## Overall verdict

**ALL 5 ITEMS PASS. DL-S3's 40 rows are now fully audit-clean**: 25 rows fully
transcribed and reproduced element-for-element, 9 rows PASS-as-partial (every landed
element reproduced; every held sub-element previously verified genuinely unlandable,
plus G300:10's dtor-immediate part), 6 rows PASS-as-held-named. No FAILs remain.
The 3 RA-DATALAYOUT-S3 FAILs (G012:417, G018:195, G300:10) are genuinely fixed.

## Item 1 — AnimData 9th field: PASS

- My binary read at base 0xf5aca8, 182 records × 9 i32 (name ptr at +28, 9th field at
  +32): field8 distribution **{1: 75, 0: 107}**, ones at record indices
  25–72, 79–90, 139–140, 152–164 — exactly the distribution RA measured.
- My element diff of all 182 port `AnimGroupRecord`s against the binary (fields 0–6,
  name string, and field8): **0 diffs**; the port's set of field8=1 positions is
  identical to the binary's.
- Naming/doc honesty: I read all five canon definitions of this table in f3_decomp
  (`Entry` f3blk_00440000_o2.cpp:26119, `BlendGroupInfo` ibid.:50575, `GroupInfo`
  f3blk_006e0000_o2.cpp:84278, `Entry460af0` f3blk_00460000_o2.cpp:9147, `PAnimDesc`
  f3blk_00700000_o2.cpp:41251). In **all five** the +0x20 word is unnamed
  (`u20`/`unk20`); no canon name exists. The port's name `field8` follows its own
  field2..field6 convention for unnamed words, and the doc comment states plainly that
  canon carries the word unnamed at +0x20. The comment's value claim also checks out
  exactly: the 75 field8=1 names are precisely Attack*/AttackSpin* (all variants),
  BlockHit, Recoil, JamA–JamK, Stagger, Death.

## Item 2 — G300:10 vtable slots: PASS

- My binary reads: 0x010ccf7c = 0, 0x010ccf8c = 0, 0x010ccfac = 0 (all `.data` BSS
  zero-fill, confirmed by my own section arithmetic), 0x00e86ec8 = **0x00a649d0**
  (`.rdata`). The port's `AABB_TREE_MANAGER_VTABLE_SLOTS` in fo3_physics equals
  exactly [(0x010ccf7c, 0), (0x010ccf8c, 0), (0x010ccfac, 0), (0x00e86ec8, 0x00a649d0)].
- The deleting-destructor part remains held-named: the constant's doc comment states
  the vtable addresses the deleting destructors write at runtime (code immediates)
  are not transcribed. The row is therefore PASS-as-partial, not full.

## Item 3 — Corrected census 3,494 / S025:816 / TOI provenance: PASS

- Arithmetic re-derived by me from the draft STATUS's own per-category breakdown:
  the draft's components sum to exactly 3,313; minus 4 phantom G300:10 elements and
  minus 1 S025:816 overcount = **3,308** honest pre-fix; 3,308 + 182 AnimData
  field8 values + 4 G300:10 slot values = **3,494** ✓, under the FIX lane's stated
  counting (one element = one array entry / record / enum value, with the 182 field8
  values counted as the additional transcribed elements they are).
- 0 differing: the two newly landed element groups are diffed 0 against the binary by
  my own code (Item 1, Item 2); the remaining 3,308 were element-diffed 0 by
  RA-DATALAYOUT-S3, and in my own clone all 27 DL-S3 census tests pass
  (gamebryo 12, physics 8, script 5, esm 1, ui 1 — run by me, see Item 4).
- S025:816 = **20 names**: the extractor's 9 shared parameter lists carry counts
  1+2+3+2+2+3+3+2+2 = 20, and the port's `ACTION_PARAMETER_LISTS` holds the same
  9 lists with the same 20 names. The draft's "21" was an overcount, now corrected.
- TOI provenance chain verified end-to-end: my binary read at 0xde6e60 gives bits
  **0x7f7fffee**; the fixed `extract_tables2.py` prints
  `bits=0x{struct.unpack_from('<I', raw)[0]:08x}` (true little-endian bits, was
  `raw.hex()` = byte-swapped 0xeeff7f7f) and the committed extract2_out.txt line reads
  `bits=0x7f7fffee`; `gen_port.py` now parses that bits field
  (`re.search(r"f32=.*bits=0x([0-9a-f]+)", tb)`) and emits
  `f32::from_bits(0x7f7fffee)` — no decimal literal remains in the generator for this
  value; the physics test `toi_default_scalar_matches_extractor` parses `bits=0x…`
  from the extractor output and compares `TOI_DEFAULT_SCALAR.to_bits()` to it.

## Item 4 — AnimData test covers all 9 fields / mutation: PASS

- By reading: `anim_records_match_extractor` (fo3_gamebryo_core/tests/dl_s3_census.rs)
  now asserts `fields.len() == 9` and `rec.field8 == fields[8]` for every record,
  plus `count == 182` — expectations come from the committed extractor output, not
  from the generated table.
- By my own mutation run (my local clone, flock + CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR under my scratch): flipping record 25 ("AttackLeft") field8 1→0
  makes the test fail with `assertion left == right failed: anim 25 field8,
  left: 0, right: 1`. After restoring, the full gamebryo census suite passes
  (12 passed, 0 failed) and the physics census suite passes (8 passed, 0 failed,
  including the new vtable-slots test and the bits-based TOI test); script census
  5 passed; fo3_esm and fo3_ui suites all green.

## Item 5 — Correction section and commit scope: PASS

- The Correction section appended to S2-DATALAYOUT-S3-DRAFT-STATUS.md states all
  five root causes accurately and preserves the original claims unedited above it:
  (1) AnimData record shape was wrong, 9th i32 dropped, root cause = the draft test
  compared only `fields[..7]`; (2) G300:10 was never generated and "all zero" was
  false (0xe86ec8 = 0x00a649d0, already visible in the draft's own extractor output);
  (3) census 3,313 → 3,308 → 3,494 with the −4 phantom / −1 overcount named;
  (4) G296:26 bits wording 0x7f7fffff → 0x7f7fffee (port value never changed);
  (5) TOI provenance (decimal literal in the generator + byte-swapped extractor bits).
  Each statement matches what my independent checks found.
- `git show --stat 76e2dfc`: exactly 7 files, all inside the fix scope —
  fo3_gamebryo_core canon_data_tables.rs + its census test, fo3_physics
  canon_data_tables.rs + its census test, tools-datalayout-s3/gen_port.py,
  extract_tables2.py, and extract2_out.txt (single changed line: the TOI bits).
  Nothing outside the scope was touched; the audited worktree is clean at 76e2dfc.

## Row-level summary after the fix (40 rows)

- **Fully transcribed, 0 diffs (25):** G011:439, G011:440, G011:441, G012:417,
  G012:418, G012:419, G018:194, G018:195, G024:234, G024:235, G024:236, G068:400,
  G070:44, G138:3, G346:397, G346:398, G348:361, G348:362, G348:363, S006:459,
  S007:674, S012:537, S019:428, S019:429, S024:441.
- **PASS-as-partial (9)** — landed elements all reproduced; held sub-elements
  verified genuinely unlandable (runtime/code-side only): G018:196 (runtime
  collection), G068:190 (class-name strings), G068:254 (15 named constants'
  layouts), G296:26 (hkpToiResources limit fields), G300:10 (deleting-destructor
  vtable addresses, code immediates), G347:391, G347:392 (initial-value manifests;
  .rsrc/.reloc entries recorded as raw bytes with no semantic claim), G348:360
  (runtime selection-mask fill), S025:816 (descriptor→list assignment, runtime
  initializer only).
- **PASS-as-held-named (6)** — no byte source exists in this build, reasons verified
  in RA-DATALAYOUT-S3: G068:74 (runtime sinf/cosf fill; constants extern-only),
  G111:71 and G353:79 (VAs land in .rsrc resource bytes), G352:309 (VAs in .reloc),
  G299:12 (type codes are code immediates; no VA), G301:6 (member of the runtime
  dispatcher object; no VA).

Scratch (audit script, clone, target dir) kept under
~/workspace/openfallout3/ra-datalayout-s3-2/. No code, ledger, or draft was modified.
