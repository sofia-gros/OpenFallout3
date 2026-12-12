# S2-CK-GEN-S001-SL9-FIX — STATUS

- Lane: S2-CK-GEN-S001-SL9-FIX (VM cargo-check, read-only, no code changes, no flips)
- Target commit: 0b315ebf7ecb42da7902ac26fb949f5fb457d7c3 (GEN-S001-SL9-FIX, w27, branch port/s2-w27, stacked on d63275e)
- PC worktree: A:\Project\openfo3-s2-w27 (branch port/s2-w27)
- Started: 2026-12-05 18:22 JST; finished 2026-12-05 ~18:25 JST
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl9-fix/ (tar + extracted tree 383 files + cargo-check.log + private target/)
- VERDICT: **PASS** — `cargo check -p fo3_gamebryo_core` exit 0, 0 warnings total, 0 warnings in tes_form.rs, no errors.

## Evidence chain

1. **PC HEAD verification** (ssh-pc.sh, windowless): `git log --oneline -3` = 0b315eb "S001 SL-9 fix: model current-file form ID allocation, 0x800 branch, registry and file-list entry in tes_form" on top of d63275e (SL-9 impl) on top of 5781ee3; `git rev-parse HEAD` = 0b315ebf7ecb42da7902ac26fb949f5fb457d7c3; branch = port/s2-w27; `git status --porcelain` empty (clean).
2. **Diff stat**: `git show --stat HEAD` = exactly 1 file changed, 374 insertions(+), 10 deletions(-): crates/fo3_gamebryo_core/src/tes_form.rs only — matches the claimed diff exactly.
3. **Archive transfer**: PC `git archive -o A:\tmp\ck-sl9fix.tar HEAD` (FILE form, no PowerShell pipeline). PC certutil SHA-256 = 9d7bbb1cea405790b9e95016fcb1b3816eb7dc811904f205506e6a48d4b4468a, size 10,659,840 bytes. scp (options inline + quoted, no shell-variable expansion) to VM scratch; transfer waited to completion; VM sha256sum = 9d7bbb1cea405790b9e95016fcb1b3816eb7dc811904f205506e6a48d4b4468a, size 10,659,840 bytes — **PC↔VM identical**.
4. **Extraction**: proven route — Python tarfile `next()` + `extractfile()` with per-member length checks (chunked reads), 383 files extracted, no length mismatches.
5. **Blob identity**: PC `git ls-tree HEAD crates/fo3_gamebryo_core/src/tes_form.rs` = blob ca418fb68aaaf72dc55855e0268eb0aef6a0d591. Extracted tes_form.rs: raw 28,141 bytes (693 CRLF), LF-normalized 27,448 bytes, git blob SHA-1 (LF-normalized) = ca418fb68aaaf72dc55855e0268eb0aef6a0d591 — **identical to the commit's ls-tree blob**.
6. **Cargo check**: toolchain cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13) from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH; run under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl9-fix/target (private). Result: **exit 0**, `Finished dev profile in 17.82s`; **warnings: 0 total, 0 in tes_form.rs**; no errors. (The 2 manifest warnings noted in the impl lane's PC record did not appear in this VM check log.) Full log: step2-scratch-ck-gen-s001-sl9-fix/cargo-check.log.

## Scope notes
- Read-only lane: no code changes, no ledger edits, no flips, no test-suite re-run (cargo check only, per brief).
- No PC failures; no flagged-output incidents.
