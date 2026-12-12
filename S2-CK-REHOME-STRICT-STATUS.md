# S2-CK-REHOME-STRICT — VM cargo-check lane

## VERDICT: PASS

- Scope: STRICT-CTOR re-home implementation @ b8c1e9fb35703d0dd70b96fc0571c974a0b74240 on port/s2-w37 (stacked on 23d1ba9)
- Changed file (only, per task): crates/fo3_gamebryo_core/src/extra_data.rs
- Task: PC git archive → single tar → scp to VM scratch → SHA-256 verify both sides → extract → blob-identity proof (CRLF-normalized blob SHA-1 vs git ls-tree blob) → flock cargo check -p fo3_gamebryo_core (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, rustc/cargo 1.99.1 from rustup toolchain dir)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-strict/
- No code changes, no flips. Local only, no pushes.
- Pre-authorization noted: git/builds/tests on project worktrees pre-authorized (2026-11-26 / 2026-12-04). No execution-risk flag encountered.

## Stages
- [x] Status file created (early)
- [x] PC: verify worktree / archive commit b8c1e9f, get ls-tree blob
- [x] Transfer tar, SHA-256 both sides
- [x] Extract + blob-identity proof
- [x] cargo check
- [x] Verdict

## Evidence

### PC source
- PC worktree A:\Project\openfo3-s2-w37 HEAD = b8c1e9fb35703d0dd70b96fc0571c974a0b74240 (matches target commit)
- Commit subject: "Re-home 26 strict entry constructors onto the int6 extra data model"; parent 23d1ba9
- `git ls-tree b8c1e9fb35703d0dd70b96fc0571c974a0b74240 -- crates/fo3_gamebryo_core/src/extra_data.rs`:
  `100644 blob b1184ebb43547c7f12733bd75b0c3800e37cf725  crates/fo3_gamebryo_core/src/extra_data.rs`

### Transfer (single tar, git archive)
- PC: `git archive --format=tar -o A:\tmp\ck-rehome-strict.tar b8c1e9fb35703d0dd70b96fc0571c974a0b74240`
- PC SHA-256: B7B358248560712A07236C1EC90A8F6A88C10953CC485BE48F19742EACF8570B, size 15134720 bytes
- scp (options inline/quoted, single file) completed exit 0; waited for full completion before extracting
- VM SHA-256: b7b358248560712a07236c1ec90a8f6a88c10953cc485be48f19742eacf8570b, size 15134720 bytes — MATCHES PC

### Extract + blob-identity proof
- Extracted via python tarfile.next() + extractfile(), per-member length checks, 64 KiB chunked reads: 516 members, no length mismatch
- Extracted extra_data.rs raw size: 327548 bytes (CRLF form, raw blob SHA-1 c13426c849ed2f2899ee785ef3b1ea9aa17994b1)
- CRLF-normalized (CRLF→LF) size: 320254 bytes
- CRLF-normalized blob SHA-1: b1184ebb43547c7f12733bd75b0c3800e37cf725 — EQUALS git ls-tree blob b1184ebb43547c7f12733bd75b0c3800e37cf725 ✅

### cargo check (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-rehome-strict/target cargo check -p fo3_gamebryo_core`
- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
- Exit code: 0
- Duration (cargo): Finished dev profile in 26.96s
- Log: ~/workspace/openfallout3/step2-scratch-ck-rehome-strict/cargo-check.log
- Warnings total: 3 individual warnings (5 lines matching `^warning` including 2 crate summary lines)
  - fo3_esm: unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32
  - fo3_esm: variable does not need to be mutable in crates/fo3_esm/src/records/dial.rs:471
  - fo3_gamebryo_core: value assigned to `world` is never read in crates/fo3_gamebryo_core/src/geometry.rs:907
- Warnings in changed file extra_data.rs: 0 ✅ (expected 0; no warning references extra_data.rs)
