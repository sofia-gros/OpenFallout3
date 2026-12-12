# S2-GEN-THUNK-ADJ STATUS — adjudication + design, G-C 103 + G-D 44 (NO implementation)

Lane: S2-GEN-THUNK-ADJ (VM adjudication/design only; no code, no ledger flips, no STEP2-STATUS edits)
Scratch: ~/workspace/openfallout3/step2-scratch-gen-thunk-adj/
Started: 2026-12-06 07:01 JST. Pre-authorization noted (git/build/test on project worktrees pre-authorized 2026-11-26/12-04); this lane is read-only analysis + binary disassembly on VM.

## Prior records found (hypotheses, to re-verify)
- Prep: step2-scratch-gen-thunk-prep/PREP-REPORT.md — G-C=103 tail-call thunks (mov ecx,obj; jmp target: 0x008a8440 x101, 0x00abab70 x1, 0x007fbee0 x1); G-D=44 onexit-only (push thunk; call 0x00c00d1f).
- THUNK-9 (S2-GEN-THUNK-9-STATUS.md): STOPPED G-C on classification conflict — S026 line309 row 0x00ca74f0 same B9/E9 shape classified 現代化層; targets 現代化層 in home ledgers (claimed).
- THUNK-10 (S2-GEN-THUNK-10-STATUS.md): claims G-C "adjudicated modernisation-layer substrate by coordinator 2026-12-05" (TO VERIFY — no adjudication record seen yet) and G-D STOPPED: only 21/44 thunks are mov/jmp; 23 inline; 0/44 objects found in w30 tree.

## Stage log
- [x] 0. Early status written.
- [ ] 1. Reconstruct exact G-C/G-D row lists (ledger,line,VA) from gc-rows.json/gd-table + ledger-S025.
- [ ] 2. Verify alleged coordinator adjudication + S026/S028/home-ledger claims.
- [ ] 3. Independent binary disassembly: G-C bodies+targets+helper; G-D bodies+thunks+dtors (sample + every distinct shape).
- [ ] 4. Re-verify current ledger field-5 for all 147 rows (VA-anchored).
- [ ] 5. Check G-D dependency state in current integrated tree / STEP2-STATUS.
- [ ] 6. Write SPEC.md with per-row verdicts + N3/N4-pattern slices + base recommendation.

## RESULT — COMPLETE (2026-12-06)
SPEC: step2-scratch-gen-thunk-adj/SPEC.md (with full 147-row tables appended).
- G-C 103/103: 現代化層 CONFIRMED (clause 描画エンジン内部; NiSDM/NiRTTI registration substrate; own sweep 103/103 B9/E9, 0 mismatches; targets G023:187/G042:258/G063:11 all 現代化層). DRIFT: rows already formally reclassified 未実装->現代化層 by repair-apply (all 103 verified). Rationale defect in S026:309 record noted (target is init/term registration accessor, not destructor) — text correction only.
- G-D 44/44: still 未実装, zero drift. Dependency NOT hard: G-E precedent (same-lane modelled foreign arrays, flipped) + 3/5 dtors substrate-class. Designed slices GD-1 (21, ~6 tests), GD-2 (17, ~3), GD-3 (6, ~3) in fo3_ui/setting_collection.rs; fallback blocker M-GD-OWNER named.
- No implementation, no ledger edits, no STEP2-STATUS edits by this lane.
