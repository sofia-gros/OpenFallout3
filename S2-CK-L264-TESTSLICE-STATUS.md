# S2-CK-L264-TESTSLICE STATUS

- Started: 2026-12-05 22:45 JST
- Subject: commit bc76ca0c7f872de5dc10343f95e5d505e4fe7f31 on PC branch port/s2-w64 (worktree A:\Project\openfo3-s2-w64), base int6 @ acfd3e1
- File: crates/fo3_gamebryo_core/src/extra_data.rs (+122/-0, test-only append; blob bfb634c6... -> d24634ddf216b939395b845e15d690d357c6399a)
- Crate: fo3_gamebryo_core
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-l264/
- Stage: ARCHIVE EXPORTED from PC
  - PC ls-tree blob: d24634ddf216b939395b845e15d690d357c6399a (matches expected)
  - Archive SHA-256 (PC): 014E8D89F9DCA99D11FE654677C4701A47504C9074F7C60922CC02DA113F6E31
  - Archive length: 7754261 bytes
  - VM SHA-256: 014e8d89f9dca99d11fe654677c4701a47504c9074f7c60922cc02da113f6e31 (MATCHES PC)
  - Extraction: 460 files, per-member length checks all OK (bad_length=[])
  - Blob identity: extra_data.rs raw git-blob SHA-1 = d24634ddf216b939395b845e15d690d357c6399a — exact match to PC ls-tree, no CRLF normalization needed (no CRLF present), 520063 bytes
- Stage: DONE — VERDICT: PASS

## Check results
- Toolchain: cargo/rustc 1.99.1 (not on PATH; used ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin inside flock env, per protocol proven fix)
- Protocol command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-l264/target cargo check -p fo3_gamebryo_core`
  - EXIT=0, Finished in 21.96s. Log: step2-scratch-ck-l264/cargo-check.log
  - Genuine compile confirmed: `Checking fo3_gamebryo_core v0.1.0 (/home/hatch/workspace/openfallout3/step2-scratch-ck-l264/tree/crates/fo3_gamebryo_core)` plus full dependency compile/check chain from scratch (new target dir) — not a no-compile finish.
  - Warnings (none from extra_data.rs): fo3_esm unused import `Read` (records/image_space.rs:32), fo3_esm unused_mut (records/dial.rs:471), fo3_gamebryo_core unused_assignments (geometry.rs:1072). All pre-existing in kind, in other files.
- Supplementary (slice is a #[cfg(test)] module, which plain `cargo check` does not type-check): `cargo check -p fo3_gamebryo_core --tests` under same flock/target
  - EXIT=0, Finished in 3.92s, `Checking fo3_gamebryo_core` (lib test) present. Log: step2-scratch-ck-l264/cargo-check-tests.log
  - Additional warning only from reserved_noops.rs:41 (unpredictable_function_pointer_comparisons, pre-existing test code). NO warnings or errors from extra_data.rs in either run.
- Verdict: PASS — both the protocol check and the --tests check (which actually compiles the appended L264 test slice in extra_data.rs) exit 0.
