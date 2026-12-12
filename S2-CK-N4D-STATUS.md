# S2-CK-N4D — compile check slice N4-D commit d04cf84
Started: 2026-12-06 06:06 JST
Status: PASS
Target: commit d04cf84 on branch port/s2-w102 (PC worktree A:\Project\openfo3-s2-w102, parent b16892b)
Changes: new crates/fo3_gamebryo_core/src/bs_temp_effect_dtors.rs + one lib.rs registration line

## Verification
- [x] PC HEAD == d04cf844ddd56ebeb064b4db17d10b5e7f98070f, branch port/s2-w102, log parent b16892b verified. Tracked tree clean (only untracked ?? target-w102/).
- [x] Archive on PC, SHA-256 PC, scp transfer (inline quoted options only), SHA-256 VM match
- [x] Blob check bs_temp_effect_dtors.rs + lib.rs
- [x] Reset mtimes to NOW (find -exec touch {} + on extracted tree)
- [x] cargo check -p fo3_gamebryo_core — EXIT 0
- [x] cargo check -p fo3_gamebryo_core --tests — EXIT 0

## Archive
Archive form: tar (uncompressed, git archive --format=tar)
SHA-256 PC: CE1C30BE7EED3ED8A85B3AFF9D66DDE32834E8B672230E89E25C26EF12D6A2BA
SHA-256 VM: ce1c30be7eed3ed8a85b3aff9d66dde32834e8b672230e89e25c26ef12d6a2ba — MATCH
Size: 16547840 bytes both sides. Extraction clean, no EOF errors.

## Blob check (LF-normalized git hash-object; extracted files are CRLF, sed 's/\r$//' | git hash-object --stdin)
- bs_temp_effect_dtors.rs: 630f763845e211aae317b7305f956a8ac98a9e75 == git blob at commit (git ls-tree) — MATCH
- lib.rs: faf9c88f03a8b4fe46a873ed1f03b460b82250a9 == git blob at commit — MATCH
(Raw non-normalized hashes differ only due to CRLF in tar extraction, as expected.)

## Cargo checks (VM)
Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
Command pattern: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-n4d/target
- cargo check -p fo3_gamebryo_core — EXIT 0 (Finished in 25.00s, log: step2-scratch-ck-n4d/cargo-check.log)
- cargo check -p fo3_gamebryo_core --tests — EXIT 0 (Finished in 5.98s, log: step2-scratch-ck-n4d/cargo-check-tests.log)
Stale-binary guard: all extracted files' mtimes reset to NOW before building.

## Warnings — full attributed list
Check 1 (lib):
1. fo3_esm crates/fo3_esm/src/records/image_space.rs:32 unused import `Read` — KNOWN pre-existing
2. fo3_esm crates/fo3_esm/src/records/dial.rs:471 unused mut — KNOWN pre-existing
3. fo3_gamebryo_core crates/fo3_gamebryo_core/src/geometry.rs:1072 value assigned to `world` never read — KNOWN pre-existing

Check 2 (--tests): same 3 above, plus:
4. fo3_gamebryo_core crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs:1154 unused variable `header` — KNOWN pre-existing (--tests only)
5. fo3_gamebryo_core crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs:1158 unused variable `header` — KNOWN pre-existing (--tests only)
6. fo3_gamebryo_core crates/fo3_gamebryo_core/src/reserved_noops.rs:41 function-pointer comparison — KNOWN pre-existing (--tests only)

ZERO warnings attributable to bs_temp_effect_dtors.rs or lib.rs.

## Verdict: PASS
No ledgers flipped, STEP2-STATUS.md not edited, no code edited.
Scratch: ~/workspace/openfallout3/step2-scratch-ck-n4d/ (tar, tree/, target/, logs)
