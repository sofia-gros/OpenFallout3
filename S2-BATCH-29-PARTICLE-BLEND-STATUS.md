# S2-BATCH-29-PARTICLE-BLEND — PC build/test batch + scoped flip

- Lane: S2-BATCH-29-PARTICLE-BLEND (PC batch lane, windowless via ssh-pc.sh)
- Date: 2026-12-05 (JST)
- Worktree (PC): A:\Project\openfo3-s2-w27
- Branch: port/s2-w27
- Commit: c4a23b36fd78a3d8266e0e55714417f84bb3011b
- Crate: fo3_render (changed file: crates/fo3_render/src/particle_system.rs)
- CARGO_TARGET_DIR=A:\tmp\s2t-w27, CARGO_BUILD_JOBS=5, cargo = C:\Users\metal\.cargo\bin\cargo.exe
- Scope: exactly 2 rows — 008b0e40, 00abb9d0

## HEAD gate

- PC `git rev-parse HEAD` = `c4a23b36fd78a3d8266e0e55714417f84bb3011b` — matches the briefed commit exactly.
- `git branch --show-current` = `port/s2-w27`
- `git status --porcelain` = empty — clean tree.

## Verification records on file (read before the batch)

- S2-RA-PARTICLE-BLEND-STATUS.md — scoped independent element re-audit at this HEAD: **PASS 2 / MISMATCH 0 / UNPROVEN 0** (008b0e40 fresh PASS; 00abb9d0 PASS — the BLOCKING blend seam named by S2-RA-PARTICLE-IMPL is closed by the callee fix; flipped-row safety re-verified in full).
- S2-CK-PARTICLE-BLEND-STATUS.md — VM cargo check at this HEAD: **CHECK-PASS** (exit 0, 0 errors, no warnings in the changed file).

## Telemetry (floors: A: ≥30 GB, C: ≥30 GB)

- Before build: memory used 29%, commit 13,409,796,096 bytes, GPU temp 37.93 C / util 0% / 1061 MiB (nvidia-smi), disk A: 102.01 GB free / C: 32.41 GB free.
- Mid-batch (during cargo check): memory used 29%, commit 13,407,399,936 bytes, GPU temp 37.82 C / util 6% / 1061 MiB, disk A: 102.01 GB / C: 32.41 GB.
- **No ANOMALY** (no WHEA, no driver reset, temps/load within line, no job died oddly).

## Commands and results

1. `cargo check -p fo3_render` — **exit 0**.
   Warnings (all pre-existing, none in particle_system.rs): fo3_esm lib 2 (unused import `Read`; unused mut), fo3_render lib 8 (deprecated std::i16 ×3, unused variable `device` ×3, dead fields in post.rs / ui/pipeline.rs), fo3_render manifest 1 (unused dependency `pollster`). Same warning set as the VM check record.
2. `cargo test -p fo3_render` — **exit 0**.
   - lib unittests: **41 passed / 0 failed / 0 ignored**
   - tests/shadow_stability.rs: **1 passed / 0 failed / 0 ignored**
   - doc-tests: 0 passed / 0 failed / **1 ignored** (pre-existing ignored doctest in animation.rs)
   - Total: **42 passed / 0 failed / 1 ignored**.

Full PASS (check exit 0 + test all pass).

## UNPROVEN-MARKER GATE

Extended-list grep over S2-RA-PARTICLE-BLEND-STATUS.md for:
`unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named`
→ **ZERO hits.**

Broader transparency grep (`model|seam|pending|held`) hits, each judged:
- "BLOCKING blend seam named by S2-RA-PARTICLE-IMPL" / "The BLOCKING seam is closed" — the prior seam, closed by this fix; not an open unproven element.
- "Held pending MISMATCH by S2-RA-PARTICLE-IMPL" — historical flip state, superseded by this record's fresh PASS.
- "Seam, judged NON-BLOCKING" (008b0e40): canon dereferences the single interpolator in the count==1 branch without a null test; the port forwards only when `single_interpolator` is `Some`. Stated in full in the record and judged NON-BLOCKING (the None-guard modelling standard already accepted for flipped rows in this same file; a count==1 blend with a null single is not reachable through canon's own Add/Remove mutators). Per the brief, this seam does not block.
- "Named seam re-verified" (time_range()/lo-hi, flipped-row safety section): byte-untouched by the diff, re-verified preserved; not an element of either flipped row.

**GATE PASSED** — no marker attaches an unproven element to either row.

## Flip

Flipped exactly the 2 scoped rows to verified-PASS:
- **008b0e40** — niblendinterpolator.cpp (ledger-G060), `BlendInterpolator::set_time_range`
- **00abb9d0** — nipsysemitterctlr.cpp (ledger-G072), `EmitterController::set_active_time_range`

STEP2-STATUS.md updates:
- Live totals line read at flip time: **945 rows standing**, remaining 28,962.
- After flip: **947 rows standing**, remaining **28,960** (+2 clause citing this batch, S2-RA-PARTICLE-BLEND-STATUS.md, S2-CK-PARTICLE-BLEND-STATUS.md, and this batch's build/test result added to the totals line).
- Per-file entry for the PARTICLE-BLEND flip added at the top of Per-file state.

No other rows flipped. No pushes, no GitHub writes (local records only). PC slot released.
