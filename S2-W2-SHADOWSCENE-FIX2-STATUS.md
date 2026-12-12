# S2-W2-SHADOWSCENE-FIX2 status — implementation lane (1 row, 1 element) — DONE

- Lane: S2-W2-SHADOWSCENE-FIX2 (implementation only; NO PC build/test —
  verification is the separate queue).
- Scope: exactly row **00ae1eb0**, exactly one element: the final
  write-back to the entry's cached attenuation field in
  `evaluate_light_weighted`, per the MISMATCH entry in
  S2-RA-SHADOWSCENE-FIX-STATUS.md. Nothing else was changed; no scope
  expansion was needed.
- Worktree: A:\Project\openfo3-s2-w25, branch port/s2-w25.
  HEAD and clean tree verified before editing.
- **Base commit: 88b741097d7d052360d9244ed5cc78fbcd8074d1**
- **New commit: 51dd050cfc1da50dfbfec704657913e098949a75**
  ("STEP2 S2-W2-SHADOWSCENE-FIX2: write back weighted product to
  cached attenuation (00ae1eb0)"), local only, NO push.
  Tree clean after commit (verified by a final PC git rev-parse /
  status / log check).

## The exact change

- File: crates/fo3_render/src/shadow_scene.rs only.
- Diff stat: **1 file changed, 2 insertions(+), 1 deletion(-)**
  (git diff --stat at commit, and the staged diff was diff-reviewed
  before commit — it contains only this hunk).
- In `evaluate_light_weighted`, the final expression

  ```rust
  entry.last_attenuation * factor * brightest
  ```

  is replaced by

  ```rust
  entry.last_attenuation = entry.last_attenuation * factor * brightest;
  entry.last_attenuation
  ```

  so the entry's cached field (`last_attenuation`, canon entry+0xc)
  now holds the final product attenuation × direction factor ×
  brightest after the call, matching canon's store at the end of the
  evaluation, instead of the bare attenuation. The return value is
  unchanged (it is the same product).

## Hash verification

- Edited file SHA-256 (VM side): cee8929fb0ec912225fb50feb3e43fe8cd9e8482237b9e7ccddcd77331f90306
- PC working/staged file SHA-256 before commit: identical
  (CEE8929F…90306, via Get-FileHash) — no ASCII/encoding mangling.
- Committed content verified via a PC `git archive` of the new commit
  (tar SHA-256 1b0a30f9af2190fd7b876981064d830958ff5d8d55d0d91caf59246f739d1781,
  identical on PC and VM): the archived shadow_scene.rs is identical
  to the edited file ignoring CR (the Windows git archive applies
  CRLF conversion; content, including the new line, is exact — also
  confirmed directly with `git show HEAD:...` on the PC).
- Naming grep over the changed file (decompiler identifier prefixes
  FUN_ / DAT_ / Cls_ / GlobalObjectO2): ZERO hits.

## VM pre-check

- Optional VM compile check (flock rule:
  `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2,
  private target dir under this lane's scratch, rustc/cargo 1.99.1,
  on the hash-verified PC git archive of the new commit above):
  `cargo check -p fo3_render` **exit 0, 0 errors**; warnings only
  (10 pre-existing fo3_render lib warnings). No tests run, and no PC
  build/test was run (verification queue's job).
- Scratch for this lane: ~/workspace/openfallout3/s2-w2-shadowscene-fix2/
  (edited source copy, base source copy, and the ASCII PowerShell
  staging scripts; check tree / target / tar removed after the check).

- S2-W2-SHADOWSCENE-FIX2 done. Row 00ae1eb0 stays pending until the
  scoped re-audit + PC batch at 51dd050.
