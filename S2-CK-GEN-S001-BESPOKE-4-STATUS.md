# S2-CK-GEN-S001-BESPOKE-4 — cargo check lane status

- Lane: S2-CK-GEN-S001-BESPOKE-4 (VM-side cargo check, OpenFallout3 STEP 2)
- Verdict: **PASS**
- Commit: cbe269d475aa19905892b3a8413d149a7209702e (branch port/s2-w27, parent cd75122)
- Worktree: A:\Project\openfo3-s2-w27

## Step 1 — PC verification (PASS)
- `git log -1` HEAD = cbe269d475aa19905892b3a8413d149a7209702e ✓
- Branch = port/s2-w27 ✓
- Working tree clean (`git status --porcelain` empty) ✓
- `git show --stat`: exactly the 2 expected files, +1217/−0 ✓
  - crates/fo3_gamebryo_core/src/extra_data.rs | 349 +
  - crates/fo3_gamebryo_core/src/flag_predicates.rs | 868 +

## Step 2 — Archive transfer (PASS)
- Created on PC: `git -c core.autocrlf=false archive -o A:\tmp\s2ck-bespoke4.tar cbe269d` (file form, no pipeline)
- PC-side SHA-256 (certutil): fd4ea6357384c6b1ebaf4003db5ef4ede0cdd62cdddc847ba030c79cd7152342
- VM-side SHA-256 after scp: fd4ea6357384c6b1ebaf4003db5ef4ede0cdd62cdddc847ba030c79cd7152342 — MATCH ✓
- Tar size: 10,680,320 bytes

## Step 3 — Extraction + blob verification (PASS)
- Python tarfile next()/extractfile() route, per-member length checks: 446 members, no mismatches
- Git blob SHA-1 (LF-normalized content) vs PC `git ls-tree` blob hashes:
  - extra_data.rs: 7c5eee5cd171560dc28e829e4564c7f4a4562e14 = expected ✓ (329,321 bytes)
  - flag_predicates.rs: 10365fc0525750892b5cfb8087f4bfbf4e96f6f8 = expected ✓ (131,047 bytes)

## Step 4 — cargo check (PASS)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: rustc/cargo 1.99.1 (rustup toolchain dir on PATH)
- **Exit code: 0** (Finished dev profile in 20.41s)
- Warnings: **0 total** — none in the changed files, none elsewhere
- Log: step2-scratch-ck-bespoke4/cargo-check.log

## Step 5 — Naming grep (PASS)
- Decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2): none found in either changed file
- Hex literals present are test data / bit patterns only (e.g. 0xAABBCCDD, 0x12345600, 0x80000000 sentinel, byte-swap test vectors) — no canon addresses in code, comments, or tests

## Scratch
- ~/workspace/openfallout3/step2-scratch-ck-bespoke4/ (tar, extracted tree, target dir, cargo-check.log, extract.py)
