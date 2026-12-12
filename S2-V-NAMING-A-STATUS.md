# S2-V-NAMING-A verification — VERDICT: NOT flipped (2026-12-05)

Target: worktree A:\Project\openfo3-s2-w11 (port/s2-w11), commits
d1651cf (fo3_combat) + 9e2f66f (fo3_ui) + dcc7809 (fo3_viewer) on base
2413b32. Worktree clean at verification time. No code was fixed by
this lane (verification only).

## Independent re-audit

1. **Rename completeness (address-form): EXACT.** The verifier's own
   token count over the full -U0 diff 2413b32..dcc7809 (scratch:
   step2-scratch-v-naming-a/full.diff + check_diff.py): old side
   carries exactly **158 address-form tokens / 48 distinct ids** —
   the lane's claimed numbers reproduced independently. New side
   carries **zero** address-form tokens. Per crate: fo3_combat 32,
   fo3_ui 122, fo3_viewer 4 (matches the lane report).
2. **Comment-only property: proven.** 135 changed line pairs across
   20 files: all 113 .rs pairs have a byte-identical code prefix
   before the first `//` (change confined to the comment part); the
   20 .py pairs are docstrings plus the 2 `f.write` golden-header
   strings; the 2 .tsv pairs are the matching `#`-header lines —
   generator strings and generated headers renamed consistently
   (fo3_combat golden_gen.py writes `paper_damage` / `vats_hit_chance`
   headers, golden_paper_damage.tsv / golden_vats.tsv carry exactly
   those). No code identifier was renamed anywhere, so there are no
   use sites to reconcile beyond what the build confirms. The 8
   special cases (2 bare hex suffixes in fo3_ui golden_gen.py
   docstrings, 6 `param_N` comment references) are all applied;
   `git grep -E 'param_[0-9]'` over the 4 owned crates = zero.
3. **Descriptive-name spot-check (15): PASS.** paper_damage,
   expected_damage, ammo_bonus, weapon_governing_skill_av,
   merchant_buy_factor, merchant_sell_factor,
   actor_merchant_sell_factor, condition_adjusted_value, round_price,
   round_mul, word_length, lock_band, open_lockpick_menu,
   pick_stop_angle, rng_uniform_below — all descriptive English
   snake_case naming the canon function/global the comment annotates
   (several are the port functions' own names); none is
   decompiler-derived. The rename map (48 entries) is consistent:
   one name per canon item across all crates.
4. **Scope: PASS.** All 20 touched files are inside the assigned
   crates (fo3_combat 9, fo3_ui 9, fo3_viewer 2; fo3_esm untouched).
   No file outside the assigned crates was touched.
   KNOWN OVERLAP FLAGGED (per assignment, not judged beyond naming
   content): crates/fo3_ui/tests/golden_gen.py is also modified by
   w05 (BARTER); w11's changes to it are docstring/header naming
   renames only — the merge is integration's job.
5. **Remaining decompiler identifiers: FAIL — 2 residuals.**
   `git grep -n -E 'FUN_|DAT_|Cls_|GlobalObjectO2'` over the 4 owned
   crates (fo3_combat, fo3_esm, fo3_ui, fo3_viewer) is NOT zero:
   - crates/fo3_esm/src/query.rs:696 — comment citing OpenMW:
     `(FUN_GetIsID = 72 = 0x0048)`
   - crates/fo3_esm/src/records/dial.rs:577 — same citation.
   Address-form (`FUN_<hex>` / `DAT_<hex>`), `Cls_` and
   `GlobalObjectO2` are zero everywhere in the owned crates; the
   residuals are the `FUN_<Name>` label form in fo3_esm, a crate
   NAMING-A owned. The lane's own sweep used the address-form pattern
   (`_?(FUN|DAT)_[hex]`) and so reported fo3_esm as zero — true for
   address forms only. Precedent: NAMING-B stripped exactly this
   `FUN_<Name>` label form in fo3_script (236 labels, verified-PASS
   required zero `FUN_` of any form), and S2-V-BARTER-RERUN was NOT
   flipped for 2 residual `FUN_` docstrings. Consistent treatment:
   these 2 must go (drop the `FUN_` prefix → `GetIsID`, the canon
   script-command name; the OpenMW source citation itself can stay).

## Scoped build+test (PC, windowless, CARGO_TARGET_DIR=A:\tmp\s2t-w11, JOBS=6)

Disk pre-check: A: 114.33 GB free / C: 32.66 GB free (floor 30 GB — OK).
- `cargo check -p fo3_combat -p fo3_ui -p fo3_viewer` — PASS (exit 0;
  only pre-existing warnings in fo3_esm/fo3_render/fo3_viewer etc.).
- `cargo test -p fo3_combat -p fo3_ui -p fo3_viewer` — PASS
  (TEST_EXIT=0): **116 passed / 0 failed / 1 ignored** across 9 test
  binaries (23 + 3 + 33 + 1 + 2 + 53 + 1 passed; 2 binaries 0 tests).

## Verdict

**NOT flipped.** The 158-occurrence address-form rename itself is
verified complete, comment-only, descriptive and in-scope, and the
scoped build/tests pass — but the zero-decompiler-identifier
criterion for the owned crates fails on the 2 `FUN_GetIsID` comment
citations in fo3_esm (query.rs:696, records/dial.rs:577). Rows stay
pending a comment-only fix lane (strip the `FUN_` prefix at those 2
lines) + a confirmation grep re-run (build/test already PASS and a
comment-only change cannot affect them). S2-V-NAMING-A done; slot
released.
