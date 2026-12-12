# S2-CK-GEN-S001-BESPOKE-5 — cargo check lane

- **Result: PASS**
- Commit: f63768e3739ee691222f06687017e0d4b77add51
- Branch: port/s2-w27 (PC worktree A:\Project\openfo3-s2-w27)
- Parent: a5219ef (as stated in brief)

## PC verification (via ssh-pc.sh, windowless, read-only)
- `git log -1 --format=%H` = f63768e3739ee691222f06687017e0d4b77add51 — MATCH
- Branch = port/s2-w27 — MATCH
- `git status --porcelain` = empty (clean tree)
- `git show --stat HEAD`: exactly 2 files, 738 insertions(+)
  - crates/fo3_gamebryo_core/src/extra_data.rs | 40 ++
  - crates/fo3_gamebryo_core/src/flag_predicates.rs | 698 +++
  - Commit subject: "S001 BESPOKE-5: 10 hand-written bespoke rows (2 extra_data, 8 flag_predicates)"

## Archive transfer + integrity
- Created on PC: `git -c core.autocrlf=false archive -o A:\tmp\s2ck-bespoke5.tar f63768e3739ee691222f06687017e0d4b77add51` (FILE form, no pipeline)
- PC SHA-256 (certutil): 1814bf26b00c562b647494b993d3fc8e3ec5239d06032e9e8afc3315477d1c77
- VM SHA-256 after scp (options inline+quoted): 1814bf26b00c562b647494b993d3fc8e3ec5239d06032e9e8afc3315477d1c77 — MATCH
- Tar size: 10,711,040 bytes

## VM extraction + blob verification
- Python tarfile per-member route (next()/extractfile(), per-member length checks): 383 files extracted, no truncation
- Blob SHA-1 (git blob hashing) vs PC `git ls-tree`:
  - extra_data.rs: 603383fbcd6e40651bb411bd002edc76157e02b3 — MATCH
  - flag_predicates.rs: 24d656c95a0314ef77a7b841c27bca3c2e3d2e69 — MATCH

## Cargo check (flock rule)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke5/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH
- **Exit code: 0**
- Warnings: 0 total; 0 in the changed files (extra_data.rs, flag_predicates.rs)
- Log: ~/workspace/openfallout3/step2-scratch-ck-bespoke5/cargo-check.log

## Naming grep (2 changed files)
- Decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2): none found
- Canon addresses: none found. Hex literals present are only test-data values / sentinel constants (e.g. 0xAABBCCDD, 0x01020304, 0x80000000 indefinite-value sentinel, 2147483648.0 bounds), not canon code addresses.

## Scratch
- ~/workspace/openfallout3/step2-scratch-ck-bespoke5/ (tar, extracted tree, target, cargo-check.log)
- No pushes made; PC worktree untouched except the archive file in A:\tmp.
