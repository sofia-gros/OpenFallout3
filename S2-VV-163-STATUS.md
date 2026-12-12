# S2-VV-163 STATUS (f3blk_00420000_o2.cpp / chunk S002 primary audit)

- Started 2026-12-08 12:16 JST. Classification only; no code changes, no ledger flips.
- Canon: f3_decomp/src/f3staging/f3blk_00420000_o2.cpp (46,800 lines) — confirmed.
- Binary: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 — matches task value.
- Chunk: S002 confirmed via audit/chunks.tsv. Ledger ledger-S002.tsv has 595 data rows:
  合格 15 / 現代化層 139 / バグ修正済み 0 / 関数がない未実装 440 / 関数あるが中身が違う 1.
- Undetermined (audit target) = 441 rows (440 + 1), counted mechanically.
- Canon trace grounding: ledger canon_trace FUN_/DAT_ tokens verified present in the
  canon segment for 440/441 rows (exception: markerless 0044edb0).
- Draft location search (VA grep over vm-drafts + top-level wave/mg dirs):
  432 rows have vm-drafts hits; 8 short rows only in mg-66/payload + vv-143 short_rows_4.rs;
  0044edb0 nowhere (no-draft). Paired-VA comment headers resolved (00421ef0 etc.).
- Method: per-row element comparison of canon body/trace vs draft body
  (constants incl. .rdata/float precision, call count/order/args, guards, assignment order,
  offsets). Seam convention: a named seam invocation preserving count/order/args = call preserved;
  a canon CALL folded into an Option/value input or dropped args = mismatch.
  Float precision checked against binary fstp width/position (x87 80-bit accumulation vs f32).
- Progress: 441 / 441 rows classified. COMPLETE (2026-12-08).
- Canon segments >700 lines (marker-to-marker): 0042ea50 (871), 004348e0 (850),
  00438510 (1053), 0043a040 (851), 0043a670 (931), 0043cda0 (1141), 0043ede0 (2520).

## Final summary (mechanically counted from vv-163/verdicts.json, closes to 441)

- match: 295
- mismatch: 144
- hold: 1 (00434200)
- no-draft: 1 (0044edb0)
- Total: 441 / 441 undetermined rows of chunk S002.
- Per-row list: vv-163/verdicts.tsv (VA, classification, location, basis summary).

## Special notes

### Precision class (binary-verified, x87 80-bit accumulation / single fstps per store)
- Pure-f32 drafts that round per-op where canon accumulates in 80-bit: 00424020, 00432bd0, 00432c00 (mismatch).
- FUN_00f75448 declared `extern float` but promoted to double for `* 100000.0`; f32 draft multiply in 00430df0 = mismatch.
- fnv_FloatToInt is fld/fistp (round-to-nearest, per f3_decomp/include/fnv_asm_helpers.h). Drafts using `as i32`
  (truncation) for it = mismatch: 00435950, 00435a50, 00435b30, 00435870, 00435c00, 00433c10, 0043be50,
  and in large rows 004399f0 (f2i helper), 0043a040, 0043def0 (world-cell coords). Where canon itself uses a C
  `(int)` cast, `as i32` = match (00434880). Dedicated float_to_int seams = match (0043bf10, 00439940).
- Canon double constants (6.999040126800537; DAT_00db88e8 verified in .rdata at file offset 0x9b72e8, LE double)
  with f64 drafts = match (00432ce0, 00434400).

### Recurring mismatch patterns (for the follow-up fix lanes)
- FUN_00c0050a 5-arg cast folded into an Option input or a reduced-arg cast seam (type tokens DAT_… and trailing 0
  dropped): many rows, incl. 00421e00, 00421ef0, 00422420, 004224d0, 004204c0, 00421cf0, 00423d40, 004246b0,
  0042e8e0, 00437650, 0043bc30, 0043bc90, 0043c730, 004348e0, 0043def0 (×2), 0042ea50, 0043ede0 (per-form).
  Note the contrast: dynamic_cast has NO traced CALL element, so Option representation = match
  (00420820, 00420ac0, 00420d70).
- Multi-evaluation getters/calls folded to one input/field: GetFileName (00427bc0, 0042be50), GetWorld ×4
  (00438ae0), v116 ×3 (00433340), FUN_00432d10() → bool input (00437150, 00434430), FUN_004d5230() 2nd call
  (00437dc0), v108 → set lookup (00437dc0), FUN_00aa2d00() → val20 field (00438510), ReloadHeight(0) →
  height_now field (0043a670).
