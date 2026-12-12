# S2-CK-REHOME-SL7 — STATUS / DELIVERABLE

Lane: S2-CK-REHOME-SL7 (VM-side cargo-check lane, OpenFallout3 STEP 2, read-only; NO code changes, NO flips)
Started: 2026-12-05 18:14 JST — Completed: 2026-12-05 18:17 JST
Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl7/
Target: REHOME-SL7-IMPL @ d695f6e82b77fe5b42ea5f86eef7b929ff059aef (w42, branch port/s2-w42)
Record under check: ~/workspace/openfallout3/S2-REHOME-SL7-STATUS.md

## Verdict: PASS

cargo check -p fo3_gamebryo_core on the VM at the exact commit: **exit 0**, 3 substantive warnings total (2 in fo3_esm, 1 in fo3_gamebryo_core/src/geometry.rs), **0 warnings in the changed files**.

## Stage log
- [x] Stage 0: early status written.
- [x] Stage 1: PC HEAD / diff verification — PASS
- [x] Stage 2: archive transfer + SHA-256 + extraction — PASS
- [x] Stage 3: blob identity — PASS
- [x] Stage 4: cargo check — PASS (exit 0)
- [x] Stage 5: final verdict — PASS

## Evidence chain

### 1. PC HEAD and diff stat (A:\Project\openfo3-s2-w42, via ssh-pc.sh, windowless)
- `git rev-parse HEAD` = d695f6e82b77fe5b42ea5f86eef7b929ff059aef ✓ (exact target)
- Branch = port/s2-w42 ✓; `git status --porcelain` empty (clean) ✓
- `git show --stat HEAD`: exactly 2 files changed, 467 insertions(+), 0 deletions:
  - crates/fo3_gamebryo_core/src/flag_predicates.rs | 466 +
  - crates/fo3_gamebryo_core/src/lib.rs | 1 +
  Matches the claimed diff exactly; no other file.
- `git ls-tree HEAD`:
  - flag_predicates.rs blob 940629c28e99821b1e69c6a070a61cd79021fe31
  - lib.rs blob 65f450e62490997bcd48874f82d0dba58b91841d

### 2. Transfer (git archive -o FILE form, single tar, scp inline+quoted)
- PC: `git archive -o A:\tmp\ck-sl7.tar HEAD`; certutil SHA-256 = 9e338d12d87a6e3853b73acb2c25683e87e90d82553d2dde0b8eaff7132b3a42; size 15,319,040 bytes.
- scp (all options inline and quoted, no variable expansion) completed exit 0; waited for transfer completion before extracting.
- VM: sha256sum = 9e338d12d87a6e3853b73acb2c25683e87e90d82553d2dde0b8eaff7132b3a42 ✓ identical PC↔VM; size 15,319,040 ✓.
- Extraction: proven route (python tarfile.next() + extractfile(), 64 KiB chunked reads, per-member length check) — 455 files extracted, 0 length mismatches. flag_predicates.rs = 466 lines ✓.
- Scratch artifacts: ck-sl7.tar, extract.py, tree/, cargo-check.log, target/ under ~/workspace/openfallout3/step2-scratch-ck-rehome-sl7/ (never /tmp).

### 3. Blob identity (LF-normalized, git blob SHA-1 = sha1("blob <len>\0"+content))
- flag_predicates.rs: archive form is CRLF (17,530 bytes, 466 CRLF pairs, SHA-256 f2228d2555261b982dac8e7cea41a249a8adb997293675c78614d929b3cea729 — the RA/CRLF hash noted in the IMPL record). LF-normalized: 17,064 bytes, blob SHA-1 = **940629c28e99821b1e69c6a070a61cd79021fe31** ✓ == expected w27 @ dde9279 blob and == commit ls-tree blob.
- lib.rs: LF-normalized (8,094 bytes) blob SHA-1 = **65f450e62490997bcd48874f82d0dba58b91841d** ✓ == commit ls-tree blob.

### 4. cargo check (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock cargo check -p fo3_gamebryo_core`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-rehome-sl7/target, toolchain cargo/rustc 1.99.1 (rustup toolchain dir bin on PATH).
- **Exit code: 0** — Finished dev profile in 24.15s. Log: step2-scratch-ck-rehome-sl7/cargo-check.log
- Warnings: 5 `^warning` lines total = 3 substantive warnings + 2 crate summary lines:
  - fo3_esm: unused import `Read` (records/image_space.rs:32); variable does not need to be mutable (records/dial.rs:471) — summary: fo3_esm generated 2 warnings.
  - fo3_gamebryo_core: value assigned to `world` is never read (src/geometry.rs:907) — summary: fo3_gamebryo_core generated 1 warning.
  - **Warnings in changed files (flag_predicates.rs, lib.rs): 0** ✓. All warnings are pre-existing, in untouched files.

## Flags / deviations
- No PC failures (both SSH calls and the scp succeeded first try; Improvement #26 not triggered).
- No execution-risk flags encountered by this lane.
- No code changes, no ledger edits, no flips, no pushes — read-only check lane as briefed.
