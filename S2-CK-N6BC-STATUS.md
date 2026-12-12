# S2-CK-N6BC STATUS — COMPLETE: PASS / PASS
Lane: bundled clean-check for N6-B (4ea0db8, port/s2-w109) and N6-C (414673f, port/s2-w110)
Started 2026-12-06 07:15 JST; builds run on VM under flock ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR per snapshot, rustc/cargo 1.99.1.
Scratch: ~/workspace/openfallout3/step2-scratch-ck-n6bc/ (logs n6b-*.log, n6c-*.log there)

## N6-B — VERDICT: PASS
- Commit: 4ea0db81237f8fb7d592e41b12661e3a60a50a28, branch port/s2-w109, PC A:\Project\openfo3-s2-w109
- HEAD verified == commit; tracked tree clean (git status --porcelain: only untracked ?? target-w109/)
- Archive: git archive --format=tar (uncompressed), 17551360 bytes
  - PC SHA-256: DC93B5A679A307954DEEC84EC82DF35073A25101EB1CC9091BC1441CDDE455B4
  - VM SHA-256: dc93b5a679a307954deec84ec82df35073a25101eb1cc9091bc1441cdde455b4 — MATCH
  - File count: PC git ls-tree -r = 476; VM extracted = 476 — MATCH
- Blobs (LF-normalized git hash-object of extracted == git ls-tree at commit):
  - tes_small_form_dtors.rs: 40f2a322cf3fedd671af2313af447bcb9f315627 — MATCH
  - lib.rs: daf270f502ed6d53185a7df787765fdbd4b762f8 — MATCH
- Stale-binary guard: all extracted mtimes reset to NOW before building
- cargo check -p fo3_gamebryo_core: exit 0. cargo check --tests: exit 0.
- Warnings in own files (tes_small_form_dtors.rs / lib.rs): ZERO in both forms
- Pre-existing warnings elsewhere (not failures): check: fo3_esm x2 (image_space.rs:32 unused import Read; dial.rs:471 unused mut), geometry.rs:1081 x1 (value assigned to `world` never read; brief listed :1072, observed :1081 in this snapshot). --tests adds: bs_simple_array_dtors.rs:1154/1158 x2, reserved_noops.rs:41 x1, stdcall_noops.rs:184-191,194 x9 (function-pointer comparison, --tests only, not in brief's known list but pre-existing and outside snapshot files)
- cargo test -p fo3_gamebryo_core: 878 passed / 0 failed — exact expected count MATCH (plus 0/0 doc-test line)

## N6-C — VERDICT: PASS
- Commit: 414673fb936541107e9db7deb8d9843f02879920, branch port/s2-w110, PC A:\Project\openfo3-s2-w110
- HEAD verified == commit; tracked tree clean (git status --porcelain: only untracked ?? target-w110/)
- Archive: git archive --format=tar (uncompressed), 17551360 bytes
  - PC SHA-256: 7B24BE9DD07A3192D7D3991929176F79920AAB74B17696C8CF7293C1871B5498
  - VM SHA-256: 7b24be9dd07a3192d7d3991929176f79920aab74b17696c8cf7293c1871b5498 — MATCH
  - File count: PC git ls-tree -r = 476; VM extracted = 476 — MATCH
- Blobs (LF-normalized):
  - misc_single_dtors.rs: c48282858ce5994662a8ddc25ae1bfd6fd884699 — MATCH
  - lib.rs: f868fc72ca6b20321169295fe825727ed018e439 — MATCH
- Stale-binary guard: all extracted mtimes reset to NOW before building
- cargo check: exit 0. cargo check --tests: exit 0.
- Warnings in own files (misc_single_dtors.rs / lib.rs): ZERO in both forms
- Pre-existing warnings elsewhere: identical set to N6-B (fo3_esm x2, geometry.rs:1081 x1; --tests adds bs_simple_array_dtors x2, reserved_noops x1, stdcall_noops x9)
- cargo test -p fo3_gamebryo_core: 881 passed / 0 failed — exact expected count MATCH (plus 0/0 doc-test line)
