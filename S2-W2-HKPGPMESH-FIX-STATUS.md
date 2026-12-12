# S2-W2-HKPGPMESH-FIX lane status — FINAL

## Result
- Row fixed: **00e13660** (`query_closest_result` in
  crates/fo3_physics/src/geometry_mesh.rs) — the single MISMATCH from
  S2-RA-HKPGPMESH-IMPL-STATUS.md.
- Base commit (verified on PC before any work, clean tree):
  **3fd33d5c99dac3281238f2c56f48033001aaaab8** on branch port/s2-w24,
  worktree A:\Project\openfo3-s2-w24.
- New commit (local only, no push):
  **b0fef439ee2a6f14a45b01c7e382c06c369f53b8**
  "fix(fo3_physics): query_closest_result outputs direction vector (row 00e13660)".
  Tree clean after commit (`git status --porcelain` empty).

## The exact change (diff: 1 file, 2 insertions, 2 deletions)
In `query_closest_result` only:
- Code: `*out = local.point;` → `*out = local.direction;`
  Canon copies the result's first vector (offset 0 = m_dir, the
  direction) to the output; the port had written the point
  (m_kPoint, offset 0x30). Fraction (hit_fraction) and flag
  (hit_flags) elements were already correct and are unchanged.
- Doc comment of the same function: "the output vector receives the
  result's point" → "the output vector receives the result's
  direction" (wording only, describing the same correction).

## Flipped-row safety — VERIFIED
Full PC `git diff` (unstaged and staged) inspected before commit: the
diff touches only the doc line and the one assignment line inside
`query_closest_result`. No other row's code, no shared helper, and no
other file is altered; the 32 rows flipped at the base HEAD are
unaffected.

## Hash verification
- Base file pulled from PC: SHA-256
  4507f37e34dbec49e7302b60d4b5a549d9db5ddf36528ec62001c328711003c2
  (matches the hash recorded by the impl lane for the committed file).
- Edited file SHA-256 (VM and PC worktree, identical):
  b69912aa7ff0774c75f04db282935f6e3ff336e594e3cc186a79e5b49630cc40.
- Committed blob SHA-256 (binary-safe `git show HEAD:...` extraction
  on PC, certutil): b69912aa…cc40 — matches the staged file exactly.
  (An earlier PowerShell `>` extraction differed only because
  PowerShell re-encodes redirected text; the cmd extraction is the
  valid check.)

## VM pre-check
- `cargo check -p fo3_physics` **PASSED**, zero errors (finished in
  42.90s under the flock rule: `flock -w 1800
  ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private target
  dir under the lane scratch).
- Repo obtained by hash-verified git archive of the base commit:
  PC-side and VM-side archive SHA-256 both
  91f70d48458fe1c690c5829a88628eb2001639c4238256b400cd3737cbf31e4b,
  with the edited geometry_mesh.rs substituted before the check.
- No PC build/test (per brief).

## Naming
Grep over the edited file: 0 hits for FUN_ / DAT_ / Cls_ /
GlobalObjectO2.

## Scratch
~/workspace/openfallout3/step2-scratch-hkpgpmesh-fix/ (pulled file,
archive, extracted repo, target dir, helper .ps1 scripts alongside in
~/workspace/openfallout3/). Nothing written to /tmp on the VM; PC-side
helper scripts and temp files are under A:\tmp only.
