# S2-CK-S003-NEXT30-FIX — VM cargo-check lane (read-only)

- Lane: S2-CK-S003-NEXT30-FIX
- Target commit: ce22b15bdf59ca7869d677bae248c7cd14c82005 (NEXT30-FIX)
- PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01)
- Scope: NO ledger edits, NO code edits, NO flips. Independent `cargo check -p fo3_esm` only (no full test suite re-run).
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-next30-fix/
- Started: 2026-12-05 13:23 JST (task time)

## Stage log
- [x] Early status written; VM toolchain located: cargo/rustc 1.99.1 at /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (not on PATH by default).
- [x] PC commit confirmation: git rev-parse HEAD = ce22b15bdf59ca7869d677bae248c7cd14c82005 (HEAD is exactly the named commit at check time), branch port/s2-w01, cat-file -t = commit, rev-parse of named commit matches, merge-base --is-ancestor named->HEAD = ANCESTOR_YES.
- [x] PC git archive of NAMED commit ce22b15 -> A:\tmp\next30fix-ce22b15.tar; PC SHA-256 C39B0F2B7D14AD1B4FECB7B342828A7D5F4421ED6B5CD0A9A946A333E8782CB4; size 11,008,000 bytes.
- [x] scp (options inline/quoted, single file) completed SCP_EXIT=0; VM SHA-256 c39b0f2b7d14ad1b4fecb7b342828a7d5f4421ed6b5cd0a9a946a333e8782cb4 — MATCH PC; size 11,008,000 — MATCH. Transfer completed before extraction.
- [x] Extract via tarfile.next()+extractfile() per-member route: 470 members, 407 files extracted, 0 length mismatches / bad (extract.log in scratch).
- [x] flock cargo check -p fo3_esm: EXIT 0, Finished in 17.52s (cargo log). Full log: ~/workspace/openfallout3/step2-scratch-ck-next30-fix/cargo-check.log

## Results
- Tar SHA-256 (PC↔VM): c39b0f2b7d14ad1b4fecb7b342828a7d5f4421ed6b5cd0a9a946a333e8782cb4 — match; size 11,008,000 both sides
- Tar members: 470; files extracted: 407; extraction length errors: 0
- cargo check exit code: 0; errors: 0
- Warnings: exactly 2, both known pre-existing fo3_esm ones — unused import `Read` (crates/fo3_esm/src/records/image_space.rs:32) and unused `mut` (crates/fo3_esm/src/records/dial.rs:471). No new warnings.
- No ledger edits, no code edits, no flips, no full test suite re-run (per brief).

## Verdict
- PASS — commit ce22b15bdf59ca7869d677bae248c7cd14c82005 confirmed on PC (HEAD at check time, branch port/s2-w01, ancestor check YES, archived by named commit) and independent VM `cargo check -p fo3_esm` green (exit 0).
