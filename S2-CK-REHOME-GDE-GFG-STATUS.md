# S2-CK-REHOME-GDE-GFG — VM cargo-check pre-check

Lane: S2-CK-REHOME-GDE-GFG
Target commit: 49fef2a57cba286249d8a78e405dfc25618ba6f4 (branch port/s2-w35)
Crate: fo3_gamebryo_core
Changed file to verify: crates/fo3_gamebryo_core/src/extra_data.rs
Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-gde-gfg/
Started: 2026-12-05 16:36 JST

## Status
- [x] Status file created (early report)
- [x] PC git archive of 49fef2a — A:\tmp\ck-rehome-gde-gfg-49fef2a.tar, 15,063,040 bytes, PC SHA-256 9EB5BA020F475FEC618CA3BCF5ACEA0739B4168B183DEB0F95CCD7B576168F93; PC HEAD verified = 49fef2a57cba286249d8a78e405dfc25618ba6f4; git blob for extra_data.rs = 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a
- [x] scp single tar to VM scratch + SHA-256 verify — SCP_EXIT=0, VM SHA-256 9eb5ba020f475fec618ca3bcf5acea0739b4168b183deb0f95ccd7b576168f93 matches PC, 15,063,040 bytes; transfer waited to completion before extracting
- [x] Extract — tarfile.next()/extractfile() per-member with length checks: members=513, file_bytes=14,680,340, bad=[]
- [x] Blob identity PASS: extracted extra_data.rs raw_len=282,098, CRLF count 6,298, LF-normalized len=275,800, LF SHA-256 337250d3380a65f448098fe9eff3bc19fc8a644c68487f8fc8d234574908ed78, git blob SHA-1 (LF-normalized) = 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a == PC git blob of 49fef2a for that path (9c53fd90ebc8eb4bfee5cb0107b3afe98749251a)
- [x] cargo check -p fo3_gamebryo_core under flock, CARGO_BUILD_JOBS=2 — EXIT 0, finished in 26.62s (log: scratch/cargo-check.log)
- [x] Result: PASS

## Result: PASS

- cargo check exit code: **0**
- Warnings: **3 actual warnings total** (plus 2 summary lines):
  - fo3_esm (dependency, pre-existing, unrelated to changed file): 2 warnings — unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused `mut` in crates/fo3_esm/src/records/dial.rs:471
  - fo3_gamebryo_core: 1 warning — value assigned to `world` never read in crates/fo3_gamebryo_core/src/geometry.rs:907 (pre-existing, NOT in the changed file)
  - **Warnings in changed file extra_data.rs: 0** (no `extra_data` mention in cargo-check.log)
- Blob-identity proof: PASS — LF-normalized git blob SHA-1 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a == PC git blob of 49fef2a57cba286249d8a78e405dfc25618ba6f4 for crates/fo3_gamebryo_core/src/extra_data.rs (details above)
- Archive SHA-256 match PC↔VM: 9eb5ba020f475fec618ca3bcf5acea0739b4168b183deb0f95ccd7b576168f93, 15,063,040 bytes
- Method: PC `git archive` of named commit 49fef2a (not just HEAD; HEAD also verified = 49fef2a) from A:\Project\openfo3-s2-w35 via ssh-pc.sh (windowless) → single tar → scp (options inline and quoted, never in a shell variable) → waited for transfer completion → tarfile per-member extract with length checks (513 members, bad=[]) → cargo 1.99.1 from rustup toolchain bin on PATH, under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch (136M, removed after run).
- Kept in scratch: ck-rehome-gde-gfg-49fef2a.tar, cargo-check.log, extract.py, extracted tree/
- No code changes, no commits, no pushes, no ledger flips. PC worktree untouched except git archive / rev-parse / ls-tree / hash reads.

## Notes
- Owner pre-authorization noted; local only, no pushes, no code changes, no flips.
- VM toolchain: cargo/rustc 1.99.1 from rustup toolchain dir, bin on PATH.
