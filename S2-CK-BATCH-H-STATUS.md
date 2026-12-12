# S2-CK-BATCH-H status — VM compile pre-check of TESCORE w14 stack (NEW PROTOCOL)

Lane: S2-CK-BATCH-H (VM compile pre-check only, owner protocol
2026-12-05 00:39 JST). NO PC builds, NO code fixes, no commits, no pushes.
Scoped element re-audit already done in S2-RA-TESCORE-R: PASS on all rows
except 00449210 (open owner arbitration — see STEP2-STATUS.md; it does not
block this check). Scope ONLY: does the w14 TESCORE stack type-check,
including test code (`--all-targets`)? The flip scope for any later batch
verdict excludes row 00449210.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w14 run
   `git archive --format=tar -o A:\tmp\s2-archive-w14.tar HEAD`
   - `git rev-parse HEAD` = 1b77ea779f152e7da286ac0bef2e2df4ef517dc0
     (commit 1b77ea7, as expected; `git status --porcelain` empty;
     source only, no .git)
   - tar on PC: 10,178,560 bytes
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-batch-h/s2-archive-w14.tar
   - VM size: 10,178,560 bytes (matches PC)
   - SHA-256: 03c20dd4a42903d8779898b3b3b3a5d32848644d3d5e9c59488b2181efed4b9a
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-batch-h/tree/

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-batch-h/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-batch-h/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_esm --all-targets
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

Note: the first foreground attempt was interrupted by a service restart
before cargo produced any output (empty log, no cargo process, lock
free); the check was re-run once in the background and completed
normally. No project output was flagged.

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: none (0 error lines in the log). The lib AND the test code
  (lib tests + tests/real_esm_test.rs under --all-targets) type-check.
- Warnings: 4 distinct:
  - fo3_esm (lib): unused import `Read`
    (crates/fo3_esm/src/records/image_space.rs:32); variable does not
    need to be mutable (crates/fo3_esm/src/records/dial.rs:471)
  - fo3_esm (lib test): variable does not need to be mutable
    (crates/fo3_esm/src/form_runtime.rs:1643)
  - fo3_esm (test "real_esm_test"): unused variable `marker_id`
    (crates/fo3_esm/tests/real_esm_test.rs:433)
- Cargo summary: `Finished dev profile [unoptimized + debuginfo]
  target(s) in 25.27s`.
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-batch-h/cargo-check.log
  (includes the EXIT:0 line appended by the lane).

## Verdict

**CHECK-PASS (exit 0)** — the w14 TESCORE stack at 1b77ea7 type-checks
on the VM for crate fo3_esm, all targets included. Combined with the
S2-RA-TESCORE-R element PASS, TESCORE is **batch-ready** for a PC batch
slot, **with the flip scope excluding row 00449210** (open owner
arbitration: Arbitration A FAIL on the open_file version-fixup tail;
that row stays unflipped regardless of this check). The row flips still
rest on the coordinator's batch `cargo test -p fo3_esm` on w14 @ 1b77ea7.

## Cleanup

- Target dir was 103M; removed after the check per brief.
- Kept in scratch: s2-archive-w14.tar, cargo-check.log, extracted tree/ (11M).
- No code was fixed in this lane; PC worktree untouched except the
  git archive / rev-parse / status reads.
