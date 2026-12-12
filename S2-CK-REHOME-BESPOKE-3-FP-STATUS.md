# S2-CK-REHOME-BESPOKE-3-FP — cargo-check lane status

## Verdict: PASS

- Lane: S2-CK-REHOME-BESPOKE-3-FP (VM-side cargo check, OpenFallout3 STEP 2)
- Full commit hash: d7317c5f300bd54b7c0dfc743b925858635c5408
- Branch: port/s2-w49 (PC worktree A:\Project\openfo3-s2-w49, parent int6 @ 2a273f9)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-bespoke3-fp/ (check log: cargo-check.log in scratch)

## Step results

1. **PC verification (read-only, via ssh-pc.sh)** — PASS
   - `git log -1 --format=%H` = d7317c5f300bd54b7c0dfc743b925858635c5408 (matches target)
   - Branch: port/s2-w49; `git status --porcelain` empty → clean tree
   - `git show --stat`: exactly 1 file — crates/fo3_gamebryo_core/src/flag_predicates.rs, 690 insertions(+), 0 deletions (matches expected +690/−0)
   - Commit subject: "port: re-home BESPOKE-3 flag_predicates rows (19) onto int6 lineage"

2. **Archive transfer** — PASS
   - Created on PC with FILE form: `git -c core.autocrlf=false archive -o A:\tmp\s2ck-rhb3fp.tar d7317c5f300bd54b7c0dfc743b925858635c5408` (no PowerShell pipeline)
   - scp of that single file to VM scratch (options inline+quoted), transfer waited to completion (15,226,880 bytes)
   - SHA-256 PC (certutil): b5beb5a9543f490662c4c6d9738edec085f1c4b91ccef0b002fd90831b75ab68
   - SHA-256 VM (sha256sum): b5beb5a9543f490662c4c6d9738edec085f1c4b91ccef0b002fd90831b75ab68 — MATCH

3. **Extraction + blob verification** — PASS
   - Python tarfile per-member route (next()/extractfile(), per-member length check on every file): 456 files extracted, all length checks OK
   - flag_predicates.rs: size 98,720 bytes; git blob SHA-1 computed = 85ac1d484dd61dc10c57e8806da26db14f3da650
   - PC `git ls-tree` blob hash = 85ac1d484dd61dc10c57e8806da26db14f3da650 — MATCH

4. **cargo check** — PASS
   - Command (flock rule): `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`, toolchain cargo/rustc 1.99.1 (rustup toolchain bin dir on PATH)
   - **Exit code: 0** (finished dev profile in 25.86 s)
   - Warnings in the changed file (flag_predicates.rs): **0** (the file name does not appear in the check log at all)
   - Other warnings (pre-existing, unrelated files): 1 in fo3_gamebryo_core — geometry.rs:907 unused_assignments (`world` never read); 2 in dependency crate fo3_esm (image_space.rs:32 unused import, dial.rs:471 unused mut)

5. **Naming grep on changed file** — PASS
   - No decompiler identifiers: FUN_ / DAT_ / Cls_ / GlobalObjectO2 — 0 matches
   - No canon addresses: no 0x00xxxxxx-style absolute addresses and no 8-digit 00-prefixed hex anywhere in code/comments/tests. Hex literals present are only field offsets (+0x8, +0xBC, …), bit masks (0xFE), and the data sentinel 0x80000000 (float→int indefinite value, line 43 doc comment) — none are code addresses.

## Notes
- No flagged-output incidents; no PC-access failures (2 PC accesses, both succeeded first try).
- Local verification only; no pushes made (lane makes no commits).
