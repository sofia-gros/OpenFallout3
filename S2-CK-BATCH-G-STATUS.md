# S2-CK-BATCH-G status — VM compile pre-check of DAMAGE w06 @ 8803869 (NEW PROTOCOL)

Lane: S2-CK-BATCH-G (VM compile pre-check only, owner protocol
2026-12-05 00:39 JST). NO PC builds, NO code fixes, no commits, no pushes.
Element re-audit already PASSed in S2-RA-DAMAGE-R
(see S2-RA-DAMAGE-R-STATUS.md). Scope ONLY: does the w06 DAMAGE stack
type-check, including the ported golden TEST code (`--all-targets`)?

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Route

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w06 run
   `git archive --format=tar -o A:\tmp\s2-archive-w06.tar HEAD`
   - `git rev-parse HEAD` = 8803869932b6ffc1d1f29e3966b6455992357ee4
     (commit 8803869, as expected; tree CLEAN; source only, no .git)
   - tar on PC: 10,065,920 bytes
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-batch-g/s2-archive-w06.tar
   - VM size: 10,065,920 bytes
   - SHA-256: 4fe3b11e3d4c7e1641881b2341b92c50cac7447eb34bb447db141d3aa7601bee
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-batch-g/tree/
   (crates/fo3_combat/tests/ contains golden_real_data.rs,
   golden_gen.py, golden_vats.tsv, golden_paper_damage.tsv)

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-batch-g/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-batch-g/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_combat --all-targets
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: none (0 error lines in the log). The lib AND the ported
  golden test code (golden_real_data.rs under --all-targets) type-check.
- Warnings: 3 distinct (plus 1 duplicate on the lib-test target):
  - fo3_esm (dependency): unused import `Read`
    (crates/fo3_esm/src/records/image_space.rs:32); variable does not
    need to be mutable (crates/fo3_esm/src/records/dial.rs:471)
  - fo3_combat: value assigned to `ammo_chance` is never read
    (crates/fo3_combat/src/hit.rs:215)
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-batch-g/cargo-check.log
- Duration: cargo finished in 21.13s (wall ~2m incl. lock/index/deps).

## Verdict

**CHECK-PASS (exit 0)** — the w06 DAMAGE stack at 8803869 type-checks
on the VM, golden tests included. Combined with the S2-RA-DAMAGE-R
element PASS, DAMAGE is **batch-ready** for a PC batch slot (the S011
row flip still rests on the coordinator's batch `cargo test
-p fo3_combat` on w06 @ 8803869).

## Cleanup

- Target dir was 82M; removed after the check per brief.
- Kept in scratch: s2-archive-w06.tar, cargo-check.log, extracted tree/.
