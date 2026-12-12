# S2-CK-S003-NEXT2 status — VM compile pre-check of S003-NEXT2 w01 @ 23895ec

Lane: S2-CK-S003-NEXT2 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips, no PC build slots).
Scope ONLY: does the w01 commit 23895ec (branch port/s2-w01)
type-check for crate fo3_esm? Implementation record:
S2-W2-S003-NEXT2-STATUS.md (TESBipedModelForm slice; new file
crates/fo3_esm/src/biped_model.rs +707, crates/fo3_esm/src/lib.rs +1;
23 rows implemented, 00452470 excluded per arbitration). This is the
independent check on the COMMITTED tree; the finisher ran a check on
the staged tree.

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

OWNER PRE-AUTHORIZATION: git/build/test on this project's own
worktrees via the PC SSH helper pre-authorized (standing instruction
2026-11-26; direct order 2026-12-04 23:33). Local commits only, no
pushes, no GitHub writes. No tool result was flagged in this lane.

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w01, `git rev-parse HEAD` =
  23895ecc2db292d414477f92b2599d5afcb25c19 (exactly the dispatched
  HEAD); `git status --porcelain` empty (clean);
  `git branch --show-current` = port/s2-w01; `git log --oneline -2`
  shows 23895ec on top of 1aa1871.
  `git show --stat HEAD` confirms biped_model.rs +707 / lib.rs +1,
  2 files changed, 708 insertions(+) — matches the finisher's record.

## Route (proven route)

1. PC: in A:\Project\openfo3-s2-w01 run
   `git archive --format=tar -o A:\tmp\s2-archive-w01-s003-next2.tar HEAD`
   - tar on PC: 10,117,120 bytes
   - PC SHA-256: 55e2abb3a7186045e9b67d48bb135054e610f2a021642631687d8c46590b4bbe
2. scp that ONE named file (options inline and quoted, never in a
   shell variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-s003-next2/s2-archive-w01-s003-next2.tar
   - VM size: 10,117,120 bytes
   - VM SHA-256: 55e2abb3a7186045e9b67d48bb135054e610f2a021642631687d8c46590b4bbe
     (matches PC)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-s003-next2/tree/
   Extracted tree confirms the committed shape:
   crates/fo3_esm/src/biped_model.rs present, 707 lines.
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-s003-next2/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-s003-next2/target \
  $HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_esm
```

Toolchain used (VM): cargo/rustc 1.99.1, invoked from the rustup
toolchain dir with that dir on PATH.

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **2** (both pre-existing in untouched files, matching the
  finisher's staged-tree record: records/image_space.rs unused import
  `Read`; records/dial.rs unused `mut`). None in biped_model.rs.
- Log summary line, verbatim:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 17.71s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-s003-next2/cargo-check.log
  (48 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w01 S003-NEXT2 commit 23895ec
type-checks on the VM for fo3_esm: 0 errors, 2 pre-existing warnings
in untouched files. The biped_model.rs +707 / lib.rs +1 delta compiles
clean on the committed tree (independently of the finisher's
staged-tree check). S003-NEXT2 is **batch-ready** on the compile
side. No tests were run (compile-only lane); no rows were flipped by
this lane — the 23 TESBipedModelForm rows stay pending the
independent re-audit + PC batch at 23895ec.

## Cleanup

- Target dir was 79M; removed after the check.
- Kept in scratch: s2-archive-w01-s003-next2.tar, cargo-check.log,
  extracted tree/.
