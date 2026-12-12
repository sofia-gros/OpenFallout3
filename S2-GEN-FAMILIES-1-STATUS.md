# S2-GEN-FAMILIES-1 status — census + generation-prep (VM-side only)

Lane: S2-GEN-FAMILIES-1. No ledger edits, no worktree edits, no PC builds/tests.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-families-1/

## Progress
- 2026-12-05 07:28 JST start. Ledger census over audit/chunks/*.tsv (937 files):
  verdict totals — 現代化層 51,013 / 関数がない未実装 27,494 / 関数あるが中身が違う 838 /
  合格 1,297 / PASS 19 / データ差異 286 / 移植側にのみ存在 238 / SPLIT-FOLDED 226 / NOT-YET-READ 4.
  Remaining work (未実装+中身が違う) = 28,332 rows.
- Template clustering (normalized canon_trace keyword sequences) + targeted family
  predicates run; ranked table in final report / census file in scratch.
- Worked example (excluded from ranking): F3BLK-CA Setting-registration family —
  exact template rows 1,395 (ledger-S026 f3blk_00ca0000: 1,273 + f3blk_00ce0000: 122);
  per-row params = .data object VA, name string, value bits; already flipping in
  25-row batches (BATCH-50/52/53 record CA-1..CA-4).
- TOP FAMILY chosen: NiRTTI global-object initializers — 468 rows, all ledger-S052,
  canon file src/generated/global_object_initializers_o2.cpp, ctor NiRTTI(name, base).
  Extraction from VM exe copy in progress (see scratch/extract_rtti.py).

## Result (2026-12-05)
- Census: scratch/FAMILY-CENSUS.md — 12 ranked generation families + worked
  example (F3BLK-CA Setting registration, 1,395 rows, excluded) + raw clusters
  rejected as non-generatable (SIG;RET 1,493; stray SIG;CALL ~686; Havok 1,539).
- TOP family = NiRTTI global-object initializers: 468 rows, ledger-S052 only.
  Drafted 429/468 from VM exe bytes (extract_rtti.py + scan_rtti.py):
  parameter table scratch/rtti_parameter_table.tsv; draft module
  scratch/rtti_objects.rs (fo3_gamebryo_core; 429 statics + slice + tests;
  decompiler-identifier grep = 0). 39 GAP rows excluded & named in the table
  (no initializer call site in this exe; parameters not guessed).
- Notable binary finding: in the VM exe copy the NiRTTI ctor body lives at
  0x007bb010 (store name→+0, base→+4, ret 8); the ledger's stated ctor VA
  0x00a7b610 does not hold that body in this exe. Binary followed as canon.
- No ledger/worktree files edited. No PC work. Draft not compiled (no rustc
  on VM) — follow-up lane must VM-check before any batch.
