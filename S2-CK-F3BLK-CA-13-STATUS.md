# S2-CK-F3BLK-CA-13 — VM cargo-check pre-check of F3BLK-CA-13 slice

- Lane: S2-CK-F3BLK-CA-13 (fo3_ui, w05 lineage)
- Date: 2026-12-05 (JST)
- Verdict: **CHECK-PASS**

## Provenance / transfer

- PC worktree: `A:\Project\openfo3-s2-w05`
- PC HEAD confirmed (read-only git via ssh-pc.sh): `3461ff13abe6d5aa6dafece05a27cb7d170f24a1` — matches brief exactly.
- PC `git archive --format=tar` of that commit → `A:\tmp\ck-ca13-3461ff1.tar` (10,240,000 bytes)
  - PC SHA-256: `C8FED0EAFB4B27AF489024345248EB703F050D0068EB8F35E140A4002EE3DADF`
- Single-file scp to VM scratch `~/workspace/openfallout3/step2-scratch-ck-ca-13/ck-ca13-3461ff1.tar` (scp options inline + quoted, never in a shell variable); transfer waited to completion.
  - VM SHA-256: `c8fed0eafb4b27af489024345248eb703f050d0068eb8f35e140a4002ee3dadf` — **PC hash = VM hash ✓** before extracting.
- Extracted to `~/workspace/openfallout3/step2-scratch-ck-ca-13/src/`.

## VM check (flock rule)

- `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` in scratch.
- cargo/rustc 1.99.1 from rustup toolchain dir `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH.

### cargo check -p fo3_ui
- Exit 0, Finished dev profile in 26.75s.
- 2 warnings, both pre-existing in the `fo3_esm` dependency (unused import `Read` in `records/image_space.rs:32`; unused `mut` in `records/dial.rs:471`). No warnings/errors in fo3_ui itself.

### cargo test -p fo3_ui (full suite)
- Exit 0.
- Unit tests: **64 passed / 0 failed**
- `golden_formulas`: **1 passed / 0 failed**
- `golden_real_data`: **2 passed / 0 failed**
- Doc-tests: 0
- **Total: 67 passed / 0 failed** — exactly the expected count (65 at 81238ee + CA-13's 2 new tests; breakdown 64 + 1 + 2 as briefed).

## Scope compliance

- No code edits, no ledger flips, no PC builds/tests. VM-only check of the archived snapshot.
