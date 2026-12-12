# S2-CK-GEN-S001-SL5 — cargo check lane status

- Lane: S2-CK-GEN-S001-SL5
- Started: 2026-12-05 17:48 JST
- Scope: verify commit 78f77cd on PC worktree A:\Project\openfo3-s2-w27 (branch port/s2-w27, parent 93d81b4) — GEN-S001-SL5-IMPL
- Owner pre-authorization: git/build/test on project worktrees authorized (2026-11-26 standing, 2026-12-04 23:33 order). Local only, no pushes, no code changes, no flips.
- PC failures: 0 blocking (one cosmetic: cmd has no `head`, and one `&&`-chain attempt did not create the archive; both recovered immediately, archive then created via PowerShell `git archive -o` FILE form)

## RESULT: PASS

### Step 1 — PC HEAD confirmation
- Full HEAD: `78f77cd431f4e33664d8b48da2d732e177860873`
- Branch: `port/s2-w27`
- Parent: `93d81b4520641c250ee3bb93d22d1270db415df1` (matches expected 93d81b4)
- Subject: `S001 SL-5: member-alloc and container ctors (7 rows) in fo3_gamebryo_core::extra_data`
- Diff vs parent: `crates/fo3_gamebryo_core/src/extra_data.rs | 137 +++...` — 1 file changed, 137 insertions(+) (matches +137 lines claim)
- ls-tree blob SHA-1 for extra_data.rs at HEAD: `99ee4bd80834a533c82d250f816dac188884857a`

### Step 2 — Archive on PC
- Method: `git archive -o A:\tmp\ck-sl5.tar HEAD` (FILE form, no pipeline)
- Byte size: 10,567,680
- SHA-256 (PC, Get-FileHash): `84BC7FE0C820AB03C915C4D338F75B583F7C1A2C8F5360BE468A8965441155AD`

### Step 3 — Transfer + verify
- scp of the single tar to VM scratch `~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl5/ck-sl5.tar` (options inline+quoted; no key material touched)
- VM SHA-256: `84bc7fe0c820ab03c915c4d338f75b583f7c1a2c8f5360be468a8965441155ad` — MATCH; size 10,567,680 — MATCH

### Step 4 — Extract + blob verify
- Extracted with system tar into scratch `tree/`
- extra_data.rs: 269,694 raw bytes, 5,500 CRLF pairs
- CRLF→LF-normalized git blob SHA-1: `99ee4bd80834a533c82d250f816dac188884857a` — EQUALS ls-tree blob ✔

### Step 5 — cargo check (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain dir bin on PATH)
- Exit code: 0
- Duration: ~16 s wall (cargo: Finished in 16.59 s)
- Warning census: 0 warnings total; extra_data.rs warnings: 0 (file not mentioned in log at all) — as expected
- Log: `~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl5/cargo-check.log`

## Verdict
PASS — commit 78f77cd431f4e33664d8b48da2d732e177860873 verified end-to-end (hash chain PC HEAD → archive SHA-256 → extracted blob SHA-1) and `cargo check -p fo3_gamebryo_core` is clean with zero warnings.
