# S2-V-NAMING-B verification — VERDICT: PASS (2026-12-05)

Target: worktree A:\Project\openfo3-s2-w12 (port/s2-w12), commits
ebe81e0 (fo3_render) + a095687 (fo3_save) + ffb158d (fo3_script) on base
2413b32. Worktree clean at verification time. No code was fixed by this
lane (verification only).

## Independent re-audit

1. **Comment-only property — proven two independent ways.**
   (a) Line-pair analysis of the full -U0 diff 2413b32..ffb158d
   (scratch: step2-scratch-v-naming-b/check_diff.py + full.diff):
   265 changed line pairs across 17 files; EVERY pair has a //
   comment marker and a byte-identical code prefix before the first
   //; zero problems.
   (b) Full-file comment stripping (strip_compare.py, string/char-aware
   Rust comment stripper) on before (2413b32) vs after (ffb158d)
   versions of all 17 touched files: stripped code IDENTICAL in
   17/17 files.
2. **fo3_script FUN_-prefix strip (special-care item): NOT a code
   rename.** 236 of the 265 pairs are pure `FUN_`-removals inside the
   comment part only (verified mechanically: comment text with FUN_
   removed == new comment text, code prefix identical). The strip
   touched only `// FUN_<Name> = N` label comments, leaving the bare
   canon script-command names (e.g. `// GetDistance = 1`). No code
   identifier was renamed anywhere in the three commits, so there are
   no use sites to reconcile; the rename map is the lane's
   apply_renames.py (35 asserted substring rules + the label strip),
   whose replacements are descriptive phrases, not decompiler-derived.
3. **Remaining decompiler identifiers:** `git grep -E
   'FUN_|DAT_|Cls_|GlobalObjectO2'` over all 10 NAMING-B crates
   (fo3_bsa, fo3_nif, fo3_physics, fo3_render, fo3_save, fo3_script,
   fo3_gamebryo_core, fo3_navigation, fo3_vfs, fo3_testbed) in w12:
   zero matches (grep exit 1), in code AND comments.
4. **Descriptive-name spot-check (15):** fo3_script — GetIsSex,
   SexChange, GetIsID, GetDead, GetDistance, GetLevel, GetIsRace,
   GetIsClass (bare canon command names, English, no FUN_/hex);
   fo3_save/fo3_render — 音声パスから .lip パスへの変換, LIP ストリーム
   のオープン, セーブファイル書き込み処理/読み取り処理, セーブ
   バージョン算出処理, セーブ名前空間の formID 符号化処理, クエスト
   変更の書き込み/読み取り, フォームタイプ逆引き表 (the DAT_
   replacement). All describe the function/global they annotate; none
   is a decompiler-style identifier. Note: the fo3_save/fo3_render
   replacements are descriptive Japanese phrases matching those files'
   existing comment language (the port's comments are Japanese
   throughout); the fo3_script replacements are English command names.
5. **Scope:** the 17 touched files are all inside the assigned crates
   (fo3_render/src/lip.rs; fo3_save/src/{buffer,file,header,payload,
   record}.rs; fo3_script/src/functions/*.rs ×11). No file outside the
   assigned crates was touched. The other 7 assigned crates contained
   zero decompiler identifiers (grep above) and were correctly left
   untouched.

## Scoped build+test (PC, windowless, CARGO_TARGET_DIR=A:\tmp\s2t-w12, JOBS=6)

Disk pre-check: A: 120.93 GB free / C: 32.66 GB free (floor 30 GB — OK).
- `cargo check -p fo3_render -p fo3_save -p fo3_script` — PASS (exit 0;
  one pre-existing manifest warning re unused `pollster` dep in
  fo3_render, unrelated to this change).
- `cargo test -p fo3_render -p fo3_save -p fo3_script` — PASS
  (exit 0): **98 passed / 0 failed / 1 ignored** across 8 test binaries
  (41 + 1 + 9 + 5 + 42 passed; remaining binaries 0 tests).

## Verdict

**PASS.** Scope flipped to verified-PASS: the naming-sweep rows for
NAMING-B's crates as present in w12 — 39 address-form occurrences
(fo3_render 8, fo3_save 31) plus 236 fo3_script FUN_<Name> label
comments — all renamed descriptively, comment-only, zero decompiler
identifiers remaining in the 10 assigned crates, build+tests green.
Recorded in STEP2-STATUS.md; semaphore: S2-V-NAMING-B done, slot
released.
