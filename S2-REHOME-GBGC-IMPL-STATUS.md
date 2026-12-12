# S2-REHOME-GBGC-IMPL — STATUS

Lane: S2-REHOME-GBGC-IMPL (OpenFallout3 STEP 2) — RE-HOME of the flipped
G-B (36) + G-C (42) ledger-S001 slices onto the integration tree's
ExtraData model, per S2-REHOME-GBGC-ANALYSIS-STATUS.md (executed exactly;
line 685 type 43 ExtraTeleport ctor EXCLUDED — no new_for_type_43 created).
Base: A:\Project\openfo3-int6 @ 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51
Worktree: A:\Project\openfo3-s2-w34, branch port/s2-w34 (LOCAL clone of
int6 at the fixed commit; origin re-pointed to
https://github.com/sofia-gros/OpenFallout3.git; identity sofia-gros
<sofiagros4@gmail.com>). int6 itself untouched.
Scope: ONE file — crates/fo3_gamebryo_core/src/extra_data.rs.
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-gbgc-impl/
(gen.py / gen_tests.py generators + extra_data_new.rs, the exact file
committed).

## FLAGS
- **S4 (line 785, ExtraObject55 unit payload) — FLAGGED PROMINENTLY for RA
  re-confirmation:** implemented as class (a) per the analysis:
  `new_for_type_85()` constructs the unit variant ExtraObject55. Canon's
  TalkingActor ctor zeroes an actor field at +0xC; int6's unit struct
  stores nothing, so that one store is unmodelled. Within int6's closed
  surface no path reads a 0x55 payload dword (no projection arm; the
  typed getter returns the entry itself). The ctor's return (the entry,
  with correct type identity) is exact. RA MUST re-confirm the
  no-reader claim before the line-785 flip re-points.
- S3: int6's ExtraMultiBoundData (type 0x39) / DataValue62 (type 0x62)
  names NOT renamed — naming mismatch recorded as unobservable.
  new_for_type_57 delegates to ExtraMultiBoundData::new(0);
  new_for_type_98 to ExtraDataValue62::new(0).
- NOTE (owner pre-authorization): an exec result carrying this project's
  own git output was flagged by an execution-risk check; per the standing
  owner instruction (2026-11-26) and this lane's brief, noted here and
  CONTINUED.

## Worktree verification
- HEAD at clone = 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51, tree clean.
- extra_data.rs blob at HEAD = 56eb0039a483f922c869649ea708fe98fcb5e2b3 —
  EXACTLY the analysis's hash-proven identity. ✓ (PC working copy differs
  from the VM scratch copy only by CRLF checkout line endings.)

## Implementation (all in extra_data.rs, +926 / -0 at commit)
1. Seven new single-dword variants per the GA pattern (struct
   ExtraDataValue<HEX> { value: u32 } + ::new, enum arm, type_id arm,
   is_not_equal arm `a != b`, payload_dword_at arm at 0xC, typed
   get/get_mut getters, partial-model doc comment):
   0x09, 0x12, 0x2D, 0x3E, 0x5E, 0x60, 0x82.
2. 36 G-B wrappers on ExtraDataList with w27's names
   (entry_for_type_<T> ×12 delegating to get_by_type;
   remove_entry_for_type_<T> ×24 delegating to remove_by_type).
   get_by_type / remove_by_type / add bodies NOT modified.
3. 41 ExtraData::new_for_type_<T> ctors (22 no-arg + 19 one-arg) per the
   analysis Q2 tables; G-C2 carriage direct for u32/FormRef fields,
   `as i32` bit-reinterpretation for i32 fields; type 77 passes the
   auxiliary serialized-length field 0 (seam S6). NO new_for_type_43.
4. Test module gb_gc_rehome_tests with the 14 planned tests
   (ENTRY_TABLE 12, REMOVE_TABLE 24, NOARG_CTOR_TABLE 22,
   ARG_CTOR_TABLE 19 — 43 asserted absent from both ctor tables).
   Adaptations exactly as the analysis specifies: planting via the
   public `add`; the two flag-surgery tests via in-file test-module
   field access (entries.clear() / mark_type). w27 assertions kept;
   unit types 85/95 compared by type_id in the planted-entry test;
   payload reads use payload_dword_at where an arm exists and the
   typed field otherwise (types 4, 7, 8, 35, 47, 77, 89, 90, 110, 117,
   129 have no arm — no projection arms added for them, per plan).
   Duplicate test: type 45 appends on int6's add, so the first-added
   entry is the head-side one removed (survivor payload asserted) —
   the w27 chain-order expectation inverted accordingly, same canon
   contract (first match in list order).

## Test results (PC, windowless, private target A:\tmp\cargo-w34-gbgc,
CARGO_BUILD_JOBS=2, `cargo test -p fo3_gamebryo_core extra_data`)
- Baseline at unmodified 2a18c2c: **7 passed, 0 failed** (25 filtered out).
- Final: **21 passed, 0 failed** (25 filtered out) = baseline + 14 new
  gb_gc_rehome_tests, each verified by name in the run output.
- Two intermediate runs fixed lane-side test-helper issues only
  (missing typed-field readers for types 47/129; unit-type payload
  comparison) — no production-code changes after the first run.

## Commit
**788657548576c70451d1758ffe02f5c80d503638** on branch port/s2-w34
(parent 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51), LOCAL ONLY, no push,
tree clean after commit. One file changed:
crates/fo3_gamebryo_core/src/extra_data.rs (+926).
Pre-commit process check: running cargo/rustc on the PC belonged to
other lanes (fo3_esm / fo3_physics tests, INT-15 target dir) — NONE
against w34.
No ledger edits, no flips.

## Implemented rows (77; line 685 EXCLUDED)
- G-B (36): 272, 289, 323, 324, 325, 326, 327, 328, 329, 330, 331, 332,
  333, 334, 336, 338, 350, 437, 464, 465, 467, 469, 473, 477, 483, 485,
  486, 487, 490, 491, 494, 496, 497, 500, 504, 505.
- G-C (41): 215, 216, 218, 220, 222, 224, 226, 228, 229, 232, 672, 675,
  676, 687, 691, 692, 694, 696, 698, 721, 728, 731, 734, 735, 737, 739,
  740, 745, 747, 749, 750, 756, 761, 763, 765, 767, 769, 770, 771, 773,
  785.
- EXCLUDED: line 685 (type 43 ExtraTeleport ctor) — not implemented,
  its flip stays on the w27 basis, per the analysis.

## Next (not this lane)
Fresh RA (scope per analysis Q3, incl. S4 re-confirmation) → CK →
re-point batch for the 77 rows onto commit 7886575.
