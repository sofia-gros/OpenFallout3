# S2-CK-NICONTROLSEQ-R status — VM compile pre-check re-run of NICONTROLSEQ w19 stack after FIX3 (NEW PROTOCOL)

Lane: S2-CK-NICONTROLSEQ-R (VM compile pre-check, compile-only; no code
changes, no test runs, no flips).
Scope ONLY: does the w19 stack at 0e2fde9 (after FIX3, the E0277 fix in
crates/fo3_render/src/controller_sequence.rs) type-check for crate
fo3_render with --all-targets? Prior check: S2-CK-NICONTROLSEQ-STATUS.md
(FAIL at d803021, 1 error E0277). Fix record:
S2-W2-NICONTROLSEQ-FIX3-STATUS.md (commit 0e2fde9).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## HEAD gate (FIX4 parallel-edit guard)

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w19, `git rev-parse HEAD` =
  0e2fde92150a62a51bc1a4a2ebd1c6647d37afa1 (commit 0e2fde9, exactly the
  HEAD this lane was dispatched to verify); `git status --porcelain`
  empty (clean); `git log --oneline -3` shows 0e2fde9 on top of
  d803021. HEAD had NOT advanced past 0e2fde9 at lane start, so the
  check proceeded on the archived HEAD.

## Route (proven route from S2-CK-MOPP / S2-CK-NICONTROLSEQ)

1. PC: in A:\Project\openfo3-s2-w19 run
   `git archive --format=tar -o A:\tmp\s2-archive-w19-nicontrolseq-r.tar HEAD`
   - tar on PC: 10,158,080 bytes
   - PC SHA-256: 40C4F144A7DDE605ECA59FD1D6B75370E90EE62BEB4DC69DAA2906AA5A527BD8
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r/s2-archive-w19-nicontrolseq-r.tar
   - VM size: 10,158,080 bytes
   - VM SHA-256: 40c4f144a7dde605eca59fd1d6b75370e90ee62beb4dc69daa2906aa5a527bd8
     (matches PC, case-insensitive)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_render --all-targets
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup toolchain
1.99.1 under ~/workspace/.rustup (cargo/rustc are NOT on the bare
PATH; the env above is what was used, same as the prior check lanes).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (the prior E0277 at controller_sequence.rs:90 is gone;
  `grep -c '^error'` on the log = 0).
- Warnings: **10 distinct warning diagnostics** —
  fo3_esm (lib) generated 2 warnings (1× unused import `Read`;
  1× variable does not need to be mutable);
  fo3_render (lib) generated 8 warnings (3× unused variable `device`;
  2× deprecated constant `std::i16::MAX`; 1× deprecated module
  `std::i16`; 1× fields `hdr_texture`, `bloom_a`, and `bloom_b` are
  never read; 1× field `uniform_bind_group_layout` is never read);
  fo3_render (lib test) generated the same 8 warnings (8 duplicates).
  Log summary lines, verbatim:
  - `warning: \`fo3_esm\` (lib) generated 2 warnings (run \`cargo fix --lib -p fo3_esm\` to apply 2 suggestions)`
  - `warning: \`fo3_render\` (lib) generated 8 warnings (run \`cargo fix --lib -p fo3_render\` to apply 3 suggestions)`
  - `warning: \`fo3_render\` (lib test) generated 8 warnings (8 duplicates)`
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1m 01s`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r/cargo-check.log
  (181 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w19 NICONTROLSEQ stack at 0e2fde9
type-checks on the VM for fo3_render --all-targets (lib AND lib-test):
0 errors, 10 distinct warnings. The FIX3 E0277 fix compiles.
NICONTROLSEQ is **batch-ready** on the compile side. No tests were
run (compile-only lane); the FIX2 caveat about in-file unit tests
relying on old 0.0 ctor defaults remains open and untested — it
surfaces, if at all, at the PC batch. Row 008aee80 stays excluded
from flip scope per the coordinator note (FIX4 scope), unaffected by
this check.

## Cleanup

- Target dir was 334M; removed after the check.
- Kept in scratch: s2-archive-w19-nicontrolseq-r.tar, cargo-check.log,
  extracted tree/.
