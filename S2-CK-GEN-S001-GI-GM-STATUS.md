# S2-CK-GEN-S001-GI-GM — VM cargo-check pre-check

- Lane: S2-CK-GEN-S001-GI-GM
- Target: GEN-S001-GI-GM @ 5395d449ece9a8423b63f1de646b1526e0acbbff, branch port/s2-w27
- Slice: S001 clusters G-I…G-M (30 rows)
- Crate: fo3_gamebryo_core (`cargo check -p fo3_gamebryo_core`)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gi-gm/
- Started: 2026-12-05 16:38 JST — DONE 2026-12-05 16:40 JST
- Machine: VM only (cargo check, flock rule). No code changes, no flips, no pushes.
- Pre-auth noted: git/build/test on project worktrees pre-authorized; local only, no pushes; execution-risk flags on own output = note & continue. (No such flag blocked this lane.)

## Verdict: PASS

- **cargo check exit code: 0**
- **Warnings: 0** (0 `warning` lines, 0 errors in the full log — so 0 warnings in the changed file extra_data.rs, as expected)
- **Blob identity: PROVEN** (see below)

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH), in A:\Project\openfo3-s2-w27:
   - `git rev-parse HEAD` = 5395d449ece9a8423b63f1de646b1526e0acbbff, branch `port/s2-w27`
   - Commit subject: "S001 GEN GI-GM: triple copy-out/set-or-create, type-only and 3-arg ctors, direct cast-compares (30 rows)"
   - `git archive --format=tar -o A:\tmp\s2-ck-gen-s001-gi-gm.tar 5395d449ece9a8423b63f1de646b1526e0acbbff`
   - Tar on PC: 10,434,560 bytes, SHA-256 E3A5871BCE1C8790FB54BE26DD86439D8F776D0A4855DB1452986633DE09BBA3
2. scp that ONE named file (options inline and quoted, never in a shell variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gi-gm/s2-ck-gen-s001-gi-gm.tar
   - scp exit 0; transfer waited to full completion before extracting.
   - VM size: 10,434,560 bytes
   - VM SHA-256: e3a5871bce1c8790fb54be26dd86439d8f776d0a4855db1452986633de09bba3 — **MATCHES PC**
3. Extracted on VM to: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gi-gm/tree/

## Blob-identity proof (extra_data.rs)

- PC git blob @5395d44 for `crates/fo3_gamebryo_core/src/extra_data.rs`:
  `git rev-parse 5395d449ece9a8423b63f1de646b1526e0acbbff:crates/fo3_gamebryo_core/src/extra_data.rs` = **1a7116a015d8432e4fa9c512d5f744239b391513**
- Extracted file: raw length 140,253 bytes, 2,881 CRLF line endings (git archive emits CRLF, as brief noted).
  - Raw git-blob SHA-1 (CRLF as-is): c4dabaa5b7715b8ea7dbb6eda634b7e401f50bb8
  - **LF-normalized git-blob SHA-1: 1a7116a015d8432e4fa9c512d5f744239b391513 — EXACT MATCH** with the PC git blob. Difference is line endings only.

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gi-gm/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-gen-s001-gi-gm/target \
  cargo check -p fo3_gamebryo_core
```

Toolchain (VM): cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from the rustup toolchain dir bin on PATH (~/.cargo/bin shims absent on this VM, per brief).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: none. Warnings: **0** (whole log, dependencies included).
- cargo finished in 16.77s.
- Full log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-gi-gm/cargo-check.log

## Cleanup

- Target dir (51M) removed after the check.
- Kept in scratch: s2-ck-gen-s001-gi-gm.tar, cargo-check.log, extracted tree/.
