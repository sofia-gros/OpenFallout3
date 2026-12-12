# S2-CK-REHOME-SL9 — VM cargo check of REHOME-SL9

- Lane: S2-CK-REHOME-SL9 (VM-side, depth 2)
- Started: 2026-12-05 18:38 JST
- Scope: cargo check of commit e463b0b9d1ccf3b9479db0b1fd41c4dce25f52c2 (branch port/s2-w44 on PC, worktree A:\Project\openfo3-s2-w44) — verbatim tes_form.rs re-home.
- PASS criteria:
  - cargo check -p fo3_gamebryo_core exit 0
  - 0 warnings in changed files (tes_form.rs, lib.rs)
  - git blob SHA-1 of tes_form.rs matches impl record: ca418fb68aaaf72dc55855e0268eb0aef6a0d591 (lib.rs blob also to be recorded)
- Route: PC `git archive -o` FILE form → A:\tmp → scp single file (inline quoted options) → SHA-256 verify → tarfile.next()/extractfile() per-member length-checked extraction (manual ustar fallback) → flock cargo check.
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl9/ (never /tmp)
- Toolchain (VM): cargo 1.99.1 / rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin — verified.
- Baseline: status file created, toolchain verified. Archive/transfer not yet done.
- No code or ledger edits. Local only, no pushes.

## Log
- 18:38 JST: early status written; toolchain verified (cargo 1.99.1, rustc 1.99.1).
- PC archive: git archive -o A:\tmp\sl9-e463b0b.tar e463b0b exit 0, size 15370240, PC SHA-256 BB715202018B75679138BA621066F9763D9F1C9464B891337D280ED5C2BC3B0A
- PC blob check: tes_form.rs ca418fb68aaaf72dc55855e0268eb0aef6a0d591 (matches impl record), lib.rs 5a7f4530dc00abba35ae3cc7577e228d78893385; commit changes only those 2 files (+694 lines).
- scp transfer started, awaiting completion.
- Transfer 1 (default autocrlf archive): scp exit 0, size 15370240, VM SHA-256 bb715202018b75679138ba621066f9763d9f1c9464b891337d280ed5c2bc3b0a == PC. Extracted 520 members, 0 length errors, but files were CRLF (PC autocrlf on archive); LF-normalized blob hashes matched.
- Transfer 2 (authoritative, `git -c core.autocrlf=false archive -o A:\tmp\sl9b-e463b0b.tar`): PC SHA-256 00CF3B004B73E1ADD86CE85716CD1192A079BBCC29412642C094D3F4E0F92EFD, size 15134720; scp exit 0, VM SHA-256 00cf3b004b73e1add86ce85716cd1192a079bbcc29412642c094d3f4e0f92efd == PC. Extracted to tree-lf/: 520 members, 14746114 bytes, 0 errors.
- Blob verification on tree-lf/ (direct `git hash-object`): tes_form.rs ca418fb68aaaf72dc55855e0268eb0aef6a0d591 == impl record PASS; lib.rs 5a7f4530dc00abba35ae3cc7577e228d78893385 == PC ls-tree.
- Next: flock cargo check -p fo3_gamebryo_core on tree-lf/.

## Final verdict: PASS

- cargo check: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core` on tree-lf/ (exact LF blob content of e463b0b) — **exit 0**, 0 errors, finished in 24.00s. Log: step2-scratch-ck-rehome-sl9/cargo-check.log
- Warnings in changed files: **tes_form.rs = 0, crates/fo3_gamebryo_core/src/lib.rs = 0** — PASS.
- Warnings elsewhere (pre-existing, not in changed files, not blocking per criteria): 3 total — fo3_esm/src/records/image_space.rs:32 unused import `Read`; fo3_esm/src/records/dial.rs:471 unused mut; fo3_gamebryo_core/src/geometry.rs:907 unused assignment to `world`.
- Blob SHA-1 (direct git hash-object on extracted LF tree, matches PC ls-tree of e463b0b):
  - crates/fo3_gamebryo_core/src/tes_form.rs = ca418fb68aaaf72dc55855e0268eb0aef6a0d591 == impl record ca418fb68aaaf72dc55855e0268eb0aef6a0d591 — PASS
  - crates/fo3_gamebryo_core/src/lib.rs = 5a7f4530dc00abba35ae3cc7577e228d78893385
- Transfer integrity: archive sl9b SHA-256 VM == PC (00cf3b00…f92efd), size 15134720; extraction 520 members, 0 per-member length errors.
- Note: the first (default) PC archive carried CRLF due to PC core.autocrlf; it was superseded by the `-c core.autocrlf=false` archive above, whose extracted files hash directly to the commit blobs.
- No code or ledger edits; no pushes.
