# S2-CK-GEN-S001-BESPOKE-3 — STATUS

Lane: S2-CK-GEN-S001-BESPOKE-3 (VM-side cargo-check, read-only; NO code changes, NO flips)
Target: GEN-S001-BESPOKE-3 @ da5c94a (w27, branch port/s2-w27, parent 003a1bc)
Claimed changes only: crates/fo3_gamebryo_core/src/extra_data.rs and crates/fo3_gamebryo_core/src/flag_predicates.rs, +922/-0
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-3/

## Verdict: PASS

## Evidence chain

### 1. PC HEAD + diff stat (via ssh-pc.sh, windowless)
- Worktree: A:\Project\openfo3-s2-w27
- `git rev-parse HEAD` = da5c94a15991ea7c27b8cc890641c813c0fa8e6d (matches target da5c94a)
- Branch: port/s2-w27
- `git status --porcelain` = empty (clean tree)
- `git show --stat da5c94a`: parent 003a1bc; exactly 2 files changed, 922 insertions(+), 0 deletions:
  - crates/fo3_gamebryo_core/src/extra_data.rs | 233 ++++++++
  - crates/fo3_gamebryo_core/src/flag_predicates.rs | 689 ++++++++++++++++++++++++
  - Exactly the claimed files, no others.

### 2. Transfer (git archive FILE form, SHA-256 verified, waited for completion)
- PC: `git archive -o A:/tmp/ck-bespoke3-da5c94a.tar da5c94a` (FILE form, no PowerShell pipeline into tar)
- PC SHA-256 (certutil): 165a51e35eae11d8ce59fef916e62e8b914200f0b84d6878fbe044a73337d122
- scp with options inline+quoted to VM scratch: ck-bespoke3-da5c94a.tar (10,752,000 bytes)
- Transfer ran to completion (exit 0, 26.9 s) BEFORE extraction was started.
- VM SHA-256: 165a51e35eae11d8ce59fef916e62e8b914200f0b84d6878fbe044a73337d122 — MATCH PC↔VM
- Extraction: proven route — Python tarfile.next() + extractfile() with per-member length checks, 64 KiB chunked reads; 383 members extracted, all length checks OK.

### 3. Blob identity (LF-normalized git blob SHA-1 vs commit ls-tree)
- PC `git ls-tree da5c94a`:
  - extra_data.rs blob 0b29f260ccf516354862179489e800c3f5b07b1c
  - flag_predicates.rs blob 7ae879371a14bd88014dd4ed6f8ee86a6d505149
- VM extracted files (CRLF present in tar from PC core.autocrlf, LF-normalized before hashing — same pattern as BESPOKE-1/2 lanes):
  - extra_data.rs: computed LF-normalized 0b29f260ccf516354862179489e800c3f5b07b1c — MATCH (raw CRLF hash bf840960badba3b62cc63ca3197552d6a54b3dd6, LF length 313161)
  - flag_predicates.rs: computed LF-normalized 7ae879371a14bd88014dd4ed6f8ee86a6d505149 — MATCH (raw CRLF hash a62a480c8b021ed600801a2a15f5f8881ee379b1, LF length 98719)

### 4. VM cargo check
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (~/.cargo/bin shims absent, as briefed)
- Exit code: 0
- Finished `dev` profile in 19.09 s; fo3_gamebryo_core checked
- Warnings: 0 total (grep -ci warning on log = 0), 0 in the changed files (extra_data.rs / flag_predicates.rs not mentioned in log)
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-3/cargo-check.log

## Notes
- No code changes, no ledger flips made by this lane. Read-only verification only.
- No PC failures encountered.
