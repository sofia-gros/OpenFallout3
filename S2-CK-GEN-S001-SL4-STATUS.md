# S2-CK-GEN-S001-SL4 — VM cargo-check lane

- Lane: S2-CK-GEN-S001-SL4
- Started: 2026-12-05T08:41:32Z (17:41 JST)
- Scope: verify commit 93d81b4520641c250ee3bb93d22d1270db415df1 on PC worktree A:\Project\openfo3-s2-w27 (branch port/s2-w27, parent b90c0b1) — GEN-S001-SL4-IMPL: +391 lines in crates/fo3_gamebryo_core/src/extra_data.rs (15 cast-compare rows + 20 new tests)
- Machine: VM cargo check (flock, CARGO_BUILD_JOBS=2); PC only for git archive via ssh-pc.sh
- Verdict: **PASS**

## Step 1 — PC HEAD + ls-tree
- PC HEAD: `93d81b4520641c250ee3bb93d22d1270db415df1` — MATCHES expected commit
- Branch: `port/s2-w27`
- `git ls-tree 93d81b4520641c250ee3bb93d22d1270db415df1 -- crates/fo3_gamebryo_core/src/extra_data.rs`:
  `100644 blob 7eb334700942fcad186baf39d3461077f6316d53  crates/fo3_gamebryo_core/src/extra_data.rs`

## Step 2 — git archive (PC, FILE form `git archive -o`)
- File: `A:\tmp\s2ck-sl4.tar` for commit 93d81b4520641c250ee3bb93d22d1270db415df1
- Byte size (PC): 10557440
- SHA-256 (PC): 88FC0DC96526EC5E7361ABE1DDEA4CCC752342ABC39E094F240015A5E0916D9D

## Step 3 — scp to VM + SHA-256 verify
- VM copy: `~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl4/s2ck-sl4.tar`
- Byte size (VM): 10557440
- SHA-256 (VM): 88fc0dc96526ec5e7361abe1ddea4ccc752342abc39e094f240015a5e0916d9d
- Verify: **MATCH** (PC vs VM, before extracting). scp options inline+quoted; no key material read/copied.

## Step 4 — Extract + blob verify
- Extracted with system tar into `step2-scratch-ck-gen-s001-sl4/tree/`
- Extracted `extra_data.rs`: 262546 bytes raw, contains CRLF
- CRLF→LF-normalized git blob SHA-1 (hash-object semantics): `7eb334700942fcad186baf39d3461077f6316d53`
- Expected ls-tree blob: `7eb334700942fcad186baf39d3461077f6316d53`
- Verify: **MATCH**

## Step 5 — cargo check (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl4/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin`
- Exit code: **0**
- Duration: 18 s wall (cargo: Finished dev profile in 17.81s)
- Warning census: **total warnings = 0**; warnings mentioning `extra_data.rs` = **0** (expected 0 — met)
- Log: `~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl4/cargo-check.log`

## Notes
- No code changes, no flips. Local verification only; no pushes / GitHub writes.
- First cargo-check attempt failed with exit 127 only because `/usr/bin/time` is absent on this VM (wrapper, not cargo); re-ran without it and cargo passed cleanly as above.
- Owner pre-authorization on file: git/build/test on project worktrees authorized (2026-11-26 standing + 2026-12-04 23:33 JST order).
