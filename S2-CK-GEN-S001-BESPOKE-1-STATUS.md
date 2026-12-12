# S2-CK-GEN-S001-BESPOKE-1 — STATUS

Lane: S2-CK-GEN-S001-BESPOKE-1 (VM-side cargo-check, read-only; NO code changes, NO flips)
Target: GEN-S001-BESPOKE-1 @ 1cf82d9 (w27, branch port/s2-w27, stacked on 0b315eb)
Claimed changes only: extra_data.rs + flag_predicates.rs
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-1/

## Verdict: PASS

## Evidence chain

### 1. PC HEAD + diff stat (via ssh-pc.sh, windowless)
- Worktree: A:\Project\openfo3-s2-w27
- `git rev-parse HEAD` = 1cf82d9377606e58f4cd41c1ffe935b3d1d68157 (matches target 1cf82d9)
- Branch: port/s2-w27
- `git status --porcelain` = empty (clean tree)
- Log: 1cf82d9 "S001 BESPOKE-1: 25 hand-written bespoke rows (9 extra_data, 16 flag_predicates)" on top of 0b315eb
- `git show --stat 1cf82d9`: parent 0b315ebf7ecb42da7902ac26fb949f5fb457d7c3; exactly 2 files changed, 650 insertions(+), 1 deletion(-):
  - crates/fo3_gamebryo_core/src/extra_data.rs | 192 +++++++++-
  - crates/fo3_gamebryo_core/src/flag_predicates.rs | 459 ++++++++++++++++++++++++
  - Exactly the claimed files, no others.

### 2. Transfer (git archive FILE form, SHA-256 verified, waited for completion)
- PC: `git archive -o A:/tmp/ck-bespoke1-1cf82d9.tar 1cf82d9` (FILE form, no PowerShell pipeline into tar)
- PC SHA-256 (certutil): ea6625e6ac88e4c2a0b09a74cb8731d1f72a3968616f24d7d46a7b5ed589e147
- scp with options inline+quoted to VM scratch: ck-bespoke1-1cf82d9.tar (10,680,320 bytes)
- Transfer ran to completion (exit 0, 26.2 s) BEFORE extraction was started.
- VM SHA-256: ea6625e6ac88e4c2a0b09a74cb8731d1f72a3968616f24d7d46a7b5ed589e147 — MATCH PC↔VM
- Extraction: proven route — Python tarfile.next() + extractfile() with per-member length checks, 64 KiB chunked reads; 446 members extracted, all length checks OK.

### 3. Blob identity (LF-normalized git blob SHA-1 vs commit ls-tree)
- PC `git ls-tree 1cf82d9`:
  - extra_data.rs blob 8c3ee2a6212b2e8d05c40824c5f8ceb2ab737d68
  - flag_predicates.rs blob 33aa95f6b488245eef7d027509f34dc1f40a1183
- VM extracted files (CRLF present in tar, LF-normalized before hashing):
  - extra_data.rs: computed 8c3ee2a6212b2e8d05c40824c5f8ceb2ab737d68 — MATCH
  - flag_predicates.rs: computed 33aa95f6b488245eef7d027509f34dc1f40a1183 — MATCH

### 4. VM cargo check
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13) from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (~/.cargo/bin shims absent, as briefed)
- Exit code: 0
- Finished `dev` profile in 19.21 s; fo3_gamebryo_core checked
- Warnings: 0 total, 0 in the changed files (extra_data.rs / flag_predicates.rs) — no "generated N warnings" summary in log
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-1/cargo-check.log

## Notes
- No code changes, no ledger flips made by this lane. Read-only verification only.
- No PC failures encountered (Improvement #26 not triggered).
