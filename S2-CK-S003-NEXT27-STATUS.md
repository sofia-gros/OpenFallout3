# S2-CK-S003-NEXT27 lane status (VM cargo check)

- Lane: S2-CK-S003-NEXT27 — VM `cargo check -p fo3_esm` for S003 slice NEXT27.
- Started: 2026-12-05 11:18 JST. Finished: 2026-12-05 ~11:22 JST.
- Target commit: 6b0d64a334861782648036fd7aa4102465e2b92f (PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01)
- Implementation record: ~/workspace/openfallout3/S2-W3-S003-NEXT27-STATUS.md (commit 6b0d64a, 1 file changed: crates/fo3_esm/src/tagged_holders.rs, parent 125d77d)
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp options inline+quoted only.
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-next27/
- Method (proven route): PC `git archive` named commit 6b0d64a -> single tar -> scp that ONE file -> SHA-256 verify -> extract -> flock cargo check.
- Verdict: **PASS**

## Archive / transfer / extraction
- PC command: `git archive --format=tar -o A:\tmp\ck-next27.tar 6b0d64a334861782648036fd7aa4102465e2b92f` in A:\Project\openfo3-s2-w01 (named commit explicitly; PC HEAD at archive time was also 6b0d64a334861782648036fd7aa4102465e2b92f, verified via git rev-parse HEAD)
- Archive: A:\tmp\ck-next27.tar, 10,823,680 bytes
- PC SHA-256: bcc1b0138550dfab29b41dc10820c42b69e1adb1ffadf7f823e0558a20db49e8
- VM SHA-256: bcc1b0138550dfab29b41dc10820c42b69e1adb1ffadf7f823e0558a20db49e8 — MATCH
- scp: single tar only, inline+quoted options, waited for full completion before extracting
- Extraction: Python tarfile next()+extractfile() per member with length checks (script in scratch/extract.py)
- Members: 470 (incl. directories); extracted files: 407 — matches NEXT26 tree file count (407)

## Command run (VM, toolchain cargo/rustc 1.99.1 from /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin)
- `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-next27/target cargo check -p fo3_esm`
- Log: step2-scratch-ck-next27/check.log

## Result
- cargo check: **PASS, exit 0**, Finished in 21.42s
- Warnings: exactly the 2 pre-existing lib warnings from NEXT26 record:
  - unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32
  - unused mut in crates/fo3_esm/src/records/dial.rs:471
- No errors. No new warnings in tagged_holders.rs or elsewhere.

## Stages
- [x] PC git archive of 6b0d64a
- [x] scp tar to VM scratch, SHA-256 verify
- [x] Extract (407 files)
- [x] flock cargo check -p fo3_esm — PASS
- [x] Verdict recorded

## Notes
- No code or ledgers edited; no flips; local only, no pushes / no GitHub writes.
- No flagged-output stop occurred.
- This lane ran cargo check only, per brief (no cargo test).

## What is running
- Nothing — lane complete, PASS at commit 6b0d64a334861782648036fd7aa4102465e2b92f
