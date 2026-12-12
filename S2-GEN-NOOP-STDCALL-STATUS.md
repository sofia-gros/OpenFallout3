# S2-GEN-NOOP-STDCALL-IMPL — status

Lane: implement the empty stdcall no-op family (38 rows, skeleton exactly `ret IMM`) from GEN-FAMILIES-3 census family #2 — the stdcall sibling of f005_0.
Worktree (PC): A:\Project\openfo3-s2-w53, branch port/s2-w53, base int6 HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (VERIFIED on PC 2026-12-05, clean tree; local clone created, branch port/s2-w53 checked out, git identity set — see BLOCKED note below).
Scratch: ~/workspace/openfallout3/step2-scratch-gen-noop-stdcall/ (verify.py, bodies.json, identity.json)
Local commits only, no push. NO ledger edits (RA follows; coordinator flips).

## *** BLOCKED — execution-risk security notice (2026-12-05 20:02 JST) ***
The exec result carrying the PC clone output was flagged by a system execution-risk check, with instructions not to run/clone/check out/build/test or run git/package-manager commands inside that cloned content, and not to make exceptions on my own. Per that notice I have STOPPED all work inside A:\Project\openfo3-s2-w53 (no further git, no cargo, no file writes into it) and am reporting up: the remaining steps (ledger-line/tree-grep completion inside the tree, implementation, tests, commit) require processing that worktree. The owner/parent must explicitly confirm proceeding before any agent resumes inside w53. All verification work below was done VM-side on the VM exe copy and census data and is COMPLETE and unaffected.

## Verification results (VM-side, complete)
- Exe MD5 re-verified: cca1519163124089e768cfe336c416a5 = brief.
- Own capstone check (verify.py): **38/38 bodies are exactly one `ret IMM`** (bytes C2 imm16 00, 3 bytes, followed by CC padding). No exceptions — both non-SIG-only rows confirmed pure empty (see below).
- Ret-imm = 4 x parameter count from each row's SIG for every row (thiscall row 0x009e3390: ret 4 = its 1 stack arg; `this` in ECX is not stack-cleaned — consistent).
- The 2 non-SIG-only traces: VA 0x00a8ad10 (G077) trace explicitly states empty body, ret 4 — binary C2 04 00 CONFIRMED. VA 0x009e3390 (G290) trace is a compiler-flags record stating "target: C2 04 00 (ret 4, empty thiscall with one stack arg)" — binary C2 04 00 CONFIRMED. Neither excluded; both are pure empty bodies.
- Identity-observability scan (f005_0 RA method): whole-image dword scan + .text classification + rel32 scan for all 38 VAs. **Zero dword occurrences inside .text for all 38 VAs; zero cmp/test comparison operands anywhere.** All dword hits are stored pointer values in .data/.rdata (vtable/callback/table slots, call-through only); rel32 refs are ordinary direct calls (largest: 0x0078c030 with 171 direct calls + 4,660 stored slots — the canonical shared empty callback; 0x00634f80 with 36 direct calls + 790 slots). **Conclusion: NO row is identity-observable; no distinct-function split is required.** Shared functions per ret-imm group + typed registries fully reproduce every row. (RA must still re-run this independently.)
- Ret-imm groups: ret 4 x16, ret 8 x6, ret 12 x3, ret 16 x6, ret 20 x2, ret 24 x2, ret 28 x1, ret 32 x1, ret 44 x1 = 38. Planned port shape (when unblocked): one shared #[inline(never)] empty function per arity group (1..=11 i32 params), one registry array per group (or one enum-typed registry) in the owner crates, signatures carrying the per-row param counts.
- Placement (from owner ledgers, to be confirmed against the tree when unblocked): G069+G072 rows (2, Gamebryo) -> fo3_gamebryo_core (alongside f005_0 reserved_noops); G077+G174+G185+G243+G244+G259+G273+G279+G290 rows (25, Havok) -> the Havok crate on the int6 lineage; G345+G349+S018 rows (11, staging blk files) -> crate owning the staging ledgers' port targets on int6 (to confirm from audit port_trace / tree conventions).

