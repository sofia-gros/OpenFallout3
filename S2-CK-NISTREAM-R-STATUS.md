# S2-CK-NISTREAM-R — VM compile pre-check re-run of NISTREAM w13 @ 34c58c4 (NEW PROTOCOL)

Lane: S2-CK-NISTREAM-R (VM compile pre-check only; NO PC builds/tests,
NO code changes, NO commits, NO pushes, NO tests, NO flips).
Crate: fo3_nif. Worktree: A:\Project\openfo3-s2-w13.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Prior records

- Prior check (S2-CK-BATCH-A, NISTREAM section): w13 @ c7f8635,
  CHECK-FAIL, exit 101, exactly 1 error — E0308 at
  crates/fo3_nif/src/stream.rs:1132:53 (`top_level_objects.get(index)`,
  expected `usize`, found `u32`), plus 1 unused-dependency warning.
- Fix record (S2-W2-NISTREAM-FIX3): commit 34c58c4, 1 line —
  `get(index)` → `get(index as usize)` at stream.rs:1132.
- Re-audit: S2-RA-NISTREAM-R2 CONFIRMED the S2-RA-NISTREAM-R PASS
  stands for w13 @ 34c58c4 (see STEP2-STATUS.md Per-file state).

## Route (proven route per S2-CK-MOPP-STATUS.md)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless):
   in A:\Project\openfo3-s2-w13:
   - `git rev-parse HEAD` = 34c58c4bddb7555cea53701938673dfd9641294c
     (commit 34c58c4, as expected after FIX3)
   - `git status --porcelain` = empty (clean tree)
   - `git archive --format=tar -o A:\tmp\s2-archive-w13-r.tar HEAD`
   - tar on PC: 10,127,360 bytes, SHA-256
     CA6D31F89329337FC540F6AD8AAD5DD868391DF1D3A2959F68F47520F860350E
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-nistream-r/s2-archive-w13-r.tar
   - VM size: 10,127,360 bytes
   - VM SHA-256: ca6d31f89329337fc540f6ad8aad5dd868391df1d3a2959f68f47520f860350e
     (matches the PC hash)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-nistream-r/tree/
   (fix confirmed present in the extracted tree: stream.rs:1132 reads
   `self.top_level_objects.get(index as usize).cloned()`)
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-nistream-r/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-nistream-r/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_nif
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup default
toolchain 1.99.1-x86_64-unknown-linux-gnu under ~/workspace/.rustup.
PC batch results remain authoritative.

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (verbatim count: 0 lines matching `^error` in the log;
  the prior E0308 at stream.rs:1132:53 is gone).
- Warnings: **0** (verbatim count: 0 lines matching `^warning` in the
  log; the prior unused-dependency warning for `fo3_gamebryo_core`
  was not emitted in this run).
- Log tail verbatim:

```
    Checking fo3_gamebryo_core v0.1.0 (/home/hatch/workspace/openfallout3/step2-scratch-ck-nistream-r/tree/crates/fo3_gamebryo_core)
    Checking fo3_nif v0.1.0 (/home/hatch/workspace/openfallout3/step2-scratch-ck-nistream-r/tree/crates/fo3_nif)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.18s
```

- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-nistream-r/logs/check-w13-fo3_nif.log
- Duration: 18.18s of cargo time.

## Verdict

**CHECK-PASS (exit 0, 0 errors, 0 warnings)** — the w13 NISTREAM stack
at 34c58c4 type-checks on the VM. Combined with the S2-RA-NISTREAM-R /
S2-RA-NISTREAM-R2 element PASS on record for this exact HEAD, NISTREAM
is **batch-ready** for a PC batch slot. No rows were flipped in this
lane; the flip rests on the coordinator's batch build/test.

## Cleanup

- Target dir was 59M; removed after the check.
- Kept in scratch: s2-archive-w13-r.tar, logs/check-w13-fo3_nif.log,
  extracted tree/.

No execution-risk flag interrupted this lane. No PC builds were run,
no code was changed, nothing was committed or pushed.
