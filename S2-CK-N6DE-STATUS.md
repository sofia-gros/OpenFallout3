# S2-CK-N6DE — Bundled clean-check (CK) for N6-D + N6-E

Started: 2026-12-06 07:27 JST (subagent)
Authorization: owner standing rule 2026-11-26 + order 2026-12-04 23:33 — git/build/test pre-authorized; continue on execution-risk flags, note here.
Execution-risk notes: none encountered.

## Verdicts
- **N6-D: PASS**
- **N6-E: PASS**

---

## N6-D — commit 34af909ffd29539f7a4c128b05f37fc1383c9dea (port/s2-w111, PC A:\Project\openfo3-s2-w111)

- PC HEAD: 34af909ffd29539f7a4c128b05f37fc1383c9dea — matches expected.
- Branch: port/s2-w111.
- Tracked-tree cleanliness: `git status --porcelain --untracked-files=no` = empty (clean). Full porcelain showed only untracked `target-w111/` and `target-w111b/`.
- git ls-tree -r HEAD count: 476 files. Extracted file count: 476 — match.
- Blob hashes (full, from PC `git ls-tree HEAD`):
  - crates/fo3_gamebryo_core/src/lib.rs = 726e9bb67435e5c30ac8d88bf27d6611456454db
  - crates/fo3_gamebryo_core/src/magic_dtors.rs = 3123b115c85fdc0cf639561b8eb10a8aab637709
  - NOTE on brief labels: the brief listed "module 726e9bb…, lib 3123b11…"; the actual ls-tree assignment is the reverse (lib.rs=726e9bb…, magic_dtors.rs=3123b11…). The hash SET matches exactly; only the brief's label assignment was swapped.
- Archive: `git archive --format=tar` (uncompressed) on PC to A:\tmp\ck-n6d.tar; scp to VM with inline quoted options.
  - Size: 17,551,360 bytes (PC == VM)
  - SHA-256 PC: 2BA8D8D2D653D0A833C222A7A28EE67BE3C906D595C863F1EC6B4AA96E3FCCE5
  - SHA-256 VM: 2ba8d8d2d653d0a833c222a7a28ee67be3c906d595c863f1ec6b4aa96e3fcce5 — MATCH
- Blob check (extracted files are CRLF; LF-normalized via `tr -d '\r' | git hash-object --stdin`, cross-checked with Python blob sha1):
  - magic_dtors.rs → 3123b115c85fdc0cf639561b8eb10a8aab637709 — MATCH ls-tree
  - lib.rs → 726e9bb67435e5c30ac8d88bf27d6611456454db — MATCH ls-tree
- Stale-binary guard: all extracted files' mtimes reset to NOW (`find -exec touch`) before building.
- VM build (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-n6de/target-n6d, rustup 1.99.1):
  - `cargo check -p fo3_gamebryo_core` exit 0
  - `cargo check --tests -p fo3_gamebryo_core` exit 0
  - Warnings in own files (magic_dtors.rs, lib.rs): ZERO in both runs.
  - Pre-existing warnings elsewhere (not failures): fo3_esm image_space.rs:32 unused import Read; fo3_esm dial.rs:471 unused mut; geometry.rs:1081 unused assignment (check and --tests); --tests only: bs_simple_array_dtors.rs:1154/1158 unused `header` ×2, reserved_noops.rs:41 ×1, stdcall_noops.rs function-pointer-comparison ×9 (184-191,194).
- Scoped test: `cargo test -p fo3_gamebryo_core` = **872 passed / 0 failed** (doc-tests 0/0), exit 0 — exact expected count.
- **N6-D Verdict: PASS**

## N6-E — commit fed70c0eb317712a25868279412894b6a52a28ab (port/s2-w113, PC A:\Project\openfo3-s2-w113)

- PC HEAD: fed70c0eb317712a25868279412894b6a52a28ab — matches expected.
- Branch: port/s2-w113.
- Tracked-tree cleanliness: `git status --porcelain --untracked-files=no` = empty (clean). Full porcelain showed only untracked `target-w113/`.
- git ls-tree -r HEAD count: 477 files. Extracted file count: 477 — match. (Tree includes tes_small_form_dtors.rs from N6-B base, per brief — not judged here.)
- Blob hashes (full, from PC `git ls-tree HEAD`):
  - crates/fo3_gamebryo_core/src/lib.rs = 2123ea64043e2ce268651639766b157bd0b0249c
  - crates/fo3_gamebryo_core/src/combat_package_dtors.rs = d429523e7e593bcb2273cf0c9ccff679d859e452
  - NOTE on brief labels: same swap as N6-D — brief listed "module 2123ea6…, lib d429523…"; actual is lib.rs=2123ea6…, combat_package_dtors.rs=d429523…. Hash SET matches exactly.
- Archive: `git archive --format=tar` on PC to A:\tmp\ck-n6e.tar; scp to VM with inline quoted options.
  - Size: 17,612,800 bytes (PC == VM)
  - SHA-256 PC: 56D595CF8BE2BC4480C4B677404B743F2271B2C01CE2A687C5C102E81D4F855A
  - SHA-256 VM: 56d595cf8be2bc4480c4b677404b743f2271b2c01ce2a687c5c102e81d4f855a — MATCH
- Blob check (LF-normalized, same method):
  - combat_package_dtors.rs → d429523e7e593bcb2273cf0c9ccff679d859e452 — MATCH ls-tree
  - lib.rs → 2123ea64043e2ce268651639766b157bd0b0249c — MATCH ls-tree
- Stale-binary guard: all extracted files' mtimes reset to NOW before building.
- VM build (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-n6de/target-n6e, rustup 1.99.1):
  - `cargo check -p fo3_gamebryo_core` exit 0
  - `cargo check --tests -p fo3_gamebryo_core` exit 0
  - Warnings in own files (combat_package_dtors.rs, lib.rs): ZERO in both runs.
  - Pre-existing warnings elsewhere (not failures): identical set to N6-D — fo3_esm ×2 (image_space.rs:32, dial.rs:471), geometry.rs:1081 ×1; --tests only: bs_simple_array_dtors.rs:1154/1158 ×2, reserved_noops.rs:41 ×1, stdcall_noops.rs function-pointer-comparison ×9.
- Scoped test: `cargo test -p fo3_gamebryo_core` = **902 passed / 0 failed** (doc-tests 0/0), exit 0 — exact expected count.
- **N6-E Verdict: PASS**

## Scratch / logs
- Lane scratch: ~/workspace/openfallout3/step2-scratch-ck-n6de/ (tars, extracted trees n6d/ n6e/, logs n6d-check.log, n6d-check-tests.log, n6d-test.log, n6e-check.log, n6e-check-tests.log, n6e-test.log, run scripts, private target dirs)
- No port code, ledgers, or STEP2-STATUS.md edited.
