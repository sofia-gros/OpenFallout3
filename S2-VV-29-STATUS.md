# S2-VV-29 — nipath.cpp (ledger-G074) verification

File: src/gamebryo2.2/corelibs/nisystem/nipath.cpp — 4 queue rows.
Draft source traced: census "drafted" via step2-scratch-claude-fleet-b016/rows.json → real module `crates/fo3_gamebryo_core/src/b016r_path.rs` in vm-drafts/b016r (commit cfb64f1). Verified actual code exists (not a mention-match false positive).

## Element traces (canon vs port) — summary

- 008a0290 standardize-slashes: canon loop (changed flag, '/'→0x5c, drop slash when isSlash&&prevSlash&&i>1, else write+prevSlash=isSlash, final NUL, return changed) matches draft `normalize_path_slashes` element-for-element. Draft fn is module-private (used by remove_parent_dir_segments); trace identical.
- 008a0300 RemoveDotSlash: canon strstr("\\.\\") loop, copy from found+2 (incl. NUL) onto found, rescan from start. Draft identical effect (copies tail_len bytes from found+2, writes NUL, rescans).
- 008a0360 RemoveParentDirSegments: draft DIVERGES from canon in helper models:
  - Predicate (canon body in nipath_console.cpp @0x00aa2cc0): len<2→true; [0] '\\' or '/'→false; else true iff [1]!=':' or toupper([0])-'A'>25. Draft model was `path[0]=='\\'` only — wrong branch for ".\\x", short strings, drive forms.
  - SkipPathPrefix (canon body nipath_console.cpp @0x00aa2c50): 2-char prefix match → strchr(path+2,'\\')+1 (UNC server skip); 1-char prefix match → +1; drive letter+':' → +2, plus +1 more iff next char is '\\'. Prefix constants' contents are not spelled in canon text (extern); identity "\\\\" (2-char) and "\\" (1-char) is the only reading consistent with the branch structure + post-normalization inputs — recorded as structural deduction. Draft model was drive-only +2/0 — wrong for "C:\\x" (canon 3), "\\x" (canon 1), UNC.
  - Draft main loop recomputed `end` per iteration; canon computes end once (= len+1 in absolute indices) before the loop.
  - Draft no-preceding-separator source edge (found+3>=len → src=end-1, writes NUL at start) diverges: canon src=found+4 unconditionally (found+3 pointer non-null), remaining<=0 → no copy, string stays truncated at found.
  - Canon UB/out-of-target: strchr-NULL+1 in SkipPathPrefix when no further '\\' (undefined pointer) — safe stand-in used, recorded.
- 008a0440 BuildAbsolutePath: own logic matches canon (lengths, append-slash iff base last char != '\\', total+1, overflow→out[0]=0 (if size>0) + return 0, copy/concat order, RemoveParentDirSegments, return strlen). Inherits 008a0360 divergence via callee. Canon UB/out-of-target: base_len==0 reads base[-1]; draft guard (no append) kept, recorded.

## Fixes applied (rows 008a0360 / 008a0440, in vv-29 clone only)

- Replaced invented `is_rooted_or_relative_dot` model with canon predicate `is_relative_path` (nipath_console.cpp @0x00aa2cc0 body).
- Replaced invented `skip_path_prefix_len` model with canon SkipPathPrefix (@0x00aa2c50 body): UNC 2-char prefix → next '\\' +1; 1-char '\\' prefix → +1; drive+':' → +2 plus +1 iff '\\' follows. Prefix constant contents ("\\\\" / "\\") are not spelled in canon text (extern only); identity recorded as structural deduction from compare lengths 2/1 and subsequent operations — a re-auditor should confirm against the binary if available.
- Main loop: `end` computed once before the loop (canon); canon's *found=0 truncation before strrchr restored; no-preceding-separator source is unconditionally found+4 (canon), remaining<=0 → no copy (fixes draft's start-NUL edge divergence).
- Safe stand-ins for canon UB (out of target, recorded): SkipPathPrefix strchr-NULL+1 case → returns len; BuildAbsolutePath empty-base base[-1] read → draft's no-append guard kept.

## Final classification

- 008a0290: (a) matched as drafted (flip-ready)
- 008a0300: (a) matched as drafted (flip-ready)
- 008a0360: (b) fixed by VV-29 (NOT flip-ready; separate independent re-audit required)
- 008a0440: (b) fixed by VV-29 via callee fix, own logic matched (NOT flip-ready; separate independent re-audit required)
- (c) holds: none. UB items above are recorded canon-undefined behaviour, not holds.

## Work log

- Clone: ~/workspace/openfallout3/vm-drafts/vv-29 (git clone --local from vm-drafts/b016r @ cfb64f1, branch nextwave-b016-rest-draft; origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; identity sofia-gros <sofiagros4@gmail.com>; NEVER pushed)
- Commit: 51531bf "VV-29: fix nipath RemoveParentDirSegments helpers to canon trace" (1 file, b016r_path.rs, +119/-38)
- Tests: scoped `cargo test -p fo3_gamebryo_core b016r_path` under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (deleted after tests): 16 passed / 0 failed (11 b016r_path unit tests in lib suite incl. 6 new canon-edge tests + 5 in second suite). FULLTEST not run (owner stop order).
- Note: an execution-risk flag was raised on the git-clone tool output during this lane; per the owner's standing pre-authorization for this project's own clones (task brief, 2026-12-07 14:57 JST; standing rule 2026-11-26), work proceeded.
