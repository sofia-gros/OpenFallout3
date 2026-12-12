# Phase 0 (Measurement) — live status

**STANDING RULE (owner, 2026-12-04 03:09): 「既存コードも100%正しいかテスト必須」
— existing repo code is NOT trusted by default. Every existing implementation
must be TESTED for 100% correctness against the original (differential tests
over real data). In all Phase 0 outputs, coverage is marked VERIFIED (ran over
real data) vs CLAIMED (docs/code say so, untested). Nothing is "implemented"
on the strength of code merely existing. Later phase lanes inherit this rule.**

Started 2026-12-04 ~03:00 JST. Repo tree A:\Project\OpenFallout3 is READ-ONLY
(staged-changeset decision pending). All work products: PC
A:\Project\openfo3-re\notes\ / staging\, mirrored to ~/workspace/openfallout3/phase0/.

- 03:00 — Read PLAN.md Phase 0 + V1–V5, COMPARISON.md. Beginning PC recon:
  openfo3-re layout, step-5 staging scripts, repo crate layout.
- 03:05 — Recon: step-5 staging has Python census scripts (headers only) +
  notes/bsa_census.json (per-file BSA offsets) to reuse. Repo crates mapped
  (fo3_esm records/*.rs = typed parsers; fo3_script vm.rs/opcodes.rs/
  conditions.rs; fo3_nif blocks/*). Copying those sources to VM (read-only)
  for exact extraction of: NIF 47 types, VM opcodes, CTDA impl list + staged
  fixes, per-parser consumed subrecords.
- 03:08 — Repo-side extraction done on VM: NIF dispatch = 48 names / 47 typed
  structs (BSRotAccumTransfInterpolator shares NiTransformInterpolator arm);
  CTDA working-tree implemented = 10 function indices {35,53,56,58,59,70,72,
  80,131,427}; staged fixes = GetDistance 53→35, GetScriptVariable 427→53,
  +GetIsVoiceType 427 arm added. Per-parser consumed-subrecord sets extracted
  for all 38 parser rows (37 typed + OTFT), zero file-level leftovers.
  KEY FINDING: repo execute_bytecode does not decode real SCDA framing at
  all — it matches bare function ids (0x49/0x52/0x70/0x71/0x78) in the u16
  stream. SCDA census therefore derives framing empirically from SCTX/SCDA
  pairs in the data itself.
- 03:10 — ESM walk DONE (PC, 11.5 s): 932,174 records — reconciles EXACTLY
  with step 5; 0 walk anomalies. CTDA total 65,688; SCDA blobs extracted:
  9,992 (SCPT + INFO/TERM result scripts). NIF census DONE (PC, 24.5 s):
  NIF 17,172 files / 526,096 blocks / 145 distinct types (1 file failed:
  the v20.0.0.4 one); KF 3,572 files / 241,018 blocks / 19 distinct types
  (5 v20.0.0.4 files failed header parse — expected, repo parser also
  rejects non-20.2.0.7). File totals reconcile exactly with step 5.
- 03:12 — Owner rule (03:09) folded in: harness must exercise existing
  parsers/VM/CTDA as-is over the full population and report divergences;
  census outputs carry VERIFIED vs CLAIMED marks.
- 03:15–03:35 — SCDA framing derived empirically from SCTX<->SCDA pairs
  ([op u16][len u16][data]; calls = 0x1000+fn; 0x1C = ref-statement prefix;
  Begin carries a body-size that checksums every block). Census walker
  validates 9,992/9,992 blobs exactly. Function names assigned by
  order-preserving SCTX<->SCDA voting (top names at 100% confidence).
  VERDICT: all 5 of the repo VM's function ids are wrong for FO3
  (SetStage real 0x39 not 0x49; AddItem real 0x02 not 0x52 — 0x52 is
  RemoveItem; Unlock 0x73 not 0x78; Enable 0x21 not 0x70; Disable 0x22
  not 0x71) and its framing does not exist in real SCDA.
- 03:30 — Four census reports built in ~/workspace/openfallout3/phase0/:
  census-nif.md (154 distinct types occur; 47 have dispatch arms = CLAIMED;
  NIF block coverage 86.8% by volume), census-scda.md (10 structural
  opcodes + 175 statement-level call functions), census-ctda.md (130
  distinct indices; working tree covers 56.8%, fallback exposure 43.2%),
  audit-subrecords.md (488,059 dropped subrecord occurrences of 3,384,286
  across typed types; worst: REFR 135,722, PACK 44,209, CELL 41,732,
  NPC_ 40,615).
- 03:38 — Harness built on PC (A:\Project\openfo3-re\tools\diff-harness)
  and smoke-ran: GMST 561/561 parse Ok, 0 drops (VERIFIED clean);
  VM mode: execute_bytecode returns Ok on 9,992/9,992 blobs while its
  decode consumes 0 bytes / fires 0 ops (VERIFIED non-functional);
  CTDA mode reproduces the census numbers. Report: phase0/harness-report.md.
- 03:40 — NOTE: the §4 staged-changeset decision was executed by another
  lane during Phase 0: branch port/staged-changeset @ f2ad34e ("Preserve
  pre-port staged work...") on top of 58cfc508; tree clean. Phase 0
  results are unaffected (analysis used the same working-tree content;
  "committed tree" figures refer to 58cfc508 via staged-diff.txt).
- 03:41 — PHASE 0 COMPLETE. All five items delivered.
