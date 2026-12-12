# S2-CK-REHOME-SL8 — STATUS / DELIVERABLE

Lane: S2-CK-REHOME-SL8 (VM-side cargo-check lane, OpenFallout3 STEP 2, read-only; NO code changes, NO flips)
Started: 2026-12-05 18:29 JST — Completed: 2026-12-05 18:33 JST
Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl8/
Target: REHOME-SL8-IMPL @ 7df32b389023e05796d2fa32db8a1a6f8fa72e8c (w43, branch port/s2-w43)
Record under check: ~/workspace/openfallout3/S2-REHOME-SL8-STATUS.md

## Verdict: PASS

cargo check -p fo3_gamebryo_core on the VM at the exact commit: **exit 0**, 3 substantive warnings total (2 in fo3_esm, 1 in fo3_gamebryo_core/src/geometry.rs), **0 warnings in flag_predicates.rs**.

## Stage log
- [x] Stage 0: early status written.
- [x] Stage 1: PC HEAD / diff verification — PASS
- [x] Stage 2: archive transfer + SHA-256 + extraction — PASS
- [x] Stage 3: blob identity — PASS
- [x] Stage 4: cargo check — PASS (exit 0)
- [x] Stage 5: final verdict — PASS

## Evidence chain

### 1. PC HEAD and diff stat (A:\Project\openfo3-s2-w43, via ssh-pc.sh, windowless)
- `git rev-parse HEAD` = 7df32b389023e05796d2fa32db8a1a6f8fa72e8c ✓ (exact target)
- Branch = port/s2-w43 ✓; `git status --porcelain` empty (clean) ✓
- `git show --stat HEAD`: exactly 1 file changed, 380 insertions(+), 0 deletions:
  - crates/fo3_gamebryo_core/src/flag_predicates.rs | 380 +
  Matches the claimed diff exactly; no other file.
- `git ls-tree HEAD crates/fo3_gamebryo_core/src/flag_predicates.rs`: blob 5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08 ✓

### 2. Transfer (git archive -o FILE form, single tar, scp inline+quoted)
- PC: `git archive -o A:\tmp\ck-sl8.tar HEAD`; certutil SHA-256 = 79e1c4f131d21c5db942604983339f588560c30f822282cec8779e355f4aa5dc; size 15,360,000 bytes.
- scp (all options inline and quoted, no variable expansion) completed exit 0; waited for transfer completion before extracting.
- VM: sha256sum = 79e1c4f131d21c5db942604983339f588560c30f822282cec8779e355f4aa5dc ✓ identical PC↔VM; size 15,360,000 ✓.
- Extraction: proven route (python tarfile.next() + extractfile(), 64 KiB chunked reads, per-member length check) — 455 files extracted, 0 length mismatches.
- Scratch artifacts: ck-sl8.tar, extract.py, tree/, cargo-check.log, target/ under ~/workspace/openfallout3/step2-scratch-ck-rehome-sl8/ (never /tmp).

### 3. Blob identity (LF-normalized, git blob SHA-1 = sha1("blob <len>\0"+content))
- flag_predicates.rs: archive form is CRLF (33,868 bytes, 846 CRLF pairs, SHA-256 c57f354342e01495cea1e790f8aeed488b242282dd1bc8f4dd9ea380e7958b46 — the analysis/CRLF hash in the IMPL record). LF-normalized: 33,022 bytes, 846 lines, SHA-256 c4da2714a11f331950e09a8e72af50007779a2163fa8facba7bec52d4997d107 (== IMPL record LF form), blob SHA-1 = **5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08** ✓ == expected (w27 @ 5781ee3) and == commit ls-tree blob.

### 4. cargo check (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock cargo check -p fo3_gamebryo_core`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-rehome-sl8/target, toolchain cargo/rustc 1.99.1 (rustup toolchain dir bin on PATH).
- **Exit code: 0** — Finished dev profile in 28.63s. Log: step2-scratch-ck-rehome-sl8/cargo-check.log
- Warnings: 5 `^warning` lines total = 3 substantive warnings + 2 crate summary lines:
  - fo3_esm: unused import `Read` (crates/fo3_esm/src/records/image_space.rs:32); variable does not need to be mutable (crates/fo3_esm/src/records/dial.rs:471) — summary: fo3_esm generated 2 warnings.
  - fo3_gamebryo_core: value assigned to `world` is never read (crates/fo3_gamebryo_core/src/geometry.rs:907) — summary: fo3_gamebryo_core generated 1 warning.
  - **Warnings in flag_predicates.rs: 0** ✓ (no occurrence of flag_predicates in the log). All warnings are pre-existing, in untouched files; identical warning profile to CK-REHOME-SL7.

## Flags / deviations
- No PC failures (both SSH calls and the scp succeeded first try; Improvement #26 not triggered).
- No execution-risk flags encountered by this lane.
- No code changes, no ledger edits, no flips, no pushes — read-only check lane as briefed.
