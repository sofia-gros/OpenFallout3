# S2-GEN-S001-SL5 — STATUS

Lane: S2-GEN-S001-SL5-IMPL (STEP 2, ledger-S001 slice SL-5, ctor groups, worktree A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD 93d81b4 SL-4).
Scope: SL-5 = 20 rows per PAIRS-ANALYSIS §3: R3(5) R11(4) R4(5) R55(2) R57(2) R58(2) — BsExtraData ctor groups in crates/fo3_gamebryo_core/src/extra_data.rs.
Baseline: ledger-S001 843 rows, 312 合格 at dispatch (concurrent batch may raise to 327; does not affect this slice).
Stage 0: status created; PAIRS-ANALYSIS SL-5 section read. STRICT-CTOR status file named in brief (S2-GEN-S001-STRICT-STATUS.md) does NOT exist under that name — using the brief's own 27-VA STRICT-CTOR list as authoritative.
Stage 1 DONE: dedupe candidate table (ledger = canonical ledger-S001.tsv field 5; tree = w27 extra_data.rs @ 93d81b4 grep for new_for_type_<decimal type>).

| ledger line | VA | group | type (dec) | ledger verdict | tree grep | disposition |
|---|---|---|---|---|---|---|
| 703 | 0x0041d330 | R3 | 37 | 合格 | present (STRICT-CTOR) | EXCLUDE already-合格 |
| 708 | 0x0041d480 | R3 | 39 | 合格 | present | EXCLUDE |
| 710 | 0x0041d500 | R3 | 40 | 合格 | present | EXCLUDE |
| 714 | 0x0041d5f0 | R3 | 48 | 合格 | present | EXCLUDE |
| 775 | 0x0041e340 | R3 | 72 | 合格 | present | EXCLUDE |
| 706 | 0x0041d410 | R11 | 38 | 合格 | present | EXCLUDE |
| 720 | 0x0041d6f0 | R11 | 74 | 合格 | present | EXCLUDE |
| 724 | 0x0041d800 | R11 | 49 | 合格 | present | EXCLUDE |
| 777 | 0x0041e400 | R11 | 78 | 合格 | present | EXCLUDE |
| 684 | 0x0041cf10 | R55 | 46 | 合格 | present (new_for_type_46, vec![0,0]) | EXCLUDE |
| 818 | 0x0041f380 | R55 | 87 | 合格 | present (new_for_type_87) | EXCLUDE |
| 794 | 0x0041ea90 | R57 | 117 | 合格 | present (new_for_type_117) | EXCLUDE |
| 815 | 0x0041f1c0 | R57 | 83 | 合格 | present (new_for_type_83) | EXCLUDE |
| 804 | 0x0041ed40 | R4 | 29 (0x1d) | 関数がない未実装 | absent | IMPLEMENT |
| 811 | 0x0041f030 | R4 | 53 (0x35) | 関数がない未実装 | absent | IMPLEMENT |
| 813 | 0x0041f120 | R4 | 27 (0x1b) | 関数がない未実装 | absent | IMPLEMENT |
| 830 | 0x0041f8f0 | R4 | 94 (0x5e) | 関数がない未実装 | absent | IMPLEMENT |
| 834 | 0x0041fa20 | R4 | 115 (0x73) | 関数がない未実装 | absent | IMPLEMENT |
| 825 | 0x0041f6c0 | R58 | 120 (0x78) | 関数がない未実装 | absent | IMPLEMENT |
| 826 | 0x0041f740 | R58 | 121 (0x79) | 関数がない未実装 | absent | IMPLEMENT |

Shrinkage: 20 → 7 rows. All 13 R3/R11/R55/R57 rows were already implemented by STRICT-CTOR @ d4b9d74 and flipped 合格 in the canonical ledger — excluded up front, NOT re-implemented. No 現代化層 rows in SL-5. Survivors: R4 (5) + R58 (2).

Stage 2 DONE: binary verification (exe MD5 cca1519163124089e768cfe336c416a5 ✓, capstone listings in step2-scratch-gen-s001-sl5/dis.txt):
- R4 (all 5, identical skeleton, only type byte + vtable differ): SEH frame; type byte store; [this+8]=0; vtable store; heap ALLOC(8); on success zero both member dwords; store member pointer (or 0 on alloc failure) at payload+0; return this. NO member ctor call (defect D-P3 confirmed from binary). Vtables: t29 0xdb71d4, t53 0xdb71e0, t27 0xdb71ec, t94 0xdb724c, t115 0xdb7258 (vtables are not modelled as payload values in this module, per landed convention).
- R58 (both rows): SEH frame; type byte store; [this+8]=0; vtable store (t120 0xdb7234, t121 0xdb7240); payload+0 = 0; then a global-list walk whose loop register is loaded from a constant-0 register and compared equal to 0, so the loop body (indirect interlocked call + vtable call + payload re-zero) NEVER executes. Observable behaviour = plain no-arg ctor with payload dword 0 = 0. The trace rendering of a member-container ctor is not what the binary does on any execution path.

