# S2-CK-REHOME-BESPOKE-3-XD Status

## Verdict: PASS

- Lane: S2-CK-REHOME-BESPOKE-3-XD (VM-side cargo check)
- Full commit hash: 6a99620b76a7382865284fc3c4afda640bb576e9
- Branch (PC worktree A:\Project\openfo3-s2-w48): port/s2-w48
- Parent context: int6 @ 2a273f9 (per brief)
- PC verification: HEAD == 6a99620b76a7382865284fc3c4afda640bb576e9, branch port/s2-w48, clean tree (git status --porcelain empty)
- git show --stat: exactly 1 file changed, 92 insertions(+), 0 deletions
  - crates/fo3_gamebryo_core/src/extra_data.rs | 92 ++++++++++++++++++++++++++++++

## Archive / transfer / blob verification

- Archive created on PC: `git -c core.autocrlf=false archive -o A:\tmp\s2ck-rhb3xd.tar 6a99620b76a7382865284fc3c4afda640bb576e9` (FILE form, no pipeline)
- PC SHA-256 (certutil): 78e3727744620e2b34f1e2f3dfc17aa8d8fb645f303114d517711d5ab43e1339
- VM SHA-256 after scp (single file, inline quoted options): 78e3727744620e2b34f1e2f3dfc17aa8d8fb645f303114d517711d5ab43e1339 — MATCH
- Tar size: 15,206,400 bytes
- Extraction: Python tarfile per-member route (next()/extractfile(), per-member length checks) — 520 members, all lengths verified
- Blob verification: PC `git ls-tree HEAD crates/fo3_gamebryo_core/src/extra_data.rs` = f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf
  - VM extracted file git-blob SHA-1 (499,426 bytes) = f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf — MATCH

## Cargo check (VM, flock rule)

- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH
- Exit code: 0
- Duration: ~26.87s (Finished dev profile)
- Warnings in changed file (extra_data.rs): NONE
- Other warnings (pre-existing, unrelated files):
  - fo3_esm: 2 warnings (unused import `Read` in records/image_space.rs:32; unused mut in records/dial.rs:471)
  - fo3_gamebryo_core: 1 warning (value assigned to `world` never read, geometry.rs:907)
- Log: ~/workspace/openfallout3/step2-scratch-ck-rehome-bespoke3-xd/cargo-check.log

## Naming grep (changed file, added lines of the commit diff)

- Decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2) in added lines: NONE
- Canon addresses in added lines (code/comments/tests): NONE — hex literals present are data constants/masks only (e.g. 0xC payload offset, 0x8000_0000 sign-bit mask, test values 0xFF/0xFE/0x12), not canon addresses
- Whole-file note: pre-existing hex hits at lines 518, 881, 3382 are not part of this commit's +92 lines

## Scratch

- ~/workspace/openfallout3/step2-scratch-ck-rehome-bespoke3-xd/ (tar, extracted tree, diff.txt, added.txt, cargo-check.log, target/)
- No pushes made; local verification only.
