# S2-RA-ANIMCTL-R status — scoped VM re-audit of ANIMCTL-FIX1 (w21, commit f5705c0)

Verdict 2026-12-05: **PASS** (scoped to the quadrature constants only;
everything else in ANIMCTL already PASSed in S2-V-ANIMCTL, with scoped
build/test 42 passed / 0 failed / 1 ignored on record there — no builds
run in this lane, per the new protocol).

## Fix diff scope

PC read-only check, worktree A:\Project\openfo3-s2-w21: HEAD f5705c0 on
top of 7df12b1, tree clean. `git show f5705c0` = exactly 1 file,
crates/fo3_render/src/geom_morpher.rs, 2 insertions / 2 deletions — the
QUADRATURE_POINTS and QUADRATURE_WEIGHTS declaration lines only. Nothing
else touched.

## Constants — independently re-read from the binary

Re-decoded by this lane from the local copy
~/workspace/openfallout3/playercam-work/Fallout3.exe (PE image base
0x400000; VA 0x00F784C0 → file offset 0xB766C0, VA 0x00F784D4 → 0xB766D4):

- VA 0x00F784C0 (weights): 0x3DF29CF6 (0.1184634417295456),
  0x3E750ED1 (0.23931433260440826), 0x3E91A2B4 (0.2844444513320923),
  0x3E750ED1, 0x3DF29CF6.
- VA 0x00F784D4 (points): 0x3D4024C8 (0.04691007733345032),
  0x3E6C4DC0 (0.23076534271240234), 0x3F000000 (0.5),
  0x3F44EC90 (0.7692346572875977), 0x3F73FDB3 (0.9530898928642273).
- Second copy at VA 0x00F78AB4 confirmed: weights then points, same
  10 bit patterns in the same order.

These match the verifier's itemized patterns in S2-V-ANIMCTL-STATUS.md
exactly, and match the fix commit's from_bits arguments exactly, with
no points/weights swap:
- QUADRATURE_POINTS = from_bits [0x3D4024C8, 0x3E6C4DC0, 0x3F000000,
  0x3F44EC90, 0x3F73FDB3] — all 5 bit-exact vs the binary points.
- QUADRATURE_WEIGHTS = from_bits [0x3DF29CF6, 0x3E750ED1, 0x3E91A2B4,
  0x3E750ED1, 0x3DF29CF6] — all 5 bit-exact vs the binary weights.
Decoding each from_bits value reproduces the verifier's decimal values
exactly (listed above). The previous rounded decimal literals are gone.

## Naming

Clean: the fix diff's added lines contain only QUADRATURE_POINTS /
QUADRATURE_WEIGHTS, f32::from_bits and hex patterns — zero FUN_/DAT_/
Cls_/GlobalObjectO2/param_/address-form tokens.

## Records

Scoped PASS. The ANIMCTL rows (nigeommorphercontroller.cpp 36 +
nicontrollermanager.cpp 36) are cleared on fidelity for the flip,
resting on this constants PASS plus S2-V-ANIMCTL's element re-audit
PASS and its on-record scoped build/test PASS (42/42). S2-RA-ANIMCTL-R
done.
