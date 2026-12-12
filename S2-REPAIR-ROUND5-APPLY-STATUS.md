# S2-REPAIR-ROUND5-APPLY — STATUS: COMPLETE (with 2 flagged gaps, see below)

Lane: S2-REPAIR-ROUND5-APPLY (VM, ledger edits ONLY, no code). Date: 2026-12-06.
Source spec: step2-scratch-f4-m6-prep/SPEC.md §7 (R-M6-2, R-M6-3 ACCEPTED per brief).
No execution-risk flags encountered.

## Pre-edit findings (verified from the ledger files + f3_decomp units.json)
- All 6 target rows located by (file, VA) primary key at the expected physical lines:
  S018:186 00728140, G019:23 00743580, G021:140 007cbe80, S019:12 00781910,
  G020:20 00762d80, G018:123 0070c9b0. Each VA occurs exactly once as field 1 in its file.
- S018:186 GAP vs brief/SPEC §7: SPEC §7 does NOT literally give replacement strings for
  f2/f3, and its "empty trace" description does not match the live row (f6 already holds the
  six Character vtable resets DAT_00e1447c/e14470/e1441c/e143e8/e143b8/e14374 + gated
  FUN_004fc020(0,0); only the base call to Actor 0x70c9b0 is missing).
  f2/f3 were verified against f3_decomp units.json unit src/f3staging/f3blk_00720000_o2.cpp:
  symbol ??1FUN_00728140@f3m_00728140@@QAE@XZ, size 152 — the live f2/f3 are ALREADY the
  canon values, so they are RETAINED unchanged (no invented text). f5 reclassified and f6
  completed with the base call per SPEC §4 (constructed suffix, FLAGGED for review below).
  Net differing fields on S018:186 = {5,6} ⊆ brief's allowed {2,3,5,6}; f1/f4/f7/f8 identical.
- Trace repairs for the 5 R-M6-3 rows are prose corrections in SPEC, not full replacement
  strings: replacement trace segments are CONSTRUCTED in the ledger's existing trace style
  from SPEC §2.2/§3.1/§3.3/§4 facts and each is FLAGGED for coordinator review below.
- G019 DetectList drain ORDER: SPEC gives the order by OFFSET (+0x254,+0x260,+0x264,+0x258);
  the live trace names the four heads detected/threadDetect/tempDetect/detecting with no
  offset mapping in the prep, so the four blocks cannot be reordered by name without
  inventing a name↔offset mapping. The plain-free correction IS applied to all four;
  the order item is FLAGGED as not mechanically applicable from the prep's facts.

## Edits applied: 6 / 6 rows (backups: audit/chunks/ledger-*.tsv.bak-repair5 ×6, made BEFORE editing;
apply script: step2-scratch-repair5-apply/apply.py; pre-census: step2-scratch-repair5-apply/pre-census.json)
- S018:186 (00728140): f5 現代化層 → 関数がない未実装; f6 += base call (below). f2/f3 retained (verified canon, above).
- G019:23, G021:140, S019:12, G020:20, G018:123: f6 only, verdicts unchanged.

## Constructed trace strings (ALL FLAGGED for coordinator review — built from SPEC facts in ledger style)
- S018:186 f6 suffix: ` ; CALL FUN_0070c9b0() [base teardown: Actor dtor]` (SPEC §4; format copied from Creature row S018:228).
- G019:23: (a) healthBar segment: DetachChild call now followed by `CALL healthBar DecRefCount-pattern (checked, RC+4, after DetachChild)` before `ASN healthBar = 0` (SPEC §2.2 step 3).
  (b) all 4× `CALL delete node->GetItem()` → `CALL DAT_01090a78.FUN_0086ba60(node->GetItem()) [plain free via memory manager, NOT a deleting call]` (SPEC §2.2 step 6).
  (c) everything from `IF(spells)` to the old end replaced with SPEC §2.2 steps 9–20 constructed trace: unk360 dtor+free; unk3ac head drain+zero; unk3cc dtor+free; ASN unk3cc=0; unk418 free+zero; ref34c/ref350 checked decrefs; unk354/unk358 UNCHECKED decrefs (RC+0x0c, result discarded); ref424 checked decref; unk3d4 free; tail phase (unk458/unk454 subobject decrefs at +0x14, ref450/ref44c, ref424 re-run, heads +0x38c/+0x384, vector-iterators over +0x354/+0x34c/+0x30c with dtors 0x424a40/0x424aa0/0xc24b70, embedded heads +0x284/+0x27c/+0x274/+0x26c); base `CALL FUN_00762d80() [base teardown: MiddleHighProcess dtor]`.
  GAP: DetectList drain ORDER by offset (+0x254,+0x260,+0x264,+0x258) NOT applied — prep gives no name↔offset mapping for detected/threadDetect/tempDetect/detecting; reordering would invent the mapping. Coordinator to supply mapping or accept name order.
