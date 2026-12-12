# S2-RA-NISKIN-FIX3 STATUS — scoped independent element re-audit of the 2 NISKIN FIX3 rows (VM lane, read-only)

Lane: S2-RA-NISKIN-FIX3. No builds, no tests, no code changes, NO flips
made in this lane — the coordinator applies flips from the certified
PASS list below.

OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and tests
on this project's own worktrees via the PC SSH helper, and reading this
project's own git/build/test output (standing instruction 2026-11-26;
direct order 2026-12-04 23:33). Local commits only — NO pushes, no
GitHub writes. (No tool result was flagged in this lane.)

## Evidence base

- Port code: PC worktree A:\Project\openfo3-s2-w29 @
  **2dbba22936865b2dea4bfab9652f830d7f16ca3a** (verified via SSH helper:
  `git rev-parse HEAD` = that commit, parent a84a604, tree clean).
  Full diff a84a604..2dbba22 pulled read-only into VM scratch
  ~/workspace/openfallout3/step2-scratch-ra-niskin-fix3/ (diff.txt) and
  both complete edited files at 2dbba22 audited there (geometry.rs
  1138 lines, skin_partition.rs 2003 lines, lib.rs NiBound definition).
  Diff is exactly: geometry.rs +3/−3 (one doc-comment correction + the
  single comparison operator), skin_partition.rs +9/−1 (one new doc
  comment + the f32 helper's final expression). Total +12/−4, matching
  the fix lane's record.
- Canon: ledger traces ledger-G067.tsv (0084b2b0) and ledger-G069.tsv
  (0084d5c0) in ~/workspace/openfallout3/audit/chunks/, plus the
  binary-proven corrections recorded in S2-RA-NISKIN-FIX2-STATUS.md
  (flag-22 callee @0x7ff810 = plain 4-float bound equality, SET on
  true; EqualBuffers = byte comparison, niskinpartition.cpp:750 +
  per-element body 783-818 read verbatim by that lane).
- Binary re-verification by THIS lane (VM copy
  playercam-work/Fallout3.exe, objdump):
  - Callee **0x7ff810** re-disassembled in full: four `flds`/`fucompp`
    pairs over center +0/+4/+8 and radius +0xc of the two bounds,
    each followed by `fnstsw %ax; test $0x44,%ah; jp return-0` — the
    parity test on the C3/C2 mask returns 0 on any inequality AND on
    unordered (NaN) results; falls through to `mov $0x1,%eax` only
    when all four comparisons are equal. Plain 4-float equality,
    exactly as the FIX2 record states.
  - Call site in 0084b2b0 re-disassembled (0x84b384-0x84b3aa): the
    previous-bound copy is pushed, `mov 0x20(%esi),%ecx` (world
    bound), `call 0x7ff810` at 0x84b38c; `test %al,%al; je 0x84b3a4`
    — FALSE jumps to `and $0xffbfffff` (CLEAR flag 22), TRUE falls
    through to `or $0x400000` (SET flag 22). Canon sets flag 22 on
    bound EQUALITY and clears it on difference. Confirmed.
- Build/test evidence: the fix lane's in-lane VM flock cargo check at
  2dbba22 is exit 0 on record (S2-W2-NISKIN-FIX3-STATUS.md; pre-check
  only), and S2-CK-NISKIN-FIX3's VM compile pre-check at the same HEAD
  is CHECK-PASS on record in STEP2-STATUS.md. No PC batch has run yet;
  every PASS below is flip-eligible pending the coordinator's PC
  batch at 2dbba22.
- Naming grep: `FUN_|DAT_|Cls_|GlobalObjectO2|GlobalObject` over the
  full fix diff: **ZERO** (grep exit 1, no matches).

## Verdict counts

- **PASS: 2**
- **MISMATCH: 0**
- **UNPROVEN: 0**
- Total audited: 2.

## Per-row verdicts

1. **0084b2b0 update_world_bound (geometry.rs) — PASS.**
   - Flag-22 element (the row's only remaining element after FIX2):
     FIXED. The port now reads `if world == previous { saved_flags
     |= 0x400000 } else { saved_flags &= !0x400000 }`
     (geometry.rs:914), the exact canon polarity re-verified from the
     binary by this lane (above). The doc comment was corrected to
     the same semantics and contains no decompiler identifiers.
   - Edge case −0.0: the binary's fucompp treats −0.0 == +0.0 as
     EQUAL (C3 set, no unordered/inequality bits) → callee returns 1
     → canon SETS. The port's comparison is NiBound's derived
     PartialEq (lib.rs:119, `#[derive(... PartialEq)]` over glam
     Vec3 center + f32 radius), whose component f32 equality also
     treats −0.0 == +0.0 as true → port SETS. MATCH.
   - Edge case NaN / unordered: any NaN component makes a fucompp
     comparison unordered → the `test $0x44,%ah; jp` path returns 0
     → canon CLEARS. In the port, a NaN component makes f32 equality
     false → `world == previous` is false → port CLEARS. MATCH.
   - All other elements are byte-identical to a84a604 (diff-verified:
     the only code change in the function is the one operator):
     (i) previous = entry copy of the current world bound with the
     binary-proven-exact default fallback, radius early-out, skin /
     non-skin update paths — individually PASS in the FIX2 re-audit;
     (ii) skin-branch radius × world-transform scale — binary
     re-verified in the FIX2 re-audit (0x84aaed). Nothing regressed.
2. **0084d5c0 partition_equals / buffers_equal_f32
   (skin_partition.rs) — PASS.**
   - Remaining element (the row's only one after FIX2): FIXED.
     `buffers_equal_f32` now compares the first `count` elements by
     bit pattern — `right[..count].iter().zip(left[..count].iter())
     .all(|(r, l)| r.to_bits() == l.to_bits())` — under the unchanged
     length guards (`len() >= count` on both sides, short-circuit
     before the slice indexing). Bit-pattern equality of f32 values
     is exactly byte equality of their 4-byte representations, which
     is canon's EqualBuffers comparison (u32 chunks + byte tail over
     count × sizeof(float), proven in the FIX2 record from the
     decomp body).
   - Edge case −0.0 vs +0.0: bit patterns differ (0x80000000 vs
     0x00000000) → port NOT equal; canon byte comparison NOT equal.
     MATCH (the old IEEE comparison said equal — that was the
     mismatch).
   - Edge case NaN: bit-identical NaN weights have identical
     to_bits() → port EQUAL; canon byte comparison EQUAL. MATCH
     (the old IEEE comparison said not equal — that was the
     mismatch). NaN values with differing payloads/sign differ in
     bits → both say NOT equal. MATCH.
   - Unchanged elements (diff-verified): the count == 0 early return
     (reads nothing → true, canon EqualBuffers with bytes == 0), the
     unconditional `unwrap()` dereference of both buffers (the
     adjudicated translation confirmed in FIX2), and the u16/u8
     helpers (integer equality IS byte equality) are all untouched.
     The rest of partition_equals was element-matched in the FIX2
     re-audit and is untouched by this diff.

## No-flipped-row-change confirmation

The fix record's claim is VERIFIED from the diff. The geometry.rs
hunk is confined to `update_world_bound` itself (row 0084b2b0, not
flipped) — no other function in the file changes. The
skin_partition.rs hunk is confined to the private helper
`buffers_equal_f32`; this lane's `git grep` at 2dbba22 confirms its
only call site is skin_partition.rs:299, inside `partition_equals`
(row 0084d5c0 itself, for the vertex-weights buffer). No flipped
row's behaviour changed; no seams were introduced.

## Exact flip scope (flip-eligible pending the coordinator's PC batch at w29 @ 2dbba22; VM check S2-CK-NISKIN-FIX3 already CHECK-PASS at that HEAD)

**2 rows**: 0084b2b0, 0084d5c0.

No totals in STEP2-STATUS.md were changed by this lane; only the
one-line summary entry was appended at the top of Per-file state.
