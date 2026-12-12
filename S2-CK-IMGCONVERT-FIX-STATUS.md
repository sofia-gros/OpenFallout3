# S2-CK-IMGCONVERT-FIX — VM cargo-check pre-check of the IMGCONVERT fix commit

- Lane: S2-CK-IMGCONVERT-FIX (VM lane, check only — no code changes, no flips, no tests run).
- Target: worktree A:\Project\openfo3-s2-w30, branch port/s2-w30, commit **e9cf7ad** (full: e9cf7ad2231ec81d9f5611c20bd92280b8f0bf9f), crate fo3_render, file crates/fo3_render/src/image_convert.rs.

## Verdict: CHECK-PASS

`cargo check -p fo3_render` exit 0, **0 errors**. The IMGCONVERT fix commit e9cf7ad compiles on the VM. All three compile-risk areas named in S2-W2-IMGCONVERT-FIX-STATUS.md (the new `spec` const fn, the disjoint-field borrows in the RLE run copy, the u8 shift arithmetic in the palette 15/16-bit expansion) compiled cleanly — no error and no warning at those sites.

## Route / evidence

1. HEAD gate (PC, via ssh-pc.sh): `git log --oneline -3` shows e9cf7ad on top of cfe59d4; `git rev-parse HEAD` = e9cf7ad2231ec81d9f5611c20bd92280b8f0bf9f; `git status --porcelain` empty (tree CLEAN).
2. PC: `git archive --format=tar -o A:\tmp\openfo3-s2-w30-e9cf7ad.tar HEAD`; PC-side SHA-256 (certutil) = 9128136cb888f55aff004daf9dd51c77c03f81f36aa22d075f9aaecb446bf382.
3. scp of that one tar file (options inline and quoted) to ~/workspace/openfallout3/step2-scratch-ck-imgconvert-fix/openfo3-s2-w30-e9cf7ad.tar; VM-side sha256sum = 9128136cb888f55aff004daf9dd51c77c03f81f36aa22d075f9aaecb446bf382 — **verified identical both sides**.
4. Extracted to ~/workspace/openfallout3/step2-scratch-ck-imgconvert-fix/src; ran:
   `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-imgconvert-fix/target cargo check -p fo3_render`
   (VM cargo/rustc 1.99.1 from the rustup toolchain dir — no ~/.cargo/bin shims on this VM). Exit 0, finished in 1m 05s. Full log: ~/workspace/openfallout3/step2-scratch-ck-imgconvert-fix/cargo-check.log.

## Warnings

- fo3_render (lib) generated 13 warnings total; 5 of them are in image_convert.rs and all are pre-existing style warnings, none introduced as errors:
  - image_convert.rs:917:30 — unused_parens (unnecessary parentheses around assigned value)
  - image_convert.rs:2753:20 — unused_parens (unnecessary parentheses around `if` condition, in the new select_platform_format routing)
  - image_convert.rs:2471:23 / 2472:26 — unused_assignments (`out` / `in_off` initial values never read)
  - image_convert.rs:2675:65 — unused_assignments (`opened` initial value never read)
- Remaining warnings are in unrelated files (animation.rs deprecated std::i16, scene/actor.rs unused `device`, post.rs / ui/pipeline.rs dead fields, fo3_esm unused_mut).

## Notes

- No tests were run in this lane (check only, per brief). No flips: the IMGCONVERT rows stay pending the scoped re-audit + PC build/test batch at e9cf7ad.
