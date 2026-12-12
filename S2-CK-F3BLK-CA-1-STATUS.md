# S2-CK-F3BLK-CA-1 status — VM cargo check pre-check for F3BLK-CA-1

Lane: S2-CK-F3BLK-CA-1 (VM-side only, independent confirmation)
Target commit: b039100244fd9b4ff8fefc31e1a66885c9db55b1 on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05, parent 37e53e8)
State: **DONE 2026-12-05 — verdict: CHECK-PASS.**
No ledger flips, no PC builds/tests, local only, no pushes.

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   - `git rev-parse HEAD` = b039100244fd9b4ff8fefc31e1a66885c9db55b1 (exactly the named commit; HEAD had NOT advanced past it)
   - branch `port/s2-w05`; `git status --porcelain` empty (clean)
   - `git log -1 --format=%H_%P b039100...` parent = 37e53e82d6153916510f06eedaad8f69ec6c433b (37e53e8, as expected)
   - `git archive --format=tar -o A:\tmp\s2-ck-f3blk-ca-1.tar b039100244fd9b4ff8fefc31e1a66885c9db55b1`
   - PC tar: 10,076,160 bytes; PC SHA-256 (certutil): be41165408230ffd3a764402e5e2365f7243a2220ab60e50dfa754d00a6359a9
     (also identical to the tar hash the implementation lane reported for b039100)
2. scp that ONE named file (options inline and quoted, never in a shell variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-1/s2-ck-f3blk-ca-1.tar
   - Transfer waited to completion (scp exit 0) before extracting.
   - VM size: 10,076,160 bytes
   - VM SHA-256: be41165408230ffd3a764402e5e2365f7243a2220ab60e50dfa754d00a6359a9 — **MATCHES PC side exactly (yes)**
3. Extracted on VM to ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-1/tree/
   (spot check: crates/fo3_ui/src/setting_collection.rs present, the F3BLK-CA-1 module)

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-1/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-1/target \
  cargo check -p fo3_ui
```

Toolchain (VM): cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13), from the rustup toolchain dir (~/.cargo/bin shims absent on this VM, as briefed).

## Result

- **Exit code: 0 — PASS**
- Errors: **0** (no `error` lines in the log)
- Warnings: **2 distinct warnings, both in the untouched fo3_esm dependency; 0 warnings in fo3_ui**
  - 1× unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32
  - 1× variable does not need to be mutable — crates/fo3_esm/src/records/dial.rs:471
  - (the log's third `warning:` line is cargo's summary: `fo3_esm (lib) generated 2 warnings`)
- This exactly confirms the implementation lane's reported baseline.
- Cargo time: Finished dev profile in 17.73s.
- Full log: ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-1/cargo-check.log

## Verdict

**PASS** — independent VM confirmation: commit b039100 type-checks with `cargo check -p fo3_ui`, exit 0, 0 errors, fo3_ui zero warnings, only the 2 pre-existing fo3_esm warnings. No ledger rows flipped by this lane.

## Cleanup

- Target dir (82M) removed after the check.
- Kept in scratch: s2-ck-f3blk-ca-1.tar, cargo-check.log, extracted tree/.
