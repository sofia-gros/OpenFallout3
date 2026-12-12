# S2-CK-NICONTROLSEQ-R2 status — VM compile pre-check of NICONTROLSEQ w19 stack at final HEAD 5b66890 (NEW PROTOCOL)

Lane: S2-CK-NICONTROLSEQ-R2 (VM compile pre-check, compile-only; no code
changes, no test runs, no flips).
Scope ONLY: does the w19 stack at 5b66890 (final HEAD after FIX4, the
transition default-duration fix in
crates/fo3_render/src/controller_sequence.rs) type-check for crate
fo3_render with --all-targets? Prior checks:
S2-CK-NICONTROLSEQ-STATUS.md (FAIL at d803021, 1 error E0277),
S2-CK-NICONTROLSEQ-R-STATUS.md (PASS at 0e2fde9 after FIX3). Fix record
for the delta: S2-W2-NICONTROLSEQ-FIX4-STATUS.md (commit 5b66890).

State: **DONE 2026-12-05 — verdict: CHECK-PASS.**

## HEAD gate

- PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, windowless SSH):
  in A:\Project\openfo3-s2-w19, `git rev-parse HEAD` =
  5b668906231f5ad0835dc2675cc758d5c20e4b11 (commit 5b66890, exactly the
  final HEAD this lane was dispatched to verify); `git status
  --porcelain` empty (clean); `git log --oneline -3` shows 5b66890 on
  top of 0e2fde9 (FIX3) on top of d803021 (FIX2).

## Route (proven route from S2-CK-MOPP / S2-CK-NICONTROLSEQ)

1. PC: in A:\Project\openfo3-s2-w19 run
   `git archive --format=tar -o A:\tmp\s2-archive-w19-nicontrolseq-r2.tar HEAD`
   - tar on PC: 10,158,080 bytes
   - PC SHA-256: 72A32FBD7BDB572E1DC2BB06AF62932A599E8999B8E4671DF356F0AB1D726923
2. scp that ONE named file (options inline and quoted, never in a shell
   variable) to VM scratch:
   ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r2/s2-archive-w19-nicontrolseq-r2.tar
   - VM size: 10,158,080 bytes
   - VM SHA-256: 72a32fbd7bdb572e1dc2bb06af62932a599e8999b8e4671df356f0ab1d726923
     (matches PC, case-insensitive)
3. Extracted on VM to:
   ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r2/tree/
4. Check run on VM under the flock rule (see below).

## Check command

```
cd ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r2/tree
flock -w 1800 ~/workspace/.cargo-build.lock env \
  RUSTUP_HOME=$HOME/workspace/.rustup CARGO_HOME=$HOME/workspace/.cargo \
  PATH=$HOME/workspace/.cargo/bin:$PATH \
  CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$HOME/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r2/target \
  $HOME/workspace/.cargo/bin/cargo check -p fo3_render --all-targets
```

Toolchain used (VM): cargo 1.99.1 (5f94df478 2026-08-27) /
rustc 1.99.1 (58cf8f9c3 2026-10-13) — the VM's rustup toolchain
1.99.1 under ~/workspace/.rustup (cargo/rustc are NOT on the bare
PATH; the env above is what was used, same as the prior check lanes).

## Result

- **Exit code: 0 — CHECK-PASS**
- Errors: **0** (`grep -c '^error'` on the log = 0).
- Warnings: **10 distinct warning diagnostics** — identical set to the
  S2-CK-NICONTROLSEQ-R check at 0e2fde9:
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
  ~/workspace/openfallout3/step2-scratch-ck-nicontrolseq-r2/cargo-check.log
  (181 lines)

## Verdict

**CHECK-PASS (exit 0)** — the w19 NICONTROLSEQ stack at its final HEAD
5b66890 (after FIX4) type-checks on the VM for fo3_render
--all-targets (lib AND lib-test): 0 errors, 10 distinct warnings. The
FIX4 delta (DEFAULT_TRANSITION_DURATION in controller_sequence.rs)
compiles. NICONTROLSEQ is **batch-ready** on the compile side. No
tests were run (compile-only lane); the FIX2 caveat about in-file unit
tests relying on old 0.0 ctor defaults remains open and untested — it
surfaces, if at all, at the PC batch.

## Cleanup

- Target dir was 334M; removed after the check.
- Kept in scratch: s2-archive-w19-nicontrolseq-r2.tar, cargo-check.log,
  extracted tree/.