## Candidate table (all verdicts = field-5 関数がない未実装; ledger line + tree grep PENDING — blocked, see above)
| VA | ledger | ret imm | params | file |
|---|---|---|---|---|
| 0x00634f80 | G072 | 8 | 2 | src/gamebryo2.2/corelibs/niparticle/nipsysemitter.cpp |
| 0x007270c0 | S018 | 28 | 7 | src/f3staging/f3blk_00720000_o2.cpp |
| 0x007270d0 | S018 | 44 | 11 | src/f3staging/f3blk_00720000_o2.cpp |
| 0x00727160 | G345 | 24 | 6 | src/staging/blk_00b40000_o2.cpp |
| 0x00727180 | G349 | 20 | 5 | src/staging/blk_00ce0000_o2.cpp |
| 0x0078c030 | G345 | 4 | 1 | src/staging/blk_00a80000_o2.cpp |
| 0x0084c220 | G345 | 32 | 8 | src/staging/blk_00a80000_o2.cpp |
| 0x0090e940 | G244 | 12 | 3 | src/havok/physics/collide/shape/misc/phantomcallback/hkpphantomcallbackshape.cpp |
| 0x0096aaf0 | G349 | 16 | 4 | src/staging/blk_00cc0000_o2.cpp |
| 0x0096ab00 | G349 | 16 | 4 | src/staging/blk_00cc0000_o2.cpp |
| 0x00979f70 | G279 | 4 | 1 | src/havok/physics/dynamics/constraint/hkpconstraintinstance.cpp |
| 0x00981780 | G279 | 4 | 1 | src/havok/physics/dynamics/constraint/hkpconstraintinstance.cpp |
| 0x00981790 | G290 | 12 | 3 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0098c1d0 | G349 | 4 | 1 | src/staging/blk_00d00000_o2.cpp |
| 0x009905c0 | G069 | 16 | 4 | src/gamebryo2.2/corelibs/nimain/nitribasedgeomdata.cpp |
| 0x0099d1a0 | G349 | 4 | 1 | src/staging/blk_00d00000_o2.cpp |
| 0x0099d1d0 | G290 | 4 | 1 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099d1e0 | G290 | 4 | 1 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099d1f0 | G290 | 8 | 2 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099d200 | G290 | 4 | 1 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099d210 | G290 | 8 | 2 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099d220 | G243 | 12 | 3 | src/havok/physics/collide/shape/misc/multiray/hkpmultirayshape.cpp |
| 0x0099d230 | G290 | 8 | 2 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099d240 | G290 | 8 | 2 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099e100 | G290 | 8 | 2 | src/havok/physics/dynamics/motion/rigid/hkpfixedrigidmotion.cpp |
| 0x0099e110 | G290 | 4 | 1 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x0099e120 | G290 | 4 | 1 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x009a1a80 | G259 | 24 | 6 | src/havok/physics/dynamics/constraint/atom/hkpconstraintatom.cpp |
| 0x009a3090 | G290 | 4 | 1 | src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp |
| 0x009a5e30 | G290 | 4 | 1 (void*) | src/havok/physics/dynamics/motion/rigid/hkpfixedrigidmotion.cpp |
| 0x009cd150 | G185 | 16 | 4 | src/havok/physics/collide/agent/miscagent/phantom/hkpphantomagent.cpp |
| 0x009cd1a0 | G185 | 16 | 4 | src/havok/physics/collide/agent/miscagent/phantom/hkpphantomagent.cpp |
| 0x009cd1c0 | G185 | 20 | 5 | src/havok/physics/collide/agent/miscagent/phantom/hkpphantomagent.cpp |
| 0x009e3390 | G290 | 4 | 1 stack arg (thiscall) | src/havok/physics/dynamics/motion/rigid/hkpfixedrigidmotion.cpp |
| 0x009e6e00 | G349 | 4 | 1 | src/staging/blk_00d20000_o2.cpp |
| 0x00a34870 | G174 | 16 | 4 | src/havok/physics/collide/agent/convexagent/gjk/hkpgskbaseagent.cpp |
| 0x00a762a0 | G273 | 4 | 1 | src/havok/physics/dynamics/constraint/chain/hkpconstraintchaininstanceaction.cpp |
| 0x00a8ad10 | G077 | 4 | 1 | src/havok/animation/animation/animation/hkaanimation.cpp |

