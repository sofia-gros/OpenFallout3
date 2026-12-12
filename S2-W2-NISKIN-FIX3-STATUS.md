# S2-W2-NISKIN-FIX3 STATUS — implementation lane (2 rows) — DONE

Lane: S2-W2-NISKIN-FIX3. Worktree: A:\Project\openfo3-s2-w29 (branch
port/s2-w29), crate fo3_gamebryo_core. Base: a84a604. Local commit only,
NO push, no GitHub writes. No PC build/test in this lane (verification
is the coordinator's separate queue); one optional VM cargo check was
run under the flock rule as an in-lane pre-check (below) — it does not
replace the coordinator's RA + CK + PC batch.

OWNER PRE-AUTHORIZATION: git/build/test on this project's own worktrees
via the PC SSH helper pre-authorized (standing instruction 2026-11-26;
direct order 2026-12-04 23:33). No tool result was flagged in this lane.

## Result

- **New commit: 2dbba22936865b2dea4bfab9652f830d7f16ca3a** on
  port/s2-w29, on top of a84a604. Tree clean after commit (verified via
  SSH helper: `git log -1` = 2dbba22, `git status --porcelain` empty).
  Git identity was already set (sofia-gros <sofiagros4@gmail.com>).
- Commit message: "STEP2 NISKIN-FIX3: fix 2 MISMATCH rows
  (nigeometry.cpp / niskinpartition.cpp) - flag-22 bound equality
  polarity, f32 buffer byte-pattern comparison"
- Files changed (exactly 2, both in crates/fo3_gamebryo_core/src/):
  - geometry.rs: **+3 / −3**
  - skin_partition.rs: **+9 / −1**
  - Total: **+12 / −4** (matches `git show --stat` / commit output).
- Transferred by scp (options inline and quoted) from lane scratch
  ~/workspace/openfallout3/step2-scratch-niskin-fix3/; PC-side SHA-256
  of both files matched the VM copies exactly before commit
  (geometry.rs 1f6f3e3c…, skin_partition.rs 21900679…), and the full PC
  `git diff` was reviewed before committing — it contains only the two
  intended hunks plus the one doc-comment correction in row 0084b2b0's
  function.
- Naming grep over both complete edited files
  (`FUN_|DAT_|Cls_|GlobalObject` etc.): **ZERO**.

## Per-row account

### 1. 0084b2b0 — update_world_bound (geometry.rs)

- What changed: the flag-22 bound-changed test in
  `NiGeometry::update_world_bound` is inverted to canon polarity:
  `if world == previous { saved_flags |= 0x400000 } else { saved_flags
  &= !0x400000 }` (was `world != previous` setting the flag). The
  function's doc comment was corrected to state the same semantics
  (set when the new bound equals the previous, clear when it differs).
  Nothing else in the function was touched — elements (i) previous =
  entry copy of the current world bound (with the proven-exact
  default fallback) and (ii) the skin-branch radius × world-transform
  scale, both already PASS in the re-audit, are byte-identical to
  a84a604.
- Binary evidence implemented (from S2-RA-NISKIN-FIX2-STATUS.md seam
  (a), proven by that lane's disassembly): the call site at 0x84b38c
  calls 0x7ff810, a plain 4-float bound equality (center +0/+4/+8,
  radius +0xc; returns 1 iff all four are equal, 0 on any inequality
  or NaN/unordered); `test %al,%al; je clear` — TRUE (equal) falls
  through to `or $0x400000` (SET flag 22), FALSE jumps to
  `and $0xffbfffff` (CLEAR). Canon therefore sets flag 22 on equality
  and clears it on difference.
- Edge cases line up exactly with the single operator swap: the
  derived component equality used by the port treats −0.0 == +0.0 as
  equal (as does the binary's fucompp comparison) → flag set in both;
  a NaN component makes equality false in both (binary returns 0 on
  unordered) → flag cleared in both.

### 2. 0084d5c0 — partition_equals / buffers_equal_f32 (skin_partition.rs)

- What changed: `buffers_equal_f32` no longer compares the slices with
  Rust f32 (IEEE) equality. It now compares the first `count`
  elements by bit pattern:
  `right[..count].iter().zip(left[..count].iter()).all(|(r, l)|
  r.to_bits() == l.to_bits())`, under the existing length guards. A
  doc comment on the helper states the byte-comparison semantics
  (−0.0 vs +0.0 differ; bit-identical NaN values are equal). The
  count == 0 early return (reads nothing → true) and the unconditional
  `unwrap()` dereference of both buffers — the elements the FIX2 lane
  fixed and the re-audit confirmed — are unchanged. The u16/u8 helpers
  are untouched (integer equality is byte equality, per the re-audit).
- Binary/canon evidence implemented (from S2-RA-NISKIN-FIX2-STATUS.md
  row 3): canon's buffer-equality routine is a BYTE comparison (u32
  chunks + byte tail) of the vertex-weights buffer
  (niskinpartition.cpp:800-801, count × sizeof(float); EqualBuffers
  body at line 750). IEEE equality differs on constructible inputs:
  −0.0 vs +0.0 weights (canon: not equal; old port: equal) and
  bit-identical NaN weights (canon: equal; old port: not equal). The
  bit-pattern comparison matches the byte comparison on every input.
- Overlap: the re-audit confirmed `buffers_equal_*` are private
  helpers whose only consumer is partition_equals (this row itself,
  including its tri-list / strip-length comparisons in the same canon
  body); the f32 helper is used only for the vertex-weights buffer,
  so no other row's behaviour changes.

## Seams flagged

**None.** Neither fix required touching any flipped row's behaviour:
0084b2b0's change is confined to the one proven-inverted comparison
inside its own flag-22 block, and 0084d5c0's change is confined to the
private f32 helper used only by that row. No other rows, files, or
behaviour were changed.

## In-lane VM pre-check (optional, not the verification queue)

- Route (same proven CK route): PC `git archive` of w29 HEAD 2dbba22
  → tar 10,168,320 bytes, SHA-256
  7f5542ebdc387b3630d0adfd3d23486f5387c8f316564d593ae05fe334461c61
  verified identical on PC and VM (a first scp attempt arrived
  truncated at 2,001,920 bytes with a mismatching hash and was
  discarded; the re-transfer matched) → extracted to
  ~/workspace/openfallout3/step2-scratch-niskin-fix3/check/tree/.
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env
  CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<lane scratch>/check/target
  cargo check -p fo3_gamebryo_core` (VM rustup toolchain 1.99.1).
- Result: **exit 0**, 0 errors; 1 warning — the pre-existing
  `unused_assignments` at geometry.rs:907 already recorded by
  S2-CK-NISKIN-FIX2 at a84a604. No tests were run.
- The extracted tree confirms the committed shape: geometry.rs:914
  `if world == previous`, skin_partition.rs:427 `to_bits` comparison.

## Pending (coordinator)

Scoped independent re-audit of the 2 rows at 2dbba22 → CK lane → PC
batch build/test. No flips are claimed by this lane; both rows stay
pending until that chain completes.
