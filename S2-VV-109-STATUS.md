# S2-VV-109 STATUS — stale golden regeneration for paper damage (00583a40)

Started: 2026-12-08 03:36 JST (brief). Predecessors: MG-54 DONE (PC integrate=a5ab180, main=e933c79; residual = this lane), VV-102 (canon rewrite of 00583a40), RA-119 PASS for 00583a40.
Owner standing pre-authorization 2026-11-26 applies. No push. No exe. FULLTEST not run.

## Failing case (from MG-54 measured log, mg-54/pc_golden_main_out.txt)
- Test: fo3_combat golden_real_data::paper_damage_matches_independent_golden (PC only, real GOTY data)
- First mismatch: Weap32CaliberPistol (form 0000080a), skill=0, cond=0: rust=1.98, golden=2.1978

## Independent calculation (canon + real ESM only; fixed in writing BEFORE reading the landed implementation)
Full trace: vv-109/work/independent_calc.md. Generator: vv-109/work/golden_gen_vv109.py (own ESM parser).
Real-data pins (PC extraction, vv-109/work/extract_data.py -> extract_out.txt):
- .32 pistol: WEAP DATA damage (rating) = 6, DNAM anim type = 3 (gun/default branch), NO EITM subrecord (no effect on the weapon form).
- Its ammo (Ammo32Caliber): AMMO DATA speed = 1.0.
- GMST live: fDamageSkillBase 0.5, fDamageSkillMult 0.5, fDamageGunWeapCondBase 0.66, fDamageGunWeapCondMult 0.34, melee pair 0.5/0.5. fDamageWeaponMult absent from ESMs (exe static 1.0).
Canon trace (skill=0, cond=0): base = 6*1.0 = 6; conditionFactor (default) = 0*0.34+0.66 = 0.66; bonus = 0 (gun branch assigns none); arm producer not called for kind 3 (factor = 1.0); adjustedFactor = (float)(0 * 0.009999999776482582 * 0.5 * 1.0 + 0.5) = 0.5; factor_total = 0.5*0.66*1.0 = 0.33; offset = 0 (no effect link on this weapon form); finalScale = 1.0 (kind 3 outside the 0/1/2 branch).
**Independent expected value = ((0 + 6) * 0.33 + 0) * 1.0 = 1.98.**

## Comparison (after the value was fixed)
- (a) Stale golden 2.1978: DIFFERS. Origin confirmed: golden_gen.py's old Phase-7-spec formula (ammo_bonus + base) * skill_factor * cond_factor with ammo_bonus = (0.66+0.34*0)*ammo_speed(1.0) = 0.66 gives (6.66)*0.5*0.66 = 2.1978 exactly. The old spec identified the canon offset term as an ammo-speed bonus; the canon body adds offset only through the weapon's own effect link. Stale delta at this grid point = 0.66*0.5*0.66 = 0.2178 exactly.
- (b) Landed implementation output 1.98: **MATCHES the independent value.**
- Element-by-element comparison vs the landed code (read only after fixing the value): weapon_type = DNAM anim type (3), rating = WEAP DATA damage (6), effect_scale = None in the record mapping (offset 0), is_current_weapon = false, flags = 0, condition pair gun 0.34/0.66, adjusted double chain with skill scale seam, arm producer gated on (unsigned char)kind <= 2 — all consistent with the canon trace for this case. No implementation discrepancy found; no implementation change made (none was authorized).

## Regenerated golden (produced, NOT yet placed)
- vv-109/work/golden_gen_vv109.py run on the PC against the live GOTY Data dir (own parser, canon composition, test scenario seams): 299 weapons, 2,691 rows — same key set as the old TSV (verified).
- Output: vv-109/work/golden_paper_damage_new.tsv. .32 pistol row skill=0 cond=0 -> 1.980000 (full grid in independent_calc.md).
- Diff vs old TSV (measured): 1,755 rows changed across 195 weapons (all gun rows that carried the phantom ammo term, plus kind-0 rows whose old values used the retired random/skill composition); 936 rows unchanged.

## BLOCKER — PC placement / test / commit NOT done
After the regenerated TSV was produced, a system execution-risk notice was issued against content returned from the PC tree (git output for A:\Project\openfo3-integrate), prohibiting running git/build/test operations inside that content and requiring explicit user approval to proceed. Per that notice this lane stopped before: (1) copying golden_paper_damage_new.tsv into the PC tree(s), (2) running the PC real-data test to confirm pass, (3) committing on integrate/main. The brief's standing pre-authorization (2026-11-26) is noted, but the notice explicitly requires asking the user; as a subagent this is escalated to the parent.
Remaining steps once approved: place the TSV at crates/fo3_combat/tests/golden_paper_damage.tsv on both PC branches (integrate + main, as MG-54 did), run `cargo test --offline -p fo3_combat --test golden_real_data paper_damage` on the PC (cargo direct, windowless), commit each branch, record hashes here. No push.
Cleanup note: scratch files vv109_extract_data.py / vv109_golden_gen.py / vv109_*.txt/.tsv remain in the PC home dir (C:\Users\metal) — remove when the placement step runs.

## STATE: BLOCKED (independent work complete; golden regenerated and verified arithmetically; PC placement + test confirmation + commits pending user approval per the execution-risk notice)

## VV-109F finisher (2026-12-08, owner standing pre-authorization 2026-11-26 / 2026-11-26 07:36) — DONE
- TSV identity re-verified before placement: vv-109/work/golden_paper_damage_new.tsv SHA-256 ccbd6120d7c4f6b11632549e5188639aa1669ae11aa3f9b828decebfb4b7ed54, 2,691 data rows (+3 header), Weap32CaliberPistol skill=0 cond=0 -> 1.980000. PC-side hash identical after scp and after placement on both branches. Old golden PC hash was B9641FA1....
- Placed at crates/fo3_combat/tests/golden_paper_damage.tsv on both branches of PC A:\Project\openfo3-integrate (tree was clean at start, integrate=a5ab180 / main=e933c79; only that one file modified on each branch; staged by explicit path).
- PC real-data test `cargo test --offline -p fo3_combat --test golden_real_data paper_damage` (cargo.exe direct, windowless): integrate — paper_damage_matches_independent_golden ok, 1 passed / 0 failed (34.37s); main — ok, 1 passed / 0 failed (29.28s). MG-54 residual is now CLOSED.
- Commits (no push): integrate = ff9d9e5, main = 5696ac2. Branch restored to integrate, tree clean.
- PC home scratch deleted: vv109_extract_data.py / vv109_extract_out.txt / vv109_golden_gen.py / vv109_golden_new.tsv (plus VV-109F's own vv109f_* transfer/log files); vv109* remaining = 0.
- FULLTEST not run (owner stop order). Evidence: vv-109f/evidence.md.

## STATE (VV-109F): DONE — golden placed on both PC branches, real-data test passes on both, integrate=ff9d9e5 / main=5696ac2, no push.
