# S2-CK-REHOME-SL3 — VM cargo-check lane

- Lane: S2-CK-REHOME-SL3
- Started: 2026-12-05 17:52 JST
- Target commit: 6a988820243c25fa34b0bcf3c3ec23203668e871
- PC worktree: A:\Project\openfo3-s2-w39 (branch port/s2-w39, parent b791dd7)
- Scope: REHOME-SL3-IMPL +597/−0 in crates/fo3_gamebryo_core/src/extra_data.rs (16 re-homed mutator rows + 8 new tests)
- **Verdict: PASS**

## Steps — all complete
- [x] 1. PC HEAD + ls-tree blob SHA-1 for extra_data.rs
- [x] 2. git archive -o FILE form, size + SHA-256 on PC
- [x] 3. scp tar to VM scratch, SHA-256 verify match
- [x] 4. Extract, CRLF→LF-normalized blob SHA-1 == ls-tree blob
- [x] 5. cargo check -p fo3_gamebryo_core (flock, CARGO_BUILD_JOBS=2)
- [x] 6. Final PASS/FAIL report

## Evidence

### 1. PC HEAD / ls-tree
- `git rev-parse HEAD` = `6a988820243c25fa34b0bcf3c3ec23203668e871` — MATCHES target
- Log: `6a98882 S2 REHOME-SL3: re-home 16 mutator rows onto int6 extra-data model`, parent `b791dd7 INT-20: merge REHOME-SL12 (w38 cap eea9c8e, 39 rows)`
- `git ls-tree <commit> -- crates/fo3_gamebryo_core/src/extra_data.rs`:
  `100644 blob 66a4a2dd77a7cee7b169b80cb6a23f7e2af99266`

### 2. Archive (PC, `git archive -o A:\tmp\ck-rehome-sl3.tar <commit>`)
- Byte size: 15278080
- SHA-256 (PC): `96C5ABAF6B6FB593A6FC5116F45067055F13BE15854B64ADDF1344ECA196BE68`

### 3. Transfer (scp, one file, inline+quoted options)
- VM copy: `~/workspace/openfallout3/step2-scratch-ck-rehome-sl3/ck-rehome-sl3.tar`, 15278080 bytes
- SHA-256 (VM): `96c5abaf6b6fb593a6fc5116f45067055f13be15854b64addf1344eca196be68` — MATCHES PC

### 4. Extract + blob verification
- Extracted with system tar into `step2-scratch-ck-rehome-sl3/src/`
- extra_data.rs raw: 444568 bytes, 9807 CRLF pairs
- CRLF→LF-normalized blob SHA-1: `66a4a2dd77a7cee7b169b80cb6a23f7e2af99266` — EQUALS ls-tree blob

### 5. cargo check
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH
- **Exit code: 0**
- Duration: 24 s (cargo reported 24.14 s)
- Log: `step2-scratch-ck-rehome-sl3/cargo-check.log`
- Warning census: 3 actual warnings total, all pre-existing and outside the target file:
  - fo3_esm: 2 warnings (`records/image_space.rs:32` unused import `Read`; `records/dial.rs:471` unused `mut`)
  - fo3_gamebryo_core: 1 warning (`geometry.rs:907` value assigned to `world` never read)
  - **extra_data.rs warnings: 0** (no occurrence of `extra_data.rs` in the log) — as expected

## Notes
- No code changes, no flips. Local verification only; no pushes / GitHub writes.
- No flagged tool results encountered.
