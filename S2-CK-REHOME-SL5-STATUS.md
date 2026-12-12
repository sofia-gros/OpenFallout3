# S2-CK-REHOME-SL5 — STATUS / DELIVERABLE

Lane: S2-CK-REHOME-SL5 (VM-side cargo check, read-only; NO code changes, NO flips)
Target commit: 84f17a28bc632e82e5ef876115087e5de18e663d (w40, branch port/s2-w40)
Impl record: ~/workspace/openfallout3/S2-REHOME-SL5-STATUS.md
Claimed diff: crates/fo3_gamebryo_core/src/extra_data.rs +205/−0 only
Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl5/
Started: 2026-12-05 18:11 JST

## Verdict: PASS

cargo check -p fo3_gamebryo_core on the VM at the exact target commit succeeded (exit 0), with 0 warnings in extra_data.rs.

## Evidence chain

### Stage 1 — PC HEAD + diff stat (PASS)
Via ~/workspace/horizon-pc-setup/ssh-pc.sh (windowless), A:\Project\openfo3-s2-w40:
- `git rev-parse HEAD` = 84f17a28bc632e82e5ef876115087e5de18e663d (exact target)
- `git rev-parse --abbrev-ref HEAD` = port/s2-w40
- `git status --porcelain` = empty (clean)
- `git show --stat` / `git diff-tree --name-status -r`:
  - `84f17a2 S2-REHOME-SL5: re-home 7 SL-5 ctor rows onto int6 extra-data model (types 29/53/27/94/115/120/121, +5 tests)`
  - `crates/fo3_gamebryo_core/src/extra_data.rs | 205 +++++++++++++++++++++++++++++`
  - `1 file changed, 205 insertions(+)` — exactly the claimed file, +205/−0
  - `M  crates/fo3_gamebryo_core/src/extra_data.rs` only
- `git ls-tree <commit> crates/fo3_gamebryo_core/src/extra_data.rs`:
  - `100644 blob 01cf59b8b9ea01a31f4cd20134f35443105936c1`

### Stage 2 — Fetch / transfer / extraction (PASS)
- PC: `git archive -o A:/tmp/s2-ck-rehome-sl5.tar 84f17a28bc632e82e5ef876115087e5de18e663d` (FILE form, no PowerShell pipeline into tar)
  - PC SHA-256: F790D841C51E590E18104CCB426A692EDD181AA9DD2E252F7AFB74E1414B3FFA
  - PC length: 15,308,800 bytes
- scp (options inline + quoted, never in a variable) to VM scratch:
  `scp -o "ProxyCommand=..." -o BatchMode=yes -o ConnectTimeout=30 -o UserKnownHostsFile="/home/hatch/.ssh/known_hosts" -i "/home/hatch/.ssh/id_ed25519" metal@100.72.9.100:A:/tmp/s2-ck-rehome-sl5.tar .../step2-scratch-ck-rehome-sl5/s2-ck-rehome-sl5.tar`
  - scp exit 0; WAITED for background transfer completion before extracting
  - VM SHA-256: f790d841c51e590e18104ccb426a692edd181aa9dd2e252f7afb74e1414b3ffa — identical to PC
  - VM length: 15,308,800 bytes — identical
- Extraction (proven route): Python tarfile `next()` + `extractfile()` with per-member length checks, 64 KiB chunked reads
  - 518 members extracted, all length checks OK, exit 0
  - Tree: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl5/tree/

### Stage 3 — Blob identity (PASS)
Extracted `crates/fo3_gamebryo_core/src/extra_data.rs`:
- Raw: 483,155 bytes, 10,646 CRLF pairs; raw blob SHA-1 eff2dda858bcfa1264fca0a0783ee0330cb2cb41
- LF-normalized blob SHA-1 (sha1 of `blob <len>\0` + LF-normalized content):
  **01cf59b8b9ea01a31f4cd20134f35443105936c1**
- Commit ls-tree blob: **01cf59b8b9ea01a31f4cd20134f35443105936c1**
- Identical — PASS

### Stage 4 — cargo check (PASS)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock cargo check -p fo3_gamebryo_core`
  with `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-rehome-sl5/target`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH
- **Exit code: 0**
- Log: ~/workspace/openfallout3/step2-scratch-ck-rehome-sl5/cargo-check.log (`Finished dev profile in 23.23s`)
- Warnings:
  - Total actual warnings: **3** (grep `^warning` = 5 lines, including 2 crate summary lines)
    - fo3_esm: unused import `Read` (crates/fo3_esm/src/records/image_space.rs:32), unused `mut` (crates/fo3_esm/src/records/dial.rs:471) — 2 warnings
    - fo3_gamebryo_core: value assigned to `world` never read (crates/fo3_gamebryo_core/src/geometry.rs:907) — 1 warning
  - **In extra_data.rs: 0** (no log line mentions extra_data.rs)

## Stage log
- [x] Stage 0: early status written (Improvement #22)
- [x] Stage 1: PC HEAD + diff stat verified — exact commit, exact single file +205/−0
- [x] Stage 2: git archive -o → scp → SHA-256 PC↔VM identical → waited → extracted 518 members
- [x] Stage 3: blob identity — LF-normalized SHA-1 == ls-tree blob 01cf59b8…
- [x] Stage 4: cargo check exit 0, 3 total warnings, 0 in extra_data.rs
- [x] Stage 5: final verdict PASS

No code changes, no flips. No tool-result flags encountered.
