# S2-CK-LOADSAVE-T3-1 STATUS

- Lane: S2-CK-LOADSAVE-T3-1 (VM cargo-check, OpenFallout3 STEP 2)
- Task: VM `cargo check -p fo3_nif` for Load/SaveBinary Tier-3 slice 1
- Commit under test: ceb64eebb6a691be301328f73b7f390131d5ef97 (ceb64ee)
- PC worktree: A:\Project\openfo3-s2-w13, branch port/s2-w13
- Implementation record: ~/workspace/openfallout3/S2-W13-LOADSAVE-T3-1-STATUS.md
- Scratch dir: ~/workspace/openfallout3/step2-scratch-ck-t3-1/
- Started: 2026-12-05 11:33 JST
- Finished: 2026-12-05 11:35 JST

## Proven route followed
1. Verified on PC (via ssh-pc.sh): `git rev-parse ceb64eebb6a691be301328f73b7f390131d5ef97` returned the full hash; log subject matches Tier-3 slice 1 (10 rows).
2. On PC: `git archive --format=tar -o A:\tmp\ck-t3-1-ceb64ee.tar ceb64eebb6a691be301328f73b7f390131d5ef97`
   - PC SHA-256 (certutil): df274f5542b9d8cfa4209ffc02e2cec60137374f1ddf7df3d867556e65b62ba4
3. scp that ONE tar file to VM scratch (explicit inline quoted options, no variable expansion).
   - VM SHA-256: df274f5542b9d8cfa4209ffc02e2cec60137374f1ddf7df3d867556e65b62ba4 — MATCH
   - Size: 9.8M
4. Extracted with Python tarfile `next()` + `extractfile()` loop with per-member length checks (len(data) == member.size for every file): 441 members extracted, no mismatches, no truncation.
5. Cargo check (VM toolchain cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH):
   ```
   flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-t3-1/target cargo check -p fo3_nif
   ```
   Log: ~/workspace/openfallout3/step2-scratch-ck-t3-1/cargo-check.log

## Result: PASS
- `cargo check -p fo3_nif` at commit ceb64eebb6a691be301328f73b7f390131d5ef97: **PASS (exit 0)**
- Output tail:
  ```
      Checking fo3_gamebryo_core v0.1.0 (.../crates/fo3_gamebryo_core)
      Checking fo3_nif v0.1.0 (.../crates/fo3_nif)
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.24s
  ```
- No errors, no warnings emitted.
- Evidence belongs to commit ceb64ee exactly (archive of the named commit, not HEAD; SHA-256 verified both sides).

## Notes
- No ledger or code edits made by this lane. Local check only, no pushes.
- No flagged-output interruptions occurred.
