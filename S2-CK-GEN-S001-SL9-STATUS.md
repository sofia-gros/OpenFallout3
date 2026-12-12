# S2-CK-GEN-S001-SL9 — STATUS

Lane: S2-CK-GEN-S001-SL9 (VM-side cargo check, read-only; NO code changes, NO flips)
Target: GEN-S001-SL9-IMPL @ d63275e (w27, branch port/s2-w27, stacked on 5781ee3)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl9/ (tree/, target/, cargo-check.log, extract.py, ck-sl9-d63275e.tar)
Toolchain (VM): cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13) from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH

## VERDICT: PASS

## Evidence chain

1. PC HEAD verification (A:\Project\openfo3-s2-w27 via ssh-pc.sh, windowless):
   - `git log --oneline -3`: d63275e "S001 SL-9: composite ctor rows (2 rows) in fo3_gamebryo_core::tes_form" / 5781ee3 (SL-8) / dde9279 (SL-7) — stacked on 5781ee3 as claimed.
   - `git rev-parse HEAD` = d63275ea8f7d075bd94d7b055002c486e5b113d6; branch = port/s2-w27; `git status --porcelain` empty (clean).
   - `git show --stat d63275e` / `git diff --stat 5781ee3 d63275e`: exactly 2 files, 330 insertions(+), 0 deletions — crates/fo3_gamebryo_core/src/lib.rs (+1), crates/fo3_gamebryo_core/src/tes_form.rs (+329 new). Matches the impl record exactly.

2. Transfer (git archive FILE form, never a PowerShell pipeline into tar):
   - PC: `git archive -o A:\tmp\ck-sl9-d63275e.tar d63275e`; PC SHA-256 (certutil) = 31432e7d0e6a8ebfa3ae9b9c59b4b6d989833746a9ed6a25854e4be918f8e8cc
   - Single tar scp'd to VM scratch with options inline+quoted (ProxyCommand/BatchMode/UserKnownHostsFile/-i written out on the command line, no shell-variable expansion). Transfer completion waited for before extraction.
   - VM SHA-256 = 31432e7d0e6a8ebfa3ae9b9c59b4b6d989833746a9ed6a25854e4be918f8e8cc — PC↔VM identical. Size 10,639,360 bytes.

3. Extraction + blob identity:
   - Proven route: Python tarfile.next() + extractfile(), 64 KiB chunked reads, per-member length check vs member size. Extracted 383 files, 0 length mismatches / failures.
   - Commit ls-tree blobs: tes_form.rs = 4f5aa64e4978765b7cd0afed016e7f9e712c992e; lib.rs = 312970e01c46762fd2e94bed4f14c677239b3b26
   - Extracted files, LF-normalized git blob SHA-1: tes_form.rs = 4f5aa64e4978765b7cd0afed016e7f9e712c992e ✓; lib.rs = 312970e01c46762fd2e94bed4f14c677239b3b26 ✓ (raw CRLF blobs differ as expected; LF-normalized match exactly, per task spec).

4. Cargo check (VM):
   - Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core` in the extracted tree.
   - Exit code: 0. Finished dev profile in 16.59s.
   - Warnings: 0 total, 0 in the changed files (tes_form.rs / lib.rs not mentioned in the log at all). Full log: step2-scratch-ck-gen-s001-sl9/cargo-check.log
   - Note: cargo resolved/locked the workspace dependency graph fresh in the extracted archive tree (no Cargo.lock in archive); check of fo3_gamebryo_core itself succeeded clean.

No code changes made, no ledger flips. PC failures: 0 (no BLOCKED condition).
