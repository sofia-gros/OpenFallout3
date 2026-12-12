# S2-CK-NICONTROLSEQ status — VM compile pre-check of NICONTROLSEQ w19 stack (NEW PROTOCOL)

Lane: S2-CK-NICONTROLSEQ (VM compile pre-check, compile-only; no code
changes, no test runs, no flips).
Scope ONLY: does the w19 stack at d803021 type-check for crate
fo3_render with --all-targets? Fix record:
S2-W2-NICONTROLSEQ-FIX2-STATUS.md (its caveat stands: in-file unit tests
were never run on the new ctor defaults — this check is compile-only,
including test-target compilation via --all-targets; runtime test
failures, if any, surface later at the PC batch).

State: **DONE 2026-12-05 — verdict: CHECK-FAIL.**

## Route (proven route from S2-CK-MOPP)

1. PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
   in A:\Project\openfo3-s2-w19 run
   `git archive --format=tar -o A:\tmp\s2-archive-w19-nicontrolseq.tar HEAD`
   - `git rev-parse HEAD` = d803021277b9627dbf32f4d6882048144987d7f7
     (commit d803021, as expected; `git status --porcelain` empty;
     source tree only, no .git)
   - tar on PC: 10,158,080 bytes
   - PC SHA-256: 699B053EBB9142EED53A277EA36E3EFA459EA64064254D0BB8D6EEC41AB7A4B3
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq/s2-archive-w19-nicontrolseq.tar
   - VM size: 10,158,080 bytes
   - VM SHA-256: 699b053ebb9142eed53a277ea36e3efa459ea64064254d0bb8d6eec41ab7a4b3
     (matches PC, case-insensitive)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-nicontrolseq/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_render --all-targets
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup default
toolchain 1.99.1-x86_64-unknown-linux-gnu under
~/workspace/.rustup (cargo/rustc are NOT on the bare PATH; the env
above is what was used, same as S2-CK-MOPP).

## Result

- **Exit code: 101 — CHECK-FAIL**
- Errors: **1 distinct error** (E0277), reported for both the lib and
  lib-test targets (log lines: `error: could not compile \`fo3_render\`
  (lib) due to 1 previous error; 6 warnings emitted` and the same for
  `(lib test)`). Exact error, verbatim from the log:

```
error[E0277]: the size for values of type `Self` cannot be known at compilation time
  --> crates/fo3_render/src/controller_sequence.rs:90:9
   |
90 |         self
   |         ^^^^ doesn't have a size known at compile-time
   |
   = note: required for the cast from `&Self` to `&(dyn std::any::Any + 'static)`
help: consider borrowing the value, since `&&Self` can be coerced into `&(dyn std::any::Any + 'static)`
   |
90 |         &self
   |         +
help: consider further restricting `Self`
   |
89 |     fn as_any(&self) -> &dyn Any where Self: Sized {
   |                                  +++++++++++++++++
```

  Location: the `as_any` default method (lines 89–90) in
  crates/fo3_render/src/controller_sequence.rs — i.e. a trait
  dyn-compatibility / Sized error in that file, surfacing under
  --all-targets for both lib and lib-test. This is a compile error in
  the stack as archived at d803021; no fix was attempted in this lane
  (compile-only protocol).

- Warnings: **8 distinct warning diagnostics** —
  fo3_esm (lib) generated 2 warnings (1× unused import `Read`,
  crates/fo3_esm/src/records/image_space.rs:32; 1× variable does not
  need to be mutable, crates/fo3_esm/src/records/dial.rs:471);
  fo3_render (lib) generated 6 warnings (1× deprecated module
  `std::i16`, animation.rs:17; 2× deprecated constant `std::i16::MAX`,
  animation.rs:195 and :208; 3× unused variable `device`,
  crates/fo3_render/src/scene/actor.rs:117, :434, :492);
  fo3_render (lib test) generated the same 6 warnings (6 duplicates).
  Log summary lines, verbatim:
  - `warning: \`fo3_esm\` (lib) generated 2 warnings (run \`cargo fix --lib -p fo3_esm\` to apply 2 suggestions)`
  - `warning: \`fo3_render\` (lib) generated 6 warnings`
  - `warning: \`fo3_render\` (lib test) generated 6 warnings (6 duplicates)`
- Full log kept at:
  ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq/cargo-check.log
  (174 lines)

## Verdict

**CHECK-FAIL (exit 101)** — the w19 NICONTROLSEQ stack at d803021
does NOT type-check on the VM: 1 distinct error (E0277,
controller_sequence.rs:90, `as_any` / `Self: Sized`), 8 distinct
warnings. NICONTROLSEQ is **NOT batch-ready** until that error is
fixed and a re-check passes. No tests were run (compile-only lane);
the FIX2 caveat about in-file unit tests relying on old 0.0 ctor
defaults remains open and untested — no test-target compile errors
beyond the single lib error above (the lib-test failure is the same
E0277, not a separate test-code error).

## Cleanup

- Target dir was 327M; removed after the check.
- Kept in scratch: s2-archive-w19-nicontrolseq.tar, cargo-check.log,
  extracted tree/.