Modelling decisions (DISCLOSURES for the RA):
- D-SL5-1 (R4 member pointer): canon payload dword 0 holds a real heap pointer (non-zero on alloc success) to an 8-byte zeroed pair outside the entry. Following the landed SL-3 paired-pointer precedent in this same file (set_or_remove_paired_pointer doc), an external heap object has no model counterpart, so the generated payload dword 0 is represented as 0. The member's existence/zeroed contents and the alloc-failure → 0 branch are disclosed in the code doc comments; the success-branch pointer VALUE is the one element not represented (same accepted modelling as the landed paired-pointer group and type 95's embedded table pointer).
- D-SL5-2 (R58 dead walk): the global-list walk is provably dead (register constant 0). Modelled as no effect. If the RA reads the walk differently, this is the element to judge.
- SEH/cookie frame: plain control flow per landed convention, not modelled.

Stage 3 DONE: implemented in w27 extra_data.rs (+137 lines, insertions only): module-doc paragraphs for both groups; new sections after the strict-ctor group — 部材確保つき構築子群 (new_for_type_29/53/27/94/115) and 容器つき構築子群 (new_for_type_120/121); 3 discriminating tests (member_and_container_ctor_tables_cover_every_row, every_member_ctor_builds_single_dword_entry, every_container_ctor_builds_empty_head_entry — type-byte exactness incl. the 0x78-hex vs decimal-78 trap, payload length exactly 1, payload dword 0 = 0, empty link).

Stage 4 DONE: scoped PC check+test (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-w27, script A:\Project\openfo3-re\staging\run-sl5.ps1): cargo check OK (2 pre-existing manifest warnings only); cargo test -p fo3_gamebryo_core = **131 passed, 0 failed** (128 baseline + 3 new, exactly as expected). Pre-commit process check: no cargo/rustc running against w27 (the cargo/rustc seen in the build script's telemetry tail were that run's own finishing processes; a follow-up process-list query returned none).

## COMMIT (COMMIT-THEN-RECORD)
- Commit: **78f77cd** on branch port/s2-w27, stacked on 93d81b4 (SL-4). Local only, no push. Tree clean after commit.
- Implemented rows (7):
  - L804 0x0041ed40 type 29 — BsExtraData::new_for_type_29 (member-alloc ctor)
  - L811 0x0041f030 type 53 — new_for_type_53 (member-alloc ctor)
  - L813 0x0041f120 type 27 — new_for_type_27 (member-alloc ctor)
  - L830 0x0041f8f0 type 94 — new_for_type_94 (member-alloc ctor)
  - L834 0x0041fa20 type 115 — new_for_type_115 (member-alloc ctor)
  - L825 0x0041f6c0 type 120 — new_for_type_120 (container ctor, dead walk)
  - L826 0x0041f740 type 121 — new_for_type_121 (container ctor, dead walk)
- Excluded rows (13, all already-合格 via STRICT-CTOR @ d4b9d74, NOT re-implemented): L684 0x0041cf10, L703 0x0041d330, L706 0x0041d410, L708 0x0041d480, L710 0x0041d500, L714 0x0041d5f0, L720 0x0041d6f0, L724 0x0041d800, L775 0x0041e340, L777 0x0041e400, L794 0x0041ea90, L815 0x0041f1c0, L818 0x0041f380.
- Slice shrinkage: 20 → 7 implemented, with reasons above. No ledger edits, no flips (RA/CK/batch chain follows).

## Telemetry at build
RAM free 15,970 MB / 32,690 MB total; GPU 3,239 MiB / 8,188 MiB used; A: free 93.5 GB; C: free 33.3 GB (both above the 30 GB floor).

## Disclosures (for the RA)
- D-SL5-1 and D-SL5-2 as recorded in Stage 2 above: R4's success-branch member pointer value is represented as 0 per the landed paired-pointer precedent (member existence, zeroed 8-byte contents, and alloc-failure → 0 are exact); R58's global-list walk is provably dead code in the binary (constant-0 walk register) and modelled as no effect.
- No other modelled/unproven elements. Vtables are not represented as values anywhere in this module (landed convention).

DELIVERABLE COMPLETE.
