# S2-CK-GEN-S001-BESPOKE-2 — STATUS

Lane: S2-CK-GEN-S001-BESPOKE-2 (VM-side cargo-check, read-only; NO code changes, NO flips)
Target: GEN-S001-BESPOKE-2 @ 003a1bc (w27, branch port/s2-w27, parent 1cf82d9)
Claimed changes only: extra_data.rs + flag_predicates.rs
Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-2/

## Verdict: PASS

## Evidence chain

### 1. PC HEAD + diff stat (via ssh-pc.sh, windowless)
- Worktree: A:\Project\openfo3-s2-w27
- `git rev-parse HEAD` = 003a1bc41a9cc073ae8c2d9eb5579a64b73342d4 (matches target 003a1bc)
- Branch: port/s2-w27
- `git status --porcelain` = empty (clean tree)
- Log: 003a1bc "S001 BESPOKE-2: 25 hand-written bespoke rows (6 extra_data, 19 flag_predicates)" on top of 1cf82d9
- `git show --stat 003a1bc`: parent 1cf82d9; exactly 2 files changed, 966 insertions(+), 0 deletions:
  - crates/fo3_gamebryo_core/src/extra_data.rs | 161 +++++
  - crates/fo3_gamebryo_core/src/flag_predicates.rs | 805 ++++++++++++++++++++++++
  - Exactly the claimed files, no others.

### 2. Transfer (git archive FILE form, SHA-256 verified, waited for completion)
- PC: `git archive -o A:/tmp/ck-bespoke2-003a1bc.tar 003a1bc` (FILE form, no PowerShell pipeline into tar)
- PC SHA-256 (certutil): 20bd010904075da7e2493d08d749cffcece00755aba40f64b1e692213cd5bd1b
- scp with options inline+quoted to VM scratch: ck-bespoke2-003a1bc.tar (10,711,040 bytes)
- Transfer ran to completion (exit 0, 21.9 s) BEFORE extraction was started.
- VM SHA-256: 20bd010904075da7e2493d08d749cffcece00755aba40f64b1e692213cd5bd1b — MATCH PC↔VM
- Extraction: proven route — Python tarfile.next() + extractfile() with per-member length checks, 64 KiB chunked reads; 446 members extracted, all length checks OK.

### 3. Blob identity (LF-normalized git blob SHA-1 vs commit ls-tree)
- PC `git ls-tree 003a1bc`:
  - extra_data.rs blob 21bc430e335c5f0b2f8d908207a3d1cc235c2194
  - flag_predicates.rs blob 09785e5859dfc944f077f276bb9885efc9b7a2f6
- VM extracted files (CRLF present in tar from PC core.autocrlf, LF-normalized before hashing — same pattern as BESPOKE-1 lane):
  - extra_data.rs: computed 21bc430e335c5f0b2f8d908207a3d1cc235c2194 — MATCH
  - flag_predicates.rs: computed 09785e5859dfc944f077f276bb9885efc9b7a2f6 — MATCH

### 4. VM cargo check
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13) from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (~/.cargo/bin shims absent, as briefed)
- Exit code: 0
- Finished `dev` profile in 16.00 s; fo3_gamebryo_core checked
- Warnings: 0 total (grep -ci warning on log = 0), 0 in the changed files (extra_data.rs / flag_predicates.rs not mentioned in log) — no "generated N warnings" summary in log
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-bespoke-2/cargo-check.log

## Notes
- No code changes, no ledger flips made by this lane. Read-only verification only.
- No PC failures encountered.
