# S2-CK-BATCH-C status — VM compile pre-check (NEW PROTOCOL)

Lane: S2-CK-BATCH-C (VM compile pre-check, owner protocol 2026-12-05 00:39 JST).
Scope ONLY: do the two stacks type-check on the VM under the flock rule?
Element re-audits already PASSed (ANIMCTL: S2-RA-ANIMCTL-R; NIGEOMETRYDATA:
S2-RA-NIGEOMETRYDATA-R). No code fixes, no commits, no pushes, no PC builds.

State: **DONE 2026-12-05 — both items CHECK-PASS (batch-ready).**

## Route (per item, sequential)

PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH): in the
item's worktree run `git archive --format=tar -o A:\tmp\s2-archive-wNN.tar HEAD`
after verifying `git rev-parse HEAD` and a clean `git status --porcelain`;
scp that ONE named file (options inline and quoted, never in a shell
variable) to the VM scratch; extract on the VM; run the check under the
flock rule:

```
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=<per-item target dir in scratch> \
  $HOME/workspace/.cargo/bin/cargo check -p <crate>
```

Toolchain (VM): cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1
(58cf8f9c3 2026-10-13), VM rustup default 1.99.1-x86_64-unknown-linux-gnu
under ~/workspace/.rustup.

Scratch: ~/workspace/openfallout3/step2-scratch-ck-batch-c/
(tars + extracted trees + logs kept; both target dirs removed at the end:
w21 target was 322M, w28 target was 50M).

## Item 1 — ANIMCTL (w21 @ f5705c0, crate fo3_render)

- PC worktree A:\Project\openfo3-s2-w21: `git rev-parse HEAD` =
  f5705c028634073b443047adeafb784b74c4b106 (matches f5705c0), tree clean.
- Archive: A:\tmp\s2-archive-w21.tar, 10,147,840 bytes on PC and on VM.
  SHA-256 (VM copy): 294f874d1758ef4131f02e94aa37adad901d10cc9b7f36fe979ef0d1ed85407d
- Extracted to: step2-scratch-ck-batch-c/w21/src/
- Check: `cargo check -p fo3_render`
  - **Exit code: 0 — CHECK-PASS**
  - Errors: none.
  - Warnings: fo3_render (lib) generated 10 warnings; dependency
    fo3_esm (lib) generated 2 warnings. Log summary lines only counted;
    no errors in the log.
  - Cargo time: finished in 1m 29s.
  - Log: step2-scratch-ck-batch-c/logs/check-w21-fo3_render.log
    (exit recorded in logs/exit-w21.txt)
- Verdict: **CHECK-PASS — ANIMCTL is batch-ready** for a PC fo3_render
  batch slot (combined with the S2-RA-ANIMCTL-R element PASS).

## Item 2 — NIGEOMETRYDATA (w28 @ 796eb30, crate fo3_gamebryo_core)

- PC worktree A:\Project\openfo3-s2-w28: `git rev-parse HEAD` =
  796eb304558be4ea922f71b5a51bdd9cf43d201b (matches 796eb30), tree clean.
- Archive: A:\tmp\s2-archive-w28.tar, 10,127,360 bytes on PC and on VM.
  SHA-256 (VM copy): 57c41acb753a45d3f82d879d904a03617163a18895b1b6621e1a3e4190d56d27
- Extracted to: step2-scratch-ck-batch-c/w28/src/
- Check: `cargo check -p fo3_gamebryo_core`
  - **Exit code: 0 — CHECK-PASS**
  - Errors: none.
  - Warnings: 0.
  - Cargo time: finished in 16.40s (after dependency checks).
  - Log: step2-scratch-ck-batch-c/logs/check-w28-fo3_gamebryo_core.log
    (exit recorded in logs/exit-w28.txt)
- Verdict: **CHECK-PASS — NIGEOMETRYDATA is batch-ready** for a PC
  fo3_gamebryo_core batch slot (combined with the
  S2-RA-NIGEOMETRYDATA-R element PASS).

## Cleanup

- Removed both per-item target dirs (322M + 50M).
- Kept in scratch: s2-archive-w21.tar, s2-archive-w28.tar, extracted
  trees w21/src and w28/src, logs/ (check logs + exit files).
  Scratch total after cleanup: 40M.
