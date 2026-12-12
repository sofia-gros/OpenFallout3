# S2-CK-BATCH-A — VM compile pre-check (NEW PROTOCOL, owner 2026-12-05 00:39 JST)

Lane: S2-CK-BATCH-A (VM only; NO PC builds, NO code fixes, NO commits, NO pushes).
Method per item, sequentially, one at a time under the flock:
PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless) `git archive --format=tar -o A:\tmp\s2-archive-wNN.tar HEAD`
in the item's worktree (HEAD + clean tree verified first) → scp that ONE named
file to scratch (scp options inline and quoted on every call) → extract into a
per-item directory → `flock -w 1800 ~/workspace/.cargo-build.lock env
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<per-item target dir in scratch> cargo check -p <crate>`.

Scratch: ~/workspace/openfallout3/step2-scratch-ck-batch-a/ (tars + extracted
trees + logs kept; the three per-item target dirs — 186M / 56M / 321M — were
deleted at the end).
Logs: step2-scratch-ck-batch-a/logs/check-w18-fo3_physics.log,
check-w13-fo3_nif.log, check-w25-fo3_render.log.

Toolchain note: no cargo was on PATH in this lane's VM session, so a scratch
rustup install was used (RUSTUP_HOME=~/workspace/.rustup-vm,
CARGO_HOME=~/workspace/.cargo-vm, minimal profile): cargo 1.100.1
(3acc79c0c 2026-11-05). Other CK lanes recorded VM cargo/rustc 1.99.1; the
checks below are mechanical-error pre-filters only and PC batch results
remain authoritative, but the version difference is disclosed here.

## 1. HKPWORLD — w18 @ 1f0d843, crate fo3_physics — CHECK-PASS

- Worktree: A:\Project\openfo3-s2-w18, HEAD verified
  1f0d843c80900eb9711351aa51ac1e6e4f63da55, clean tree.
- Archive: A:\tmp\s2-archive-w18.tar, 10,168,320 bytes, SHA-256
  34cf5ce05fa47cf31de8c2f845e92aac6bf4361b2afb5912c0393f1cb29d31d2.
- Command: cargo check -p fo3_physics (target
  step2-scratch-ck-batch-a/target-w18, since removed).
- **Exit code: 0.** Finished `dev` profile in 1m 22s; 0 errors.
  Verdict: **CHECK-PASS = batch-ready** (fo3_physics batch).

## 2. NISTREAM — w13 @ c7f8635, crate fo3_nif — CHECK-FAIL

- Worktree: A:\Project\openfo3-s2-w13, HEAD verified
  c7f8635ca71a472fe766afab9b690eec33691f35, clean tree.
- Archive: A:\tmp\s2-archive-w13.tar, 10,127,360 bytes, SHA-256
  39a36ec5e4d3919b722fb8387fd77291fa108f085c41a1014f9f1d8c44c8f06e.
- Command: cargo check -p fo3_nif (target
  step2-scratch-ck-batch-a/target-w13, since removed).
- **Exit code: 101.** Exactly 1 error. **The previously unlocated E0308
  (the 6th error in S2-V-NISTREAM, which S2-W2-NISTREAM-FIX2 could not
  locate) DOES appear, and is the only remaining error** — the other 5
  verifier errors are gone. Full span verbatim:

```
error[E0308]: mismatched types
    --> crates/fo3_nif/src/stream.rs:1132:53
     |
1132 |             let object = self.top_level_objects.get(index).cloned();
     |                                                 --- ^^^^^ expected `usize`, found `u32`
     |                                                 |
     |                                                 arguments to this method are incorrect
     |
note: method defined here
    --> crates/fo3_nif/src/stream.rs:387:12
     |
 387 |     pub fn get(&self, index: usize) -> Option<&T> {
     |            ^^^        ------------
help: you can convert a `u32` to a `usize` and panic if the converted value doesn't fit
     |
1132 |             let object = self.top_level_objects.get(index.try_into().unwrap()).cloned();
     |                                                          ++++++++++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `fo3_nif` (lib) due to 1 previous error
```

(One warning also emitted: unused dependency `fo3_gamebryo_core` in
crates/fo3_nif/Cargo.toml:7 — warning only, not an error.)
Verdict: **CHECK-FAIL = NOT batch-ready**; a fix lane follows
(stream.rs:1132 — the `index` passed to `top_level_objects.get` is `u32`,
the method takes `usize`). No code was fixed in this lane.

## 3. SHADOWSCENE — w25 @ 88fa58e, crate fo3_render — CHECK-PASS

- Worktree: A:\Project\openfo3-s2-w25, HEAD verified
  88fa58e9799d518267f9af2f992fcba1225e3485, clean tree.
- Archive: A:\tmp\s2-archive-w25.tar, 10,147,840 bytes, SHA-256
  85a431a1120ca5d7c70d88df6d8e1894d1ac438514314ba80008840d832a82b0.
- Command: cargo check -p fo3_render (target
  step2-scratch-ck-batch-a/target-w25, since removed).
- **Exit code: 0.** Finished `dev` profile in 32.62s; 0 errors
  (warnings only: 10 in fo3_render, 2 in dependency fo3_esm, 1 manifest
  unused-dependency warning for pollster — none in the new shadow_scene
  code beyond 2 pre-existing-style unused warnings at shadow_scene.rs:379
  and :1317).
- Note: the first w25 check attempt was interrupted mid-compile by a
  service restart (log showed no verdict; flock confirmed free, no cargo
  process survived); the check was re-run on the warm target dir and
  completed with exit 0 as recorded above.
  Verdict: **CHECK-PASS = batch-ready** (fo3_render batch).

## Summary

| Item | Worktree @ HEAD | Crate | Exit | Verdict |
|---|---|---|---|---|
| HKPWORLD | w18 @ 1f0d843 | fo3_physics | 0 | CHECK-PASS (batch-ready) |
| NISTREAM | w13 @ c7f8635 | fo3_nif | 101 | CHECK-FAIL (1× E0308, stream.rs:1132:53) |
| SHADOWSCENE | w25 @ 88fa58e | fo3_render | 0 | CHECK-PASS (batch-ready) |

No execution-risk flag interrupted this lane. No PC builds were run, no
code was changed, nothing was committed or pushed.
