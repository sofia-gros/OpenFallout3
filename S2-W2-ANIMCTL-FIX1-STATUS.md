# S2-W2-ANIMCTL-FIX1 status — quadrature constants bit-exact fix (w21)

COMPLETE 2026-12-05 — local commit f5705c0 on top of 7df12b1, tree clean, no push.
Worktree A:\Project\openfo3-s2-w21, file crates/fo3_render/src/geom_morpher.rs only.
Diff is exactly 2 lines (the QUADRATURE_POINTS / QUADRATURE_WEIGHTS declarations);
nothing else changed. No builds/tests run in this lane (per assignment; the
pipeline's scoped VM re-audit of the constants -> VM cargo check -> PC batch follows).

## Literals written (explicit bit construction, f32::from_bits)

pub const QUADRATURE_POINTS: [f32; 5] = [f32::from_bits(0x3D4024C8), f32::from_bits(0x3E6C4DC0), f32::from_bits(0x3F000000), f32::from_bits(0x3F44EC90), f32::from_bits(0x3F73FDB3)];
pub const QUADRATURE_WEIGHTS: [f32; 5] = [f32::from_bits(0x3DF29CF6), f32::from_bits(0x3E750ED1), f32::from_bits(0x3E91A2B4), f32::from_bits(0x3E750ED1), f32::from_bits(0x3DF29CF6)];

The hex patterns are the verifier's itemized bit patterns from
S2-V-ANIMCTL-STATUS.md (Fallout3.exe VA 0x00F784D4 points / 0x00F784C0 weights).

## Bit-exactness argument

Form chosen: explicit bit construction (f32::from_bits) rather than
full-precision decimal literals. from_bits constructs the f32 with exactly
the given IEEE-754 bit pattern by definition, so exactness does not depend
on decimal-to-binary rounding of a long literal. Cross-checked locally:
decoding each pattern as f32 yields exactly the verifier's decimal values —
points [0.04691007733345032, 0.23076534271240234, 0.5, 0.7692346572875977,
0.9530898928642273], weights [0.1184634417295456, 0.23931433260440826,
0.2844444513320923, 0.23931433260440826, 0.1184634417295456].

Edit applied via ASCII-only PowerShell script staged at
A:\Project\openfo3-re\staging\fix-animctl-quad.ps1 (SHA-256 verified after
scp: 756a1fe9944b6b2c0ccc16bf1d966e905bf35b77c4ab543adca0f6467e92cd25);
the script required both original lines verbatim before replacing.
Next: S2-V-ANIMCTL re-run (re-audit scoped to the constants + full build/test).
