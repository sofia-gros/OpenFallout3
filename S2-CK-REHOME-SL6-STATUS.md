# S2-CK-REHOME-SL6 — STATUS

Lane: S2-CK-REHOME-SL6 (VM-side cargo-check lane, OpenFallout3 STEP 2) — READ-ONLY, no code changes, no flips
Started: 2026-12-05 18:13 JST
Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl6/
Target: REHOME-SL6-IMPL @ 8af1ec78579aee9221efca577c41bd59027c8ca8 (w41, branch port/s2-w41)
Record: ~/workspace/openfallout3/S2-REHOME-SL6-STATUS.md — claims crates/fo3_gamebryo_core/src/extra_data.rs +210/−0 only

## Verdict
- **PASS** — cargo check exit 0 on VM for the exact committed tree; 0 warnings in extra_data.rs.

## Stage log
- [x] Stage 0: early status written (Improvement #22)
- [x] Stage 1: Verify PC HEAD + diff stat
- [x] Stage 2: git archive FILE form -> scp -> SHA-256 verify -> extract (after transfer completion)
- [x] Stage 3: Blob identity (LF-normalized SHA-1 vs ls-tree)
- [x] Stage 4: cargo check -p fo3_gamebryo_core under flock, CARGO_BUILD_JOBS=2, private target

## Evidence chain

### 1. PC HEAD + diff stat (via ssh-pc.sh, windowless)
- PC worktree: A:\Project\openfo3-s2-w41
- `git rev-parse HEAD` = `8af1ec78579aee9221efca577c41bd59027c8ca8` ✓ (matches target)
- `git branch --show-current` = `port/s2-w41`; `git status --porcelain` = empty (clean)
- `git show --stat`: `8af1ec7 Re-home SL-6 type-15 triple rows onto the int6 extra-data model` — 1 file changed, 210 insertions(+), 0 deletions
- `git diff-tree --name-status -r`: `M crates/fo3_gamebryo_core/src/extra_data.rs` only ✓ (exactly the claimed file)
- `git ls-tree <commit> crates/fo3_gamebryo_core/src/extra_data.rs` = `100644 blob d4d7ab53ab5a1f07e6073a2a957da32900f74e0a`

### 2. Transfer (git archive FILE form, never a PowerShell pipeline)
- PC: `git archive -o A:\tmp\s2-ck-sl6-8af1ec7.tar 8af1ec78579aee9221efca577c41bd59027c8ca8`
- PC SHA-256 (certutil): `1c1de0e2ace6f395d2a0869bb6e31c7fff31c8bffc3e5ae6e93295cf41dfbfce`, size 15,308,800 bytes
- scp with options inline+quoted (ProxyCommand/BatchMode/UserKnownHostsFile/-i) to VM scratch `s2-ck-sl6-8af1ec7.tar`; scp exit 0; WAITED for transfer completion before extracting.
- VM SHA-256: `1c1de0e2ace6f395d2a0869bb6e31c7fff31c8bffc3e5ae6e93295cf41dfbfce` ✓ PC↔VM identical, size 15,308,800 ✓
- Extraction: proven route — Python tarfile `next()` + `extractfile()` with per-member length checks, 64 KiB chunked reads; 518 members, all length-verified OK -> `step2-scratch-ck-rehome-sl6/tree/`

### 3. Blob identity
- Extracted `crates/fo3_gamebryo_core/src/extra_data.rs`: raw 483,067 bytes, CRLF count 10,651 (= LF count)
- Raw blob SHA-1: `57808190f8dd1e3685bd0128a13717162b4847ac`
- LF-normalized (472,416 bytes) blob SHA-1: `d4d7ab53ab5a1f07e6073a2a957da32900f74e0a` ✓ == ls-tree blob above

### 4. VM cargo check
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13) from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH (~/.cargo/bin shims absent, as briefed)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- **Exit code: 0**; Finished dev profile in 28.93s (log: `step2-scratch-ck-rehome-sl6/cargo-check.log`)
- Warnings: 3 diagnostic warnings total (5 `^warning` lines including 2 crate summary lines):
  - fo3_esm: unused import `Read` (records/image_space.rs:32), variable does not need `mut` (records/dial.rs:471) — 2 warnings
  - fo3_gamebryo_core: value assigned to `world` is never read (geometry.rs:907) — 1 warning
  - **In extra_data.rs: 0 warnings** (no mention of extra_data.rs in the log at all)

## Notes
- No code changes, no ledger edits, no flips, no pushes — read-only verification only.
- No tool result was flagged during this lane.
