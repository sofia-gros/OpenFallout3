# S2-CK-GEN-S001-GH — VM cargo-check pre-check

- Lane: S2-CK-GEN-S001-GH
- Target: GEN-S001-GH-IMPL @ 171e008bc59f755d65382f1ac9ce9baee28dbc40, branch port/s2-w27
- Slice: S001 cast-compare G-H1+G-H2
- Crate: fo3_gamebryo_core (`cargo check -p fo3_gamebryo_core`)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gh/
- Started: 2026-12-05 16:28 JST — DONE 2026-12-05 16:3x JST
- Machine: VM only (cargo check, flock rule). No code changes, no flips, no pushes.
- Pre-auth noted: git/build/test on project worktrees pre-authorized; local only, no pushes; execution-risk flags on own output = note & continue. (No such flag blocked this lane.)

## Verdict: PASS

- **cargo check exit code: 0**
- **Warnings: 0** (0 `warning` lines, 0 errors in the full log)
- **Blob identity: PROVEN** (see below)

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH), in A:\Project\openfo3-s2-w27:
   - `git rev-parse HEAD` = 171e008bc59f755d65382f1ac9ce9baee28dbc40, branch `port/s2-w27`
   - Commit subject: "Add S001 cast-compare family (G-H1/G-H2) to extra_data"
   - `git archive --format=tar -o A:\tmp\s2-ck-gen-s001-gh.tar 171e008bc59f755d65382f1ac9ce9baee28dbc40`
   - Tar on PC: 10,414,080 bytes, SHA-256 BE9BCE8A824189A2E30298E5A92CAE414C54978F5DDE88A79CC11111F188ACF0
2. scp that ONE named file (options inline and quoted, never in a shell variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gh/s2-ck-gen-s001-gh.tar
   - scp exit 0; transfer waited to full completion before extracting.
   - VM size: 10,414,080 bytes
   - VM SHA-256: be9bce8a824189a2e30298e5a92cae414c54978f5dde88a79cc11111f188acf0 — **MATCHES PC**
3. Extracted on VM to: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gh/tree/

## Blob-identity proof (extra_data.rs)

- PC git blob @171e008 for `crates/fo3_gamebryo_core/src/extra_data.rs`:
  `git rev-parse 171e008:crates/fo3_gamebryo_core/src/extra_data.rs` = **89bc0e9e29d354b88c32de7e0e37885b126c4f02**
- Extracted file: raw length 110,559 bytes, 2,243 CRLF line endings (git archive emits CRLF, as brief noted).
  - Raw git-blob SHA-1 (CRLF as-is): bfbfc4ecab56a125e05f6a76a77b8d0b62892333
  - **LF-normalized git-blob SHA-1: 89bc0e9e29d354b88c32de7e0e37885b126c4f02 — EXACT MATCH** with the PC git blob. Difference is line endings only.

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gh/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-gen-s001-gh/target \
  cargo check -p fo3_gamebryo_core
```

Toolchain (VM): cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from the rustup toolchain dir bin on PATH (~/.cargo/bin shims absent on this VM, per brief).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: none. Warnings: **0** (whole log, dependencies included).
- cargo finished in 21.30s.
- Full log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gh/cargo-check.log

## Cleanup

- Target dir (51M) removed after the check.
- Kept in scratch: s2-ck-gen-s001-gh.tar, cargo-check.log, extracted tree/.