- G021:140: (a) after SIG inserted `ASN vtable @+0x00 = 0x00e1c8d4 ; ASN vtable @+0x18 = 0x00e1c8c8` (SPEC §3.3 step 1, G018 reset style).
  (b) `ASN head = list` → `ASN head = list @+0x80 [head base pinned by proof]`.
  (c) closing `[head base offset unpinned — see risk]` → `[tail second drain of the SAME @+0x80 head - head base PINNED by proof (dtor lea ebp,[esi+0x80]; ctor 0x7c8280 zeroes +0x80/+0x84 pair; consumer 0x7c8650 tests +0x80/+0x84 as list-empty); no second head exists]` (SPEC §3.3 gate).
- S019:12: (a) `IF(unk48) ; CALL unk48->Destroy(true) ; ENDIF ; ASN unk48 = 0 ;` → unk60 version (SPEC §4 step 3).
  (b) appended tail phase (SPEC §4 step 34) + base: @+0x9a8 BSSimpleArray header reset 0xe17f64 + destroy-buffer + zeros 9ac/9b4/9b0; ref9A0/ref8F4 Clear; vector-iterator over @+0x7bc (37, stride 8, dtor 0x4d2c90); list7B4 re-run; unk7B0 FUN_00729a60; ref7A0/ref79C re-runs; @+0x78c NiTMap member (reset 0xe17f44, FUN_006bd950, reset 0xe17dd4, FUN_006bd950, NiFree FUN_0089e890); list784 re-run; vector-iterator over @+0x73c (6, 0x0c, 0xc24b70); list70C/list6C0; custom654 FUN_0060ff30; list620/618/60C/604 re-runs; ref5F8 Clear; ref5F0/ref594 re-runs; list570 re-run; `CALL FUN_00728140() [base teardown: Character dtor]`.
- G020:20: final `CALL FUN_007617f0()` annotated `[mid-body helper hook: drains head-ptr @+0x230 (per node: item @node+0x14 -> FUN_004c1230 + checked decref RC+8 + free node), NOT the base dtor]`, then appended tail phase (SPEC §2.1 step 20: ref220 re-run, list1B0, ref138 re-run, unk120 FUN_00475020, ref11C re-run, unk0e4 FUN_00723660, list0D0, list0C8) + `CALL FUN_007637f0() [base teardown: MiddleLowProcess dtor]`.
- G018:123: inserted before the base call: `[tail phase] CALL listF0.FUN_006c8220() ; CALL listE8.FUN_006c8220() ; CALL unkd4.FUN_0076b220() ; CALL unkc4.FUN_0076b220() ; CALL unk8c.FUN_006b7600() ; CALL unk80.FUN_006ad940() ;` (SPEC §3.1 step 11).

## Post-checks: PASS (own recount from raw records, all top-level ledger-*.tsv)
- Census delta vs pre-snapshot (global, 81,427 rows both): 現代化層 51,108 → 51,107 (−1) PASS;
  関数がない未実装 23,071 → 23,072 (+1) PASS; 合格 5,810 → 5,810 (±0) PASS;
  関数あるが中身が違う 654, データ差異 286, 移植側にのみ存在 238, SPLIT-FOLDED 226, PASS 19,
  NOT-YET-READ 4, (no f5) 11 — all ±0 PASS; total rows ±0 PASS.
  Per-file: only ledger-S018.tsv changed counts (現代化層 68→67, 未実装 397→398); other 5 files ±0.
- Diff audit vs .bak-repair5 backups: changed lines == exactly the 6 target rows
  (S018:186, G019:23, G021:140, S019:12, G020:20, G018:123) PASS; line counts unchanged in all 6 files PASS;
  every changed row keeps exactly 8 fields PASS.
- Field-level: 5 trace rows differ ONLY in field 6 PASS. S018:186 differs in fields {5,6};
  fields 1/4/7/8 byte-identical PASS; fields 2/3 byte-identical to backup because already canon
  (units.json-verified) — DEVIATION from the brief's literal "fields 2/3/5/6 differ" expectation,
  FLAGGED: no prep-supplied replacement text exists for f2/f3, and inventing one was prohibited
  by the brief itself. If the coordinator holds replacement f2/f3 texts, they can be applied as a follow-up.
- Row-reference gate: each row re-verified by grep -n on its VA (186/23/140/12/20/123) in the same
  pass before editing, and f5 re-asserted immediately before each edit in apply.py PASS.
- Line endings: all 6 files LF before and after; byte-safe python3 utf-8 split/join on \t PASS.