## Stages
- [x] Inputs read (FAMILY-CENSUS-3.md, f005_0 impl + RA status)
- [x] Candidate set extracted (38 VAs); all 38 field-5 = 未実装, none already 合格
- [x] Own capstone verification: 38/38 exactly `ret IMM`; ret-imm groups recorded
- [x] Identity-observability scan: NO identity-observable rows; shared-function shape justified
- [x] PC base verified: int6 HEAD = 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (matches brief); w53 local clone created on port/s2-w53 with git identity set
- [ ] BLOCKED (execution-risk notice on the clone's exec result): ledger lines + tree grep, implementation, tests, baselines, commit — all require working inside w53; awaiting explicit owner/parent confirmation to proceed

## FINISHER section (S2-GEN-NOOP-STDCALL-FIN, 2026-12-05)
- The predecessor stopped on an execution-risk flag attached to this project's own git clone output. Per the owner's standing instruction (2026-11-26: a flag on the project's own git/build/test output does NOT halt work; the owner pre-authorizes git/build/test on this project's own worktrees, including `git clone --local`), this lane is the re-dispatch and CONTINUES the authorized work inside the existing worktree A:\Project\openfo3-s2-w53. Flag recorded here; proceeding.
- Inherited verification is NOT redone: 38/38 `ret IMM` bodies, ret-imm groups, identity-observability scan (no identity-observable rows) — evidence in scratch verify.py / bodies.json / identity.json.
- Remaining: ledger lines + tree grep, placement confirm, baselines, implementation, tests, post-edit re-run, commit on port/s2-w53. Local commits only, no push, no ledger edits.
- Worktree re-verified by finisher: HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5, branch port/s2-w53, clean tree. OK to work.

## Candidate table COMPLETED (finisher): ledger line + verdict + tree grep
All 38 rows: verdict = 関数がない未実装 (field 5), port_location `-`/`none` — NONE already 合格, NONE already implemented. Tree grep over all crate .rs files for the VAs: absent (zero hits). Full per-row list saved in scratch ledger-lines.txt. Ledger lines:
G069: 0x009905c0 L439. G072: 0x00634f80 L8. G077: 0x00a8ad10 L2. G174: 0x00a34870 L2. G185: 0x009cd150 L3, 0x009cd1a0 L6, 0x009cd1c0 L7. G243: 0x0099d220 L2. G244: 0x0090e940 L2. G259: 0x009a1a80 L2. G273: 0x00a762a0 L7. G279: 0x00979f70 L7, 0x00981780 L11. G290: 0x0099e100 L9, 0x009a5e30 L11, 0x009e3390 L12, 0x00981790 L14, 0x0099d1d0 L15, 0x0099d1e0 L16, 0x0099d1f0 L17, 0x0099d200 L18, 0x0099d210 L19, 0x0099d230 L20, 0x0099d240 L21, 0x0099e110 L22, 0x0099e120 L23, 0x009a3090 L24. G345: 0x0078c030 L224, 0x0084c220 L232, 0x00727160 L358. G349: 0x0096aaf0 L162, 0x0096ab00 L163, 0x00727180 L180, 0x0098c1d0 L219, 0x0099d1a0 L229, 0x009e6e00 L304. S018: 0x007270c0 L148, 0x007270d0 L149.

## Placement CONFIRMED against the tree (finisher)
- Gamebryo rows (G069, G072; 2 rows) -> fo3_gamebryo_core, new module stdcall_noops.rs beside reserved_noops.rs (f005_0).
- Havok rows (25) -> fo3_physics (the tree's Havok crate; ledger port_traces themselves name fo3_physics/rapier substitution), new module stdcall_noops.rs.
- Staging rows (G345 x3, G349 x6, S018 x2; 11 rows) -> fo3_gamebryo_core stdcall_noops.rs, own registry. Evidence: the tree has NO staging crate and no staging module anywhere in crates/ (grep: only an unrelated fo3_save example mentions "staging"); these blk rows are unidentified blocks with no domain owner, and fo3_gamebryo_core is the tree's established home for unowned no-op registries (f005_0 reserved_noops precedent).
- Per-crate arity census (from the predecessor's measured groups, cross-checked: totals match ret4 x16 / ret8 x6 / ret12 x3 / ret16 x6 / ret20 x2 / ret24 x2 / ret28 x1 / ret32 x1 / ret44 x1 = 38):
  - fo3_gamebryo_core (13): params1 x4, params2 x1, params4 x3, params5 x1, params6 x1, params7 x1, params8 x1, params11 x1. Split: gamebryo registry 2 (params2 x1, params4 x1); staging registry 11 (params1 x4, params4 x2, params5 x1, params6 x1, params7 x1, params8 x1, params11 x1).
  - fo3_physics (25): params1 x12, params2 x5, params3 x3, params4 x3, params5 x1, params6 x1.

## Baselines (finisher, BEFORE editing; private target A:\tmp\s2t-w53, CARGO_BUILD_JOBS=2, runner A:\Project\openfo3-re\staging\run-tests-w53.ps1, SHA-256 verified 8172fb45...)
- fo3_gamebryo_core: 278 passed / 0 failed, EXIT=0.
- fo3_physics: 21 passed / 0 failed (20 + 1 across suites), EXIT=0.
- Expected post-edit delta: +4 tests per crate (registry length, arity census, slot identity, call-through) -> gamebryo_core 282, physics 25, 0 failed.

## Implementation (finisher)
- NEW crates/fo3_gamebryo_core/src/stdcall_noops.rs: shared #[inline(never)] empty fns for arities 1,2,4,5,6,7,8,11 (i32 params); GAMEBRYO registry (2 rows: arity2 x1, arity4 x1) + STAGING registry (11 rows: arity1 x4, arity4 x2, arity5 x1, arity6 x1, arity7 x1, arity8 x1, arity11 x1); +1 mod line in lib.rs.
- NEW crates/fo3_physics/src/stdcall_noops.rs: shared fns for arities 1..=6; HAVOK registry (25 rows: arity1 x12, arity2 x5, arity3 x3, arity4 x3, arity5 x1, arity6 x1); +1 mod line in lib.rs.
- Descriptive names only; no decompiler identifiers, no canon addresses in code/comments/tests. Tests take expectations from the predecessor's measured census, not from the code's own output.

## Post-edit re-run (finisher) — delta exactly as predicted
- fo3_gamebryo_core: 282 passed / 0 failed, EXIT=0 (baseline 278 + 4 new).
- fo3_physics: 25 passed / 0 failed, EXIT=0 (baseline 21 + 4 new).
- Only pre-existing warnings (unused import `Read`, unused dependency `slotmap`); none from the new files.

## COMMIT (finisher) — recorded immediately (Improvement #19)
- Process check immediately before commit: no cargo/rustc process running against w53 / A:\tmp\s2t-w53.
- Commit: **7a4f1fbc3ac9bd3c09a2e0e78b51807b24123b46** on port/s2-w53 (4 files, +379: 2 new stdcall_noops.rs modules + 1 mod line in each lib.rs). Tree clean after commit. Local only, NO push. NO ledger edits.
- Implemented rows (38) — ledger, line, VA:
  - fo3_gamebryo_core GAMEBRYO registry (2): G069 L439 0x009905c0; G072 L8 0x00634f80.
  - fo3_gamebryo_core STAGING registry (11): G345 L224 0x0078c030, G345 L232 0x0084c220, G345 L358 0x00727160; G349 L162 0x0096aaf0, G349 L163 0x0096ab00, G349 L180 0x00727180, G349 L219 0x0098c1d0, G349 L229 0x0099d1a0, G349 L304 0x009e6e00; S018 L148 0x007270c0, S018 L149 0x007270d0.
  - fo3_physics HAVOK registry (25): G077 L2 0x00a8ad10; G174 L2 0x00a34870; G185 L3 0x009cd150, G185 L6 0x009cd1a0, G185 L7 0x009cd1c0; G243 L2 0x0099d220; G244 L2 0x0090e940; G259 L2 0x009a1a80; G273 L7 0x00a762a0; G279 L7 0x00979f70, G279 L11 0x00981780; G290 L9 0x0099e100, G290 L11 0x009a5e30, G290 L12 0x009e3390, G290 L14 0x00981790, G290 L15 0x0099d1d0, G290 L16 0x0099d1e0, G290 L17 0x0099d1f0, G290 L18 0x0099d200, G290 L19 0x0099d210, G290 L20 0x0099d230, G290 L21 0x0099d240, G290 L22 0x0099e110, G290 L23 0x0099e120, G290 L24 0x009a3090.
- RA handoff: identity-observability claim (no row identity-observable; shared functions + typed registries suffice) with evidence pointers — scratch verify.py, bodies.json, identity.json in ~/workspace/openfallout3/step2-scratch-gen-noop-stdcall/. RA re-runs independently.
- Lane DONE.
