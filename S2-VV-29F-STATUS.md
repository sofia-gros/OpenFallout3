# S2-VV-29F — nipath.cpp (ledger-G074) verification (fresh-eyes successor of VV-29)

File: src/gamebryo2.2/corelibs/nisystem/nipath.cpp — GameBryo's in-place path-string utilities: they standardize backslash separators, strip "\.\" segments and "\.." parent segments, and build a bounded-buffer absolute path from a base + relative path (used whenever the engine resolves asset/file paths).

Queue reconciliation: grep of audit/chunks/ledger-G074.tsv (field 3 = this file, field 5 != 合格/現代化層) gives exactly 4 rows (lines 46–49): 008a0290, 008a0300, 008a0360, 008a0440. Matches the landscape's "4 queue rows" — no discrepancy.

Draft source traced: census pointers → real module `crates/fo3_gamebryo_core/src/b016r_path.rs` in vm-drafts/b016r @ cfb64f1. Verified actual .rs code exists and read it in full (not a mention-match). Canon read in full: f3_decomp nipath.cpp plus helper bodies in f3_decomp/src/gamebryo2.2/corelibs/nisystem/console/nipath_console.cpp (predicate @0x00aa2cc0, SkipPathPrefix @0x00aa2c50).

Note on predecessor: the brief said VV-29 died before producing work, but on disk VV-29 had in fact completed (status file + clone + commit 51531bf). VV-29F did NOT rely on it: all traces below were rebuilt independently from canon + draft; VV-29's diff was read only afterwards as a cross-check and agreed with my independent findings on every point.

## Element traces (canon vs draft), per row

### 008a0290 — slash standardization (bool, in-place)
- Canon: changed=false; if(!path) return false; len=strlen; prevSlash=false; out=0; for i in 0..len: c=path[i]; if c=='/' {changed=true; c=0x5c}; isSlash=(c==0x5c); if isSlash&&prevSlash&&i>1 {changed=true} else {path[out]=c; prevSlash=isSlash; out++}; path[out]=0; return changed.
- Draft `normalize_path_slashes` (module-private, used by remove_parent_dir_segments): element-for-element identical loop, same drop condition, same changed flag, final NUL write. (The ledger's "port" column pointed at fo3_vfs::normalize_path, a different function that lowercases and never collapses — that is not this file's draft counterpart; the b016r draft is the real one and it matches.)
- Verdict: MATCH.

### 008a0300 — RemoveDotSlash (void)
- Canon: pattern "\.\" (array [4] with NUL); loop: found=strstr(path,pattern); while found: strcpy_s(found, strlen(found), found+2); rescan from start.
- Draft `remove_dot_slash`: same pattern search, copies tail (strlen from found+2, incl. terminating NUL write) onto found, rescans from start until none. Identical trace.
- Verdict: MATCH.

### 008a0360 — RemoveParentDirSegments (void) — DIVERGED in draft, fixed by me
Canon sequence: standardize(path); RemoveDotSlash(path); if predicate(path) { strip leading '.'/'\\' chars } else { path = SkipPathPrefix(path) }; end = path+strlen(path)+1 computed ONCE; loop strstr "\.." (pattern 0x002e2e5c): *found=0; dst=strrchr(path,'\\'); if dst {src=found+3} else {src=found+4; dst=path}; remaining=end−src; if remaining>0 copy remaining bytes dst[k]=src[k]; rescan.
Draft divergences found (all in helper models / loop bookkeeping, main pattern logic otherwise same):
1. Predicate: draft model was `path[0]=='\\'` only. Canon predicate (nipath_console.cpp): len<2→true; [0] '\\' or '/'→false; else true iff [1]!=':' or (toupper([0])−'A')>25. Draft took the wrong branch for ".\\x", 1-char strings, and all drive forms.
2. SkipPathPrefix: draft model was drive-only +2/0. Canon: 2-char prefix match → strchr(path+2,'\\')+1; 1-char prefix match → +1; drive letter+':' → +2 plus +1 iff next char is '\\'. Prefix constants' contents are extern in canon text; identity "\\\\" (2-char) and "\\" (1-char) is the only reading consistent with compare lengths 2/1, the subsequent strchr/skip operations, and post-normalization inputs (all '/' already converted to '\\') — recorded as structural deduction, same caveat as any re-audit must re-confirm.
3. `end`: draft recomputed len+1 per iteration; canon computes it once before the loop.
4. No-preceding-separator edge: draft used src=end−1 when found+3>=len and wrote path[dst]=0 when remaining<=0. Canon: src=found+4 unconditionally (found+3 pointer is non-null), remaining<=0 → no copy, string stays truncated at found (canon writes *found=0 before strrchr; draft never truncated). Draft's start-NUL write emptied the string where canon leaves the truncated prefix.
Fixes applied in my clone (see below): canon predicate `is_relative_path`; canon `skip_path_prefix_len` (UNC/single-slash/drive forms); `end` computed once; *found=0 truncation restored before the preceding-separator search; src unconditionally found+4 in the no-separator case; no write when remaining<=0.
Canon UB (out of target per RULES, recorded, safe stand-ins used): SkipPathPrefix strchr-NULL+1 when a UNC path has no further '\\' → stand-in returns len (empty remainder).

### 008a0440 — BuildAbsolutePath (size_t) — own logic matched; inherited 008a0360 divergence via callee, fixed by me
- Canon: stBaseLen=strlen(base); stRelLen=strlen(rel); bAppendSlash=(base[stBaseLen−1]!='\\'); stTotalLen=base+(append?1:0)+rel+1; if outSize<total {if outSize>0 out[0]=0; return 0}; strcpy_s(base); if append strcat_s("\\"); strcat_s(rel); RemoveParentDirSegments(out); return strlen(out).
- Draft `build_absolute_path`: identical lengths, append condition, overflow contract, copy/concat order, callee call, return. Only divergence was via the callee (008a0360), now fixed.
- Canon UB (out of target, recorded): stBaseLen==0 reads base[−1]; draft's guard (no append when base_len==0) kept as safe stand-in.

## Final classification

- 008a0290: (a) matched as drafted (flip-ready)
- 008a0300: (a) matched as drafted (flip-ready)
- 008a0360: (b) fixed by VV-29F — needs independent re-audit (NOT flip-ready)
- 008a0440: (b) fixed by VV-29F via callee fix; own logic matched as drafted — needs independent re-audit (NOT flip-ready)
- (c) holds: none. The two UB items above are canon undefined behaviour (out of target), not holds. One residual re-audit note: the SkipPathPrefix prefix constants' contents ("\\\\" / "\\") are a structural deduction from canon branch structure, not spelled in canon text.

## Work log

- Clone: ~/workspace/openfallout3/vm-drafts/vv-29f (git clone --local from vm-drafts/b016r @ cfb64f1, branch nextwave-b016-rest-draft; origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; identity sofia-gros <sofiagros4@gmail.com>; NEVER pushed)
- Commit: bfa7f03 "VV-29F: fix nipath RemoveParentDirSegments helpers to canon trace" (1 file, b016r_path.rs)
- Tests: scoped `cargo test -p fo3_gamebryo_core b016r_path` under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (deleted after): 11 passed / 0 failed (5 pre-existing + 6 new canon-edge tests: drive/root/UNC/dot prefixes, trailing "\.." with and without preceding separator). FULLTEST not run (owner stop order).
- No FUN_/DAT_ identifiers in the touched port file (grep-verified). File is 340 lines (under the tree's 400-line rule).
