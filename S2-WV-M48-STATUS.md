# S2-WV-M48 STATUS — drafting lane (nianimation small-file bundle wave)

- Started: 2026-12-07 07:57 JST
- Candidates: 801 rows (wave-M-48.tsv) across ~110 canon files under src/gamebryo2.2/corelibs/nianimation
- Landed check: drafted.tsv union across all step2-scratch-* = 3,557 VAs; vm-drafts git logs scanned (only base-plus-draft clones, no extra candidate VAs in commit subjects beyond drafted.tsv); STEP2-STATUS mentions for candidate VAs are re-audit/decision records, not landings.
- Landed already: 2 (006066e0, 007e1050) — excluded.
- Confirmed targets: 799 rows saved to step2-scratch-wv-m48/targets.tsv
- Canon bodies extracted: 594 / 799 (by internal symbol id); rest have no extractable body block in the canon file (named holds at close-out).
- Drafting: smallest self-contained bodies first, in progress.
- Role: drafting only; no flip.
- Drafted: 71 rows in 3 modules (wv_m48_anim_values / wv_m48_anim_interp / wv_m48_anim_misc), scratch = step2-scratch-wv-m48/crate/
- Named holds: 728 rows (step2-scratch-wv-m48/named_holds.tsv) — multi-step bodies with unlanded callees/types, or canon body block not located by symbol id; each deferred to a dedicated follow-up wave for its canon file.
- FIN placement: byte-identical copy into vm-drafts/wv-m48 crates/fo3_gamebryo_core/src/ + lib.rs registration; commit bc727a4.
- Scoped test: running (cargo test -p fo3_gamebryo_core, flock, private target).
- Scoped test run 1: FAIL — 3 E0499 borrow errors, all inside wv_m48_anim_misc test code (multiple seam closures capturing one Vec). Fixed in bulk via RefCell in the two affected tests.
- Adjustment commit: 68f776a (1 file, tests only; an earlier adjustment attempt 0ca5d73 accidentally staged target-private/ and was rewritten before any use — final history contains only bc727a4 + 68f776a above base da77641, tree clean).
- Scoped test run 2 (final): PASS — cargo test -p fo3_gamebryo_core: 1022 passed / 0 failed (plus 0-test doc suite ok). Private target deleted after the test; clone tree clean.
- Final: drafted 71 rows landed (commits bc727a4 + 68f776a), 728 named holds. No flip (coordinator rollup owns counting).
