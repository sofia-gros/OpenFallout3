# S2-CK-GEN-S001-GA — VM cargo-check pre-check
Scope: commit 333da37 on branch port/s2-w27 (PC worktree A:\Project\openfo3-s2-w27), crate fo3_gamebryo_core. Changed: crates/fo3_gamebryo_core/src/extra_data.rs (new) + lib.rs (1 line). Read-only verdict lane: no code changes, no ledger edits, no PC builds.
Stages:
- [done] status file created, scratch prepared
- [done] git archive 333da37 on PC -> tar, SHA-256 PC side: 462415BD80B0F1E99B572F4B872ED04A71B66E197ED633C9453B9872C3E69C17 size=10332160, commit subject verified, changed files match brief (extra_data.rs 562 lines, lib.rs 1 line)
- [done] scp tar to VM scratch: first attempt dropped mid-transfer (8,862,720 bytes, hash mismatch) — retried, completed 10,332,160 bytes, VM SHA-256 462415bd80b0f1e99b572f4b872ed04a71b66e197ed633c9453b9872c3e69c17 == PC SHA-256
- [done] extract via tarfile member-iteration: 444 members, all per-member length checks passed. Identity proof: extra_data.rs LF blob SHA-1 23acad4df51740da07555da77581e061cf158490 == git ls-tree 333da37; lib.rs LF blob SHA-1 5c09b5149789dda51e504c6fc9cf388fb18e08a8 == git ls-tree. LF SHA-256: extra_data.rs d842d1fc5b9bb6bd7ea338d959fe4ca4659b4cd12aa473d3ec5b84865996c80f, lib.rs c818dddf3969a5a5cd43839ad71f23a27f4e0e9f6a348742a1ad0f95ba1be719
- [done] flock cargo check -p fo3_gamebryo_core (CARGO_BUILD_JOBS=2, private target dir, rustc/cargo 1.99.1): exit 0, Finished in 22.15s. Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-ga/cargo-check.log (19 lines). Zero errors, zero warnings in fo3_gamebryo_core and zero warnings overall in this run (grep for warning/error matches only the crate name 'thiserror'); the known unused slotmap/thiserror manifest warnings did not appear in this check run.
- [done] verdict: PASS

## VERDICT: PASS
cargo check exit 0 with identity proof recorded (tar SHA-256 both sides equal; both changed files' LF-normalized git blob SHA-1 match commit 333da37 ls-tree).
