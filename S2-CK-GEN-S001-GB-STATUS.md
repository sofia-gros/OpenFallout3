# S2-CK-GEN-S001-GB — VM cargo-check pre-check

- Lane: S2-CK-GEN-S001-GB
- Target commit: 291d55f4cb2a192d808dfe2737a4138cd5bb1caa (branch port/s2-w27, crate fo3_gamebryo_core)
- Commit subject: STEP2 S2-GEN-S001-GB-IMPL: implement the 36 by-type thunk rows of f3blk_00400000 (ledger-S001 G-B cluster) in fo3_gamebryo_core::extra_data
- Parent commit: 333da379853274e0041cec8c7e41f6c625826029 (S2-GEN-S001-GA-IMPL) — as expected
- Commit stat: crates/fo3_gamebryo_core/src/extra_data.rs | 379 insertions(+) — 1 file changed, +379, as expected
- Source tree (PC): A:\Project\openfo3-s2-w27 (git archive of the NAMED commit 291d55f, not HEAD)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gb/
- Started: 2026-12-05 15:29 JST
- Status: COMPLETE — PASS

## Identity proof
- PC tar: A:\tmp\s2ck291d55f.tar, created via `git archive --format=tar -o A:\tmp\s2ck291d55f.tar 291d55f`
- Tar SHA-256 (PC, certutil): 705910803eecc921a4ae95551f7a19468f26bf2ecf9e1826c39906dc5db596d2
- Tar size (PC): 10,342,400 bytes
- Transfer: single scp of that one file to VM scratch; completed exit 0 on first attempt (no truncation/retry needed)
- Tar SHA-256 (VM, sha256sum): 705910803eecc921a4ae95551f7a19468f26bf2ecf9e1826c39906dc5db596d2 — MATCHES PC-side
- Tar size (VM): 10,342,400 bytes — matches
- Extraction: Python tarfile member iteration (`next()` + `extractfile()` with per-member length checks); 444 members extracted, all length checks passed
- Changed-file cross-proof vs `git ls-tree 291d55f`:
  - PC ls-tree blob: 100644 blob 9b15fd0fc271bd6ded01328e29c1d95f42986f30 crates/fo3_gamebryo_core/src/extra_data.rs
  - Extracted file: 46,449 bytes raw (941 CRLF line endings in tar form)
  - LF-normalized git blob SHA-1: 9b15fd0fc271bd6ded01328e29c1d95f42986f30 — MATCHES commit blob exactly

## Check result
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: rustup 1.99.1-x86_64-unknown-linux-gnu, invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH
- Exit code: 0
- Duration: 25 s (cargo reported Finished in 24.94s)
- Full log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gb/cargo-check.log
- Result: PASS — fo3_gamebryo_core checked cleanly

## Warnings
- Total warning lines in log: 0
- Pre-existing manifest warnings: none appeared in this run
- Warnings in fo3_gamebryo_core itself: none (consistent with the CK-GEN-S001-GA run at the parent commit, which also showed zero in-crate warnings; no new in-crate warnings introduced)

## Notes
- VM-side only; no code changes, no ledger edits, no PC builds (PC used only for git archive + hash of its own project output, per owner pre-authorization).
- No flagged-output stop occurred.
