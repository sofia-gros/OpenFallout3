# S2-CK-S003-NEXT28 lane status (VM cargo check)

- Lane: S2-CK-S003-NEXT28 — VM `cargo check -p fo3_esm` for S003 slice NEXT28.
- Started: 2026-12-05 11:32 JST. Finished: 2026-12-05 ~11:34 JST.
- Target commit: 3fd6cc9ab494436c2697da66162992d470870479 (PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01)
- Implementation record: ~/workspace/openfallout3/S2-W3-S003-NEXT28-STATUS.md (commit 3fd6cc9, parent 6b0d64a, 1 file changed: crates/fo3_esm/src/tagged_holders.rs, +612; 9 rows: 004589f0, 00459f80, 0045a0f0, 0045a170, 0045a450, 0045a4d0, 0045a580, 0045ba50, 0045bd90)
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp options inline+quoted only.
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-next28/
- Method (proven route): PC `git archive` named commit 3fd6cc9 -> single tar -> scp that ONE file -> SHA-256 verify -> extract -> flock cargo check.
- Verdict: **PASS**

## Archive / transfer / extraction
- PC command: `git archive --format=tar -o A:\tmp\ck-next28.tar 3fd6cc9ab494436c2697da66162992d470870479` in A:\Project\openfo3-s2-w01 (named commit explicitly; PC HEAD at archive time was also 3fd6cc9ab494436c2697da66162992d470870479, verified via git rev-parse HEAD)
- Archive: A:\tmp\ck-next28.tar, 10,844,160 bytes
- PC SHA-256: ED767BD3F9B286DBB00544244A613CF35B0D7890A061CCE06E69502E2FC5AE08
- VM SHA-256: ed767bd3f9b286dbb00544244a613cf35b0d7890a061cce06e69502e2fc5ae08 — MATCH
- scp: single tar only, inline+quoted options, waited for full completion before extracting
- Extraction: Python tarfile next()+extractfile() per member with length checks (script in scratch/extract.py)
- Members: 470 (incl. directories); extracted files: 407 — matches NEXT27 tree file count (407); tagged_holders.rs = 2383 lines (1771 base + 612 added, matches implementation record)

## Command run (VM, toolchain cargo/rustc 1.99.1 from /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin)
- `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-next28/target cargo check -p fo3_esm`
- Log: step2-scratch-ck-next28/check.log

## Result
- cargo check: **PASS, exit 0**, Finished in 19.65s
- Warnings: exactly the 2 pre-existing lib warnings from NEXT27 record:
  - unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32
  - unused mut in crates/fo3_esm/src/records/dial.rs:471
- No errors. No new warnings in tagged_holders.rs or elsewhere.

## Stages
- [x] Status file created
- [x] PC git archive of 3fd6cc9
- [x] scp tar to VM scratch, SHA-256 verify
- [x] Extract (407 files)
- [x] flock cargo check -p fo3_esm — PASS
- [x] Verdict recorded

## Notes
- No code or ledgers edited; no flips; local only, no pushes / no GitHub writes.
- No flagged-output stop occurred.
- This lane ran cargo check only, per brief (no cargo test).

## What is running
- Nothing — lane complete, PASS at commit 3fd6cc9ab494436c2697da66162992d470870479
