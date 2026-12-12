# S2-CK-GEN-S001-MGEF — cargo check lane

- Lane: S2-CK-GEN-S001-MGEF
- Status: **PASS** (completed 2026-12-05 19:24–19:26 JST)
- Scope: commit `5d566089f8aa947ce02fd4c407c15c6ed5436088` on branch `port/s2-w45`, worktree `A:\Project\openfo3-s2-w45` (base int6 @ b88070e)
- Machine: source verification on PC (read-only, windowless via ssh-pc.sh); cargo check on VM under flock rule
- Scratch: `~/workspace/openfallout3/step2-scratch-ck-mgef/` (tar, extracted tree, extract.py, check.log, target/)

## 1. PC verification — PASS
- `git log -1 --format=%H` → `5d566089f8aa947ce02fd4c407c15c6ed5436088` (exact match)
- Branch: `port/s2-w45`
- `git status --porcelain` → empty (clean tree)
- `git show --stat HEAD` → exactly the 4 expected files, 406 insertions / 61 deletions:
  - `crates/fo3_esm/src/effects.rs` (196)
  - `crates/fo3_esm/src/records/effect_list.rs` (44)
  - `crates/fo3_esm/src/records/mgef.rs` (220)
  - `crates/fo3_esm/src/records/mod.rs` (7)

## 2. Archive transfer — PASS
- Created on PC with file form: `git -c core.autocrlf=false archive -o A:\tmp\s2ck-mgef.tar 5d566089f8aa947ce02fd4c407c15c6ed5436088`
- PC SHA-256 (certutil): `4c7077b78f8a509652d76224c20ec4c2d1561a90e135ef87fc5f111bdaaa8fb8`
- scp (options inline+quoted, single file) completed; VM SHA-256: `4c7077b78f8a509652d76224c20ec4c2d1561a90e135ef87fc5f111bdaaa8fb8` — **match** (15,165,440 bytes)

## 3. VM extraction + blob verification — PASS
- Python tarfile per-member route (next()/extractfile(), per-member length checks): 456 files extracted, 0 length mismatches
- Blob SHA-1 (git blob hash of extracted files) vs PC `git ls-tree HEAD` — all 4 match:
  - `crates/fo3_esm/src/effects.rs` → `1c8449a3301be73477725ed91f4f991c267d5895` ✓
  - `crates/fo3_esm/src/records/effect_list.rs` → `0dab677960a98b5dd657d843c02d330a8e1e08b0` ✓
  - `crates/fo3_esm/src/records/mgef.rs` → `b42b657268cc74a34d66cad05cd013dbfb16ff98` ✓
  - `crates/fo3_esm/src/records/mod.rs` → `7ff7ed3368b299773b214e32c0b05b8a6838c538` ✓

## 4. cargo check — PASS
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_esm`
- Toolchain: cargo 1.99.1 / rustc 1.99.1 (rustup toolchain dir on PATH)
- **Exit code: 0** (finished in 21.10s)
- Warnings: 2 total, both in files NOT touched by this commit (i.e. baseline, consistent with the lane's report):
  - `unused import: Read` — `crates/fo3_esm/src/records/image_space.rs:32`
  - `variable does not need to be mutable` — `crates/fo3_esm/src/records/dial.rs:471`
- **Warnings in the 4 changed files: none** (zero mentions of effects.rs / effect_list.rs / mgef.rs / records/mod.rs anywhere in check.log)

## 5. Naming grep — PASS
- `FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2` in the 4 changed files: **no matches**
- Canon-address scan (hex literals ≥6 digits): one hit — `0x0000014F` in `effects.rs:12`, a doc comment citing the dangling EFID **FormID in shipped game data** (data identifier, not a decompiled code address). No canon code addresses in code/comments/tests.

## Verdict
**PASS** — commit verified on PC, archive integrity proven end-to-end (SHA-256 + per-file blob SHA-1), `cargo check -p fo3_esm` exits 0 with only the 2 pre-existing baseline warnings outside the changed files, naming clean.
