# S2-V-ANIMCTL status — verification of S2-W2-ANIMCTL (w21, commit 7df12b1)

Verdict 2026-12-05: **NOT flipped.** Independent re-audit PASS on both
divergent rows and on all spot-checked rows, and scoped build/test PASS,
BUT the quadrature constants are not bit-exact against the binary
(1 named mismatch, below). Rows stay 関数あるが中身が違う / 関数がない未実装
pending a constants fix lane + S2-V-ANIMCTL re-run (re-audit scoped to
the constants + full build/test).

Scope per the implementation lane's own status file
(S2-W2-ANIMCTL-STATUS.md), confirmed against FUNCTION-INVENTORY-BY-FILE
and f3_decomp/build/units.json: nigeommorphercontroller.cpp 36 rows
(1 divergent + 35 missing) and nicontrollermanager.cpp 36 rows in scope
(1 divergent + 35 missing; the file's 3 modernization rows untouched).
Ledger for both files: audit/chunks/ledger-G061.tsv. Crate: fo3_render
(new geom_morpher.rs + controller_manager.rs, lib.rs registration).
Commit verified on PC: 7df12b1 on top of 2413b32, tree clean, 3 files
+2880. No brief/canon conflict found (the lane status names no ledger
IDs; G061 is the ledger containing both canon files).

## Re-audit (element level, vs ledger-G061 traces + f3_decomp bodies)

- Divergent 008b4a10 UpdateMorphWeights — PASS element-exact: loop 1
  forces fraction 1.0 (relative target 0, no region data) / 0.0 (region
  data) without consulting the interpolator; otherwise a missing or
  failed interpolator update (at the controller's scaled time) skips
  the target leaving its stored weight unchanged; stored weight written
  back only on success. Vertices zeroed before blending iff no region
  data. Blend gate fraction >= +0.001 or <= -0.001 (see constants:
  epsilon pair bit-exact). Dirty flag 1 set only when something blended
  AND the target is visible.
- Divergent 008a8770 NiControllerManager::Update — PASS element-exact:
  whole loop gated on object-flag bit 3; each playing sequence updated
  with (frame time, true); a sequence inactive afterwards is removed
  by moving the last playing entry into its slot and stepping the
  index back (port's pop + reprocess-at-same-index, with the i==0
  continue, is the exact unsigned `--i`/`++i` behaviour, incl. the
  single-element and last-element edges).
- Spot checks (12 rows, all PASS): morpher — GetTargetIndex by handle
  (008b4dd0, first handle-equal match else u16::MAX; port compares the
  modelled fixed-string names), GetTargetIndex by C string (008b4ed0,
  null -> u16::MAX at once, case-insensitive match), GetMorphVertices
  (008b5000, cached array else build with flags & 1 and & 0xf000),
  controller IsEqual (008b4d00, base check, morph-data equality, per-item
  interpolator presence-XOR / equality / weight equality),
  IsColorConstant (008b73b0, key data present -> false, else value ==
  default), color key count/type/size (008c27c0/008c27d0/008b73a0 family,
  no key data -> 0 / NoInterp / 0, else the stored fields);
  manager — AttachSeqToOwner (008a9420, already-owned -> false, palette
  source copy when target-data flag clear, bind-failure owner rollback,
  non-empty name set, ref-counted array add, object-map SetAt),
  GetTempBlendSequence (008a94d0, first inactive set entry recycled with
  item release, else fresh "__TempBlendSequence__" with the source's
  controlled-block count and creation argument 12, owner adoption,
  accumulation-root default, stream-name registration in array + map),
  FindItemByBindingId (008a89a0, per-item inc/dec ref protocol, flag
  gate, binding id 0 never matches), runtime function-table init
  (008a77e0, already-initialized -> 0, else five pointers + record-size
  byte 0x10 + setup call (1, 5) -> 1), transition helper (008a87d0,
  source inactive or dest active -> false, else Deactivate(time, 0) then
  StartSequence(arg0, arg1, duration, time, arg2, 0)), control-point
  hash lookup (00838f30, key 0 never matches, bucket key % hash size,
  chain walk on key equality).
- Naming: clean — zero FUN_/DAT_/Cls_/GlobalObjectO2/param_/address-form
  tokens in the full diff (grep over both new files).

## Constants verified against the binary by the verifier

Read from Fallout3.exe 1.7.0.3 on the PC (A:\Project\openfo3-re\bin\
Fallout3.exe, byte-identical hits in the Steam GOTY copy):

- Morph epsilon pair — BIT-EXACT PASS. UpdateMorphWeights' own code
  (0x008b4a10) references +0.0010000000474974513 at VA 0x00DB7DF0 and
  -0.0010000000474974513 at VA 0x00E01A68; the port's 0.001 / -0.001
  f32 literals parse to exactly those bits.
- Quadrature tables — MISMATCH. The integrate function's own code
  (0x008b8780, ledger 008b8780) references VA 0x00F784C0 (weights) and
  VA 0x00F784D4 (points), holding f32:
  points  [0.04691007733345032 (0x3D4024C8), 0.23076534271240234
          (0x3E6C4DC0), 0.5 (0x3F000000), 0.7692346572875977
          (0x3F44EC90), 0.9530898928642273 (0x3F73FDB3)]
  weights [0.1184634417295456 (0x3DF29CF6), 0.23931433260440826
          (0x3E750ED1), 0.2844444513320923 (0x3E91A2B4),
          0.23931433260440826 (0x3E750ED1), 0.1184634417295456
          (0x3DF29CF6)]
  (a second identical table copy sits at VA 0x00F78AB4.)
  The port's literals in geom_morpher.rs (QUADRATURE_POINTS /
  QUADRATURE_WEIGHTS) are the same values rounded to ~7 decimal digits
  and parse to DIFFERENT f32 bits: points +1 ulp, -3 ulp, exact, +1 ulp,
  exact; weights -6, -2, +2, -2, -6 ulp. The lane's status claim
  "constants read from the binary" is therefore true only at decimal
  precision, not at the bit level the 100% rule requires for
  game-visible numerics. Fix: write the exact f32 values above (or the
  from_bits forms) in geom_morpher.rs; no other change needed.

## Unproven / modelled items (lane-disclosed, NOT claimed as proven)

Default color value (modelled 0,0,0,0), key-time-range sentinels
(modelled +/-f32::MAX), morph setter forced time (modelled 0.0),
palette ctor argument split (scene, hash size), interpolator-internal
Update/key-range bodies (trait seam; concrete interpolators belong to
the interpolator canon files), bounding-sphere algorithm body (bound
canon file), vertex stream build body (geometry data canon file),
temp blend sequence blend body (sequence canon file). These stay
disclosed seams, exactly as the lane's status file states them.

## Scoped build+test (PC, windowless)

Disk before build: A: 108.52 GB / C: 32.65 GB free (floor 30 GB each,
OK). CARGO_TARGET_DIR=A:\tmp\s2t-w21 (private), CARGO_BUILD_JOBS=6,
cargo = C:\Users\metal\.cargo\bin\cargo.exe, worktree
A:\Project\openfo3-s2-w21 @ 7df12b1.
- cargo check -p fo3_render: exit 0.
- cargo test -p fo3_render: exit 0 — 42 passed / 0 failed / 1 ignored
  (41 unit + 1 integration; 1 ignored in the remaining suite).

## Records

Rows NOT flipped (72 rows stay at their audit classifications) pending
the quadrature-constants fix + re-run. S2-V-ANIMCTL done; slot released.