- Bounded string copies (strcpy_s/strcat_s/sprintf_s with 0x104/260 or remaining-size limits) replaced by
  unbounded format!/String: 0042cee0, 00429980, 0042d8b0, 00429a80, 0042d4e0, 0043e5c0, 0042d160, 0042ea50.
- Constant args dropped from seam/event calls: 0043c300 (null_ref), 004278c0 (Write size 4), 00429510 (Add
  trailing 0), 00429750/004297f0 (FUN_00427340's 0), 004256f0 (vf00(1)'s 1), 004374e0 (item arg), 00433f00
  (FUN_004d81b0(0)'s 0). Accepted exception class: a dedicated named seam whose identity is exactly that call may
  carry fixed args internally (00434810, 004353f0, 00437990, 0043ccd0).
- Event-model compression (multiple canon calls → one event): 00439720 (terrain_clear 3→1), 0042f6e0, 00436b40
  (GetMultiBound/GetShape/SetCullResult(0) → cull0), 0043a670 (world-branch 4 calls → 2 records).
- InGrid(x)/InGrid(y) predicate loops replaced by a single square grid_extent: 00436b40, 00437dc0.
- Single canon TlsGet split into tls_lookup+tls_create = mismatch (004322d0, 00432380); where canon itself has
  TlsGetValue + FUN_0042ba10 as two calls, get/create seams = match (00431160).
- Individual: 004365d0 log string byte difference (canon "seconds. Total" 1 space vs draft 2 spaces, byte-checked);
  0043ba00 draft implements create+register where canon body is only ~SettingT(); 00430ae0/00430df0 added
  per-iteration refcount decrements not in canon; 00438c80 corner computed from GetGridsToLoad value instead of
  DAT_0106e9cc; 0043ede0 drops the final FUN_00508dc0() call before v14().
- 00437150 is the ledger's single pre-existing 関数あるが中身が違う row: the refresh/scale parts match; only the
  FUN_00432d10() check-call snapshot differs (the ledger's old OrbitCamera port is a wholly different implementation).

### Hold / no-draft
- hold 00434200: canon's GetCurrent() branch returns the uninitialized local fCurrentHeight when FUN_004d5390
  fails (UB-ish; trace not determinable). The draft's deterministic 0.0 is ungrounded. All other branches
  structurally match. Needs a ruling (treat as bug-fixed special, or define the fallback).
- no-draft 0044edb0: no draft found anywhere (vm-drafts, wave dirs, mg-* searched by VA and symbol). Canon-side it
  is markerless, contained inside 0044ed20 (size 927). No named-hold record found.

### Large-body rows (canon segment >700 lines; split into 1-row lanes in the follow-up wave)
- 0043ede0 (2520, mismatch), 0043cda0 (1141, match — KNOWN case set mechanically verified identical to canon),
  00438510 (1053, mismatch), 0043a670 (931, mismatch), 0042ea50 (871, mismatch), 0043a040 (851, mismatch),
  004348e0 (850, mismatch).

### Borderline patterns recorded for the parent's ruling
- Dedicated-seam fixed-arg folding accepted as match (00434810 handler for FUN_0043c690(…,false), 004353f0
  TexSeams, 00437990 load_model seam, 0043ccd0 call seam for FUN_004de740(true,true)); near-miss kept as
  match-with-note: 00426930 Reset(0,0), 00425cc0 set_name.
- 00424fe0 Contains inlining accepted; 0043be40 bool-vs-int return noted.
- Canon's own oddities reproduced faithfully count as match (e.g. 00435c00's duplicated
  `blockX == DAT_00f493fc && blockX == DAT_00f493fc` exists verbatim in canon).
- Draft-location corrections found during the audit (draftmap errors): 00435fb0 → reatk-b1-420000b b08b.rs
  set_current_cell; 004353f0 → b08b.rs load_texture; 00423840's wv-d hit (und_7b4de0) is a different function —
  the real draft is mg-66 short_rows_4.rs short4_00423840 (match; Value580.value at +0x3c verified in canon struct).
- No decompiler identifiers (FUN_/DAT_/Cls_) remain in the reviewed drafts (renamed seams used throughout).
