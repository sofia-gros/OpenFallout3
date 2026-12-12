# S2-V-BSEXTRADATA STATUS

Lane: S2-V-BSEXTRADATA (verification, STEP 2 Step C). State: **DONE
2026-12-05 — NOT flipped.** Worktree A:\Project\openfo3-s2-w15 @ stacked
HEAD 1f3aced (BSEXTRADATA-2) on 525ac36 (FIX1) on e941952 (impl),
verified by git log on the PC; the audited extra_data.rs is
SHA-256-identical to the PC file (b79e2d78…). Disk before build:
A: 114.6 GB / C: 32.65 GB free (floor 30 GB each, OK).

## Independent re-audit (element level, vs ledger-S001 traces + decomp
## f3blk_00400000_o2.cpp + Fallout3.exe as arbiter)

PASS parts:
- Core list bodies (17): clear / add (prepend set
  0x0C/0x0D/0x0E/0x15/0x2B + presence bit) / remove-by-type (unconditional
  MarkType false) / get-by-type (presence gate + cache + scan) / count /
  find-previous / differs-from (0x0D/0x21 force-diff, 0x24/0x4A skip) /
  compare-list (3-pass) / ownership scan (0040bfc0 quirk exact) /
  save-allowed (0040c080 sets exact, 0x16 gated) all element-match the
  traces. is_copyable (0040a620) **binary-verified by the verifier**:
  the decomp's simplified 1/2/4 reconstruction is lossy — the real
  jump table at 0x40a620 returns false exactly for
  {1,2,4,12,15,16,17,21,41,52,64,75,82,84,85,88} and true for null,
  identical to the port.
- Generated per-type classes: spot-check 6/6 (Ownership 0x21, Global
  0x22, Count 0x24, PackageStartLocation 0x18 incl. 0x14-byte memcmp
  comparator, Package 0x19 ctor field order, LastFinishedSequence 0x41
  string compare) match their canon layout/ctor rows.
- FIX1 constants exact: SHARED_FLOAT_DEFAULT = -1.0;
  LOCK_LEVEL_LIMITS = [0, 25, 50, 75, 100]; lock_level_category takes
  no thresholds parameter (grep confirms none remains).
- BSEXTRADATA-2 comparators: spot-check 4/4 (CellMusicType 0x07 i32,
  Charge 0x28 f32, Poison 0x3F handle with no base call, LitWaterRefs
  0x85 count + every-other-ref-present iteration) match canon traces.
  Type-byte extractions **independently re-verified from the binary
  for 2 classes**: Charge — ctor at 0x41d513 writes `movb $0x28,0x4`
  beside the float store at +0x0C, vtable slot 1 = comparator
  0x41d520 (unique .rdata occurrence); CellMusicType — ctor at
  0x409196 writes type byte 0x07 and installs vtable 0xdb5778 whose
  slot 1 is comparator 0x4091f0. Both match the lane's values.
- Setter/accessor rows: spot-check 5/5 (ownership 0040ff30, count
  00410170 0/1-removes, charge 0040b330, poison 0040b3d0 create-even-
  null, music-type 00411170 0-removes) match ledger traces.
- TESFile chunk load: 43 chunk-tag arms counted (matches the lane's
  43-of-61 claim); spot-check XLOC ✓ (0x14-byte LockData read,
  Swap() swaps only the m_iKey word at +4 — port swaps its word-1
  field, positionally the same — then the flag byte at +8 gets bit 0
  via the 0041cd30 body), XSED ✓ (4-byte int form vs 1-byte form),
  XRDO ✓ (four-word swap), XPSL ✓ (first four words swap, heading
  unswapped).
- Scope honesty: the 5 save-stream bodies (00412920/00414660/
  00415080/00417a10/00419d30), owner resolution 00415ff0 and the 18
  unimplemented chunk cases are NOT claimed anywhere in the code
  (they fall through / are absent); lane gap lists stand.
- Naming: zero decompiler identifiers (FUN_/DAT_/Cls_) in the full
  stacked diff (extra_data.rs + Cargo.toml + lib.rs), comments incl.

Element mismatches found (rows stay 中身が違う / 未実装):
1. **Save-size walk (004125c0)**: canon case **0x2A** (ExtraLock;
   load switch confirms 0x2a = REFR_LOCK) adds 6 when flags&0x1000.
   The port attaches that arm to `ExtraIntValue2F` (type **0x2F**,
   which canon puts in the size+=0 group) and has no ExtraLock arm:
   lock entries undercount by 7 with the flag set, 0x2F entries
   overcount by 7.
2. **Enum comparator dispatch, ExtraLock**: canon comparator
   0041ce80 compares field_08, field_04, **lock_level_category of
   the key word**, field_0c, field_10. The port's enum arm uses
   derived full equality (raw key compare). The categorized body
   exists (`LockData::is_not_equal_categorized`) but
   differs_from/compare_list never call it.
3. **Enum comparator, ExtraScript**: canon 0041d5a0 compares only
   the script field; the port's full-payload compare also compares
   script_data.
4. **remove_all_copyable (0040a6b0)**: the binary body contains no
   presence-bit (MarkType) call — canon leaves the bits set; the
   port clears the bit for every removed type, so has_type()
   diverges after the call. (Same pattern, lower confidence, in
   remove_non_persistent_cell_data: canon unlinks + deletes with no
   MarkType in trace/decomp; the port clears bits.)
5. **TESFile XHLT (0x544c4858)**: canon reads an **int** and calls
   the 0x25 setter with `(float)iValue` (int→float conversion);
   the port reads the chunk bytes as float bits.
6. **TESFile XESP swap**: canon EnableParentData::Swap swaps only
   m_iRef (decomp struct, f3blk line ~34445); the port swaps both
   words on a byte-swapped file. (The lane had flagged this as an
   unproven assumption; the verifier's decomp check disproves it.)

Disclosed modelled items accepted as-is (not mismatches): Action
ctor default action byte 1 vs port struct default 0 (lane-flagged),
Teleport derived compare including the port's serialized_len field,
remove_entry duplicate-type quirk, ImpactSwap/RagDollData deep
comparisons modelled by handle, PackageStartLocation ctor's
cell-or-worldspace selection living with the caller.

## Scoped build+test (PC, windowless, CARGO_TARGET_DIR=A:\tmp\s2t-w15,
## CARGO_BUILD_JOBS=6, cargo via C:\Users\metal\.cargo\bin\cargo.exe)

- cargo check -p fo3_gamebryo_core: **FAIL (exit 101), 3 errors**:
  2× E0433 `cannot find form_runtime in fo3_esm` — the predicted
  **integration-dependency block** (fo3_esm::form_runtime lands from
  w14 at integration; not a defect of this lane's code), plus
  1× **E0277 at extra_data.rs:165** — `[Option<usize>; 141]: Default`
  is not satisfied for the derived `Default` on ExtraDataList's
  `cache: [Option<usize>; 0x8D]` field. E0277 is a real defect in
  this lane's own code, independent of the integration dependency.
- cargo test -p fo3_gamebryo_core: **FAIL (exit 101)**, same 3
  compile errors; 0 tests ran.

## Verdict

**NOT flipped.** Re-audit: 6 named element mismatches above (fix
lane scope: save-size 0x2A arm, Lock/Script enum comparator arms,
remove-all presence bits, XHLT int read, XESP single-word swap).
Build: blocked by the w14 form_runtime integration dependency AND
by the E0277 Default defect (one fix: manual Default impl or a
different cache representation). After a fix lane lands both, this
lane re-runs check+test and the comparator/save-size elements only.
S2-V-BSEXTRADATA done; verification slot released.
