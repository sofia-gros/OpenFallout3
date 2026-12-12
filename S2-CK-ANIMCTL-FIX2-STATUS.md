# S2-CK-ANIMCTL-FIX2 — VM cargo-check pre-check of ANIMCTL fix2

Lane: S2-CK-ANIMCTL-FIX2 (VM only, no PC slots, no flips, no code changes)
Date: 2026-12-05 (JST)

## Verdict: CHECK-PASS

## Target

- Worktree: A:\Project\openfo3-s2-w21, branch port/s2-w21
- HEAD verified on PC: 1aedccfd8b876613cbee14960d7fc1684a88ef25
  (`1aedccf S2 ANIMCTL fix2: resolve 7 re-audit mismatches in nicontrollermanager.cpp and nigeommorphercontroller.cpp`)
- Tree clean on PC (`git status --porcelain` empty)
- Crate: fo3_render
- Fix delta under check: controller_manager.rs + geom_morpher.rs (+92/−27 per brief),
  including signature changes with new callback parameters

## Route (proven CK route, followed exactly)

1. PC via `~/workspace/horizon-pc-setup/ssh-pc.sh`: verified HEAD 1aedccf + clean tree,
   then `git archive --format=tar HEAD` → `A:\tmp\ck-animctl-fix2.tar`
   (10,158,080 bytes, PC SHA-256 54483AFFC19F3E7178A2EF264812314E831465C4B70B872E833C6C8DBC0F939F).
2. scp of that one explicit tar file to the VM (options inline and quoted, never in a
   shell variable; no other files copied).
3. VM SHA-256 verified identical:
   `54483affc19f3e7178a2ef264812314e831465c4b70b872e833c6c8dbc0f939f`
   — scratch: `~/workspace/openfallout3/step2-scratch-ck-animctl-fix2/` (never /tmp).
4. Extracted and ran:
   `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-animctl-fix2/target cargo check -p fo3_render`
   (VM cargo/rustc 1.99.1, invoked from the rustup toolchain dir
   `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` with that dir on PATH,
   since `~/.cargo/bin` shims are absent.)

## Result

- `cargo check -p fo3_render` exit **0**, 0 errors, finished in 1m 09s.
- The FIX2 delta compiles clean, including the new callback-parameter signatures in
  controller_manager.rs / geom_morpher.rs — no errors in either touched file.
- Warnings: fo3_render lib generated 10 warnings. Two are in a touched file:
  `unused_assignments` in geom_morpher.rs:791/792 (`upper`/`lower` initial values
  overwritten before use). The rest are pre-existing elsewhere (animation.rs
  deprecated `std::i16` ×3, scene/actor.rs unused `device` ×3, post.rs / ui/pipeline.rs
  dead fields). fo3_esm dependency warnings (2) are pre-existing and outside the scope.
- Full log: `~/workspace/openfallout3/step2-scratch-ck-animctl-fix2/cargo-check.log`

## Scope limits

- No tests run, no flips in this lane. The 7 ANIMCTL rows fixed by 1aedccf stay pending
  the scoped re-audit + PC batch at that HEAD.
