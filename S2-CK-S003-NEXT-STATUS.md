# S2-CK-S003-NEXT status — VM compile pre-check of S003-NEXT w01 @ 1aa1871

Lane: S2-CK-S003-NEXT (VM cargo-check pre-check). Scope ONLY: does the
S003-NEXT implementation commit type-check? No code fixes, no tests,
no commits, no pushes, no row flips.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## Target

- Worktree: A:\Project\openfo3-s2-w01 @ commit 1aa1871
  (branch port/s2-w01; HEAD verified on PC:
  1aa18719002781cf75c9e8eb3e410f4792241660, tree CLEAN,
  `git log -1` = "1aa1871 S003 TESActorBaseData family: 19 rows
  (ledger-S003, f3blk_00440000_o2.cpp)")
- Crate: **fo3_esm**. Change under check: new
  crates/fo3_esm/src/actor_base_data.rs (853 lines, verified in the
  extracted tree) + `pub mod actor_base_data;` registration at
  crates/fo3_esm/src/lib.rs:11.

## Route (proven route)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w01 run
   `git archive --format=tar -o A:\tmp\s2-archive-w01-s003next.tar HEAD`
   - tar on PC: 10,086,400 bytes
   - PC SHA-256: 61FB390F00C2FDCBD98104F9BD714DAD3BE9B6D2434A1AC3ECDD16782B964DDA
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-s003-next/s2-archive-w01-s003next.tar
   - VM size: 10,086,400 bytes
   - VM SHA-256: 61fb390f00c2fdcbd98104f9bd714dad3be9b6d2434a1ac3ecdd16782b964dda
   - **SHA-256 matches PC side.**
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-s003-next/tree/

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-s003-next/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-s003-next/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_esm
```

Toolchain used (VM): cargo 1.99.1 / rustc 1.99.1, invoked directly
from the rustup toolchain dir (~/.cargo/bin shims are absent on this
VM). Note: the first attempt without the toolchain bin dir on PATH
failed before compiling (`could not execute process rustc -vV`);
re-run with PATH set, as above.

## Result

### fo3_esm
- **Exit code: 0**
- Errors: 0 (none)
- Warnings: **2**, both pre-existing and NOT in the new file:
  unused import `Read` at crates/fo3_esm/src/records/image_space.rs:32;
  variable does not need to be mutable at
  crates/fo3_esm/src/records/dial.rs:471.
  No warnings or errors reference actor_base_data.rs.
- Log summary: `Finished dev profile [unoptimized + debuginfo] target(s) in 17.67s`
- Full log: ~/workspace/openfallout3/step2-scratch-ck-s003-next/cargo-check-fo3_esm.log

## Verdict

**CHECK-PASS** — the S003-NEXT commit 1aa1871 (w01, port/s2-w01)
type-checks on the VM for fo3_esm: 0 errors, 2 pre-existing warnings
outside the touched files. No tests run, no code changed, no rows
flipped in this lane.

## Cleanup

- Target dir was 79M; removed after the check.
- Kept in scratch: s2-archive-w01-s003next.tar,
  cargo-check-fo3_esm.log, extracted tree/.
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-s003-next/
