# S2-F4-N3E-IMPL — STATUS (FINISHER-READY)

Lane: implementation of slice N3-E (BS portal/room, 5 destructor bodies) per
`step2-scratch-f4-n3-prep/SPEC.md` §6. Base b16892b (branch port/s2-w93) → worktree
A:\Project\openfo3-s2-w97, branch port/s2-w97. No ledger flips, no STEP2-STATUS edits.

## Rows (all verified 2026-12-06: field 5 == 関数がない未実装, grep -n '^<VA>\t' anchored)
| ledger | line | VA | class | port name |
|---|---|---|---|---|
| ledger-S021.tsv | 29 | 00aa2220 | BSMultiBoundRoom | destroy_bs_multi_bound_room |
| ledger-S021.tsv | 129 | 00aa6820 | BSReference | destroy_bs_reference |
| ledger-S021.tsv | 134 | 00aa6c20 | BSNodeReferences | destroy_bs_node_references |
| ledger-S021.tsv | 284 | 00aade20 | BSPortal | destroy_bs_portal |
| ledger-S021.tsv | 286 | 00aadf30 | BSPortalSharedNode | destroy_bs_portal_shared_node |

Placement: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (SPEC §6).

## Disassembly conclusions (own objdump, Fallout3.exe MD5 cca1519163124089e768cfe336c416a5; dumps in step2-scratch-f4-n3e-impl/disasm_*.txt)
- SPEC §6 verified against binary for all 5 rows; no SPEC corrections needed.
- E-1 BSMultiBoundRoom: vtable 0xe894b4; list teardowns bd12d0(+0xb4), bd12d0(+0xc0), abb340(+0xd0);
  hkArray-member teardown @+0xdc (free-fn from CURRENT table slot +0x08, arg [+0xe0]) — call AND the
  three zero stores (+0xe0,+0xe8,+0xe4) are ALL inside the [+0xe0]!=0 branch (je skips both);
  owned [+0xcc]: if !=0 { call aa8280; mem-free mgr 0x1090a78 via 86ba60; zero [+0xcc] inside branch };
  second teardown @+0xdc after storing table 0xe894a0 (free-fn 0xe894a8), zeros likewise inside branch;
  reverse list teardowns abb340(+0xd0), bd12d0(+0xc0), bd12d0(+0xb4); tail-position CALL aaa120 (base).
- E-2 BSReference: vtable 0xe89c14; call ab9b90(this,0); tail-position CALL 825830 (NiRefObject base).
- E-3 BSNodeReferences: vtable 0xe89cb4; loop i<word[+0x12]: [+0x0c][i]=0; word[+0x12]=0; word[+0x14]=0;
  store [+0x08]=0xdffc4c BEFORE NiFree(89e890) call (arg [+0x0c] loaded first); tail-position CALL 825830.
- E-4 BSPortal: call a9dcf0(this) FIRST (before any store); vtable 0xdbee5c; zero [+0x104]=0;
  checked decref on reloaded [+0x104] (dead — always null; target member+0x04 via import d9b064,
  deleting call vtable+0x04; second zero [+0x104]=0 inside non-null branch only); NO base call.
- E-5 BSPortalSharedNode: vtable 0xe8a66c; owned [+0xac]: if !=0 { call aa8280; mem-free } NO zero store;
  hkArray teardown @+0xb0 (zeros +0xb4/+0xbc/+0xb8 inside branch); unconditional zero [+0xc0]=0;
  second teardown @+0xb0 after store 0xe894a0 (free-fn 0xe894a8); tail-position CALL 82e4f0 (base).

## Trace defects (recorded, NOT fixed — repair is a separate round)
- F-N3-5 / F-1: ledger-S021:284 (BSPortal) f6 trace describes a RefPtr helper (dtor/assignment pair);
  the real body is the BSPortal teardown above. Binary governs.
- F-N3-8 (minor): ledger-S021:134 trace names only RemoveAll(); binary also has per-slot zeroing,
  word stores, and the [+0x08]=0xdffc4c sub-table store.
- ledger-S021:29 trace omits the second (reverse) trio of list teardowns and the second array teardown.
- ledger-S021:286 trace is terse ("unkB0.Reset(); unkC0=0") but not wrong in substance.
- (BSPortalGraph trace defect F-N3-9 belongs to slice N3-F, not this lane.)

## Execution-risk note
- 2026-12-06: the PC clone command's output was flagged by an execution-risk check. Per the
  governing authorization in the lane brief (owner standing rule 2026-11-26 + order 2026-12-04),
  this is the project's own git output on its own worktree; noted here and work CONTINUES.
  The clone itself succeeded: HEAD b16892b, branch port/s2-w97 created (the nonzero exit was only
  the Unix `head` command not existing in cmd.exe).

## Remaining-work checklist
- [x] Verify 5 ledger rows still 未実装
- [x] Own disassembly of all 5 bodies; SPEC §6 confirmed (no SPEC corrections)
- [x] Create PC worktree openfo3-s2-w97 (local clone from openfo3-s2-w93, branch port/s2-w97,
      origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git — sibling's exact URL)
- [x] Read existing ni_runtime_dtors.rs model/style at base; baselines measured on PC
- [x] Implement 5 destroy_* functions + hooks (pure append, +1294 lines, one file:
      crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs)
- [x] Tests: +19 new tests in mod fam4_n3e_dtor_tests (room 5, reference 2, node references 3,
      portal 4, shared node 5)
- [x] Scoped PC tests: fo3_gamebryo_core 555 → 574 passed, 0 failed (private
      CARGO_TARGET_DIR=A:\Project\openfo3-s2-w97\target-n3e; fo3_nif untouched, not run)
- [x] Commit locally on port/s2-w97 (no push): **056a8c4** "Port N3-E BS portal/room destructors
      (5 rows)" — 1 file changed, ni_runtime_dtors.rs only. target-n3e/ left untracked.

## Test history
- Baseline at b16892b: fo3_gamebryo_core 555 passed / 0 failed.
- First run: 568 passed / 6 failed — root cause was a test-design error (replacement buffer
  installed by the first array teardown's own free hook is overwritten by that same teardown's
  zero stores, exactly as the binary orders call-then-zeros; the poisoned TEST_LOCK then cascaded
  to 5 later tests). Fixed by installing the replacement from the intervening memory-manager
  free hook (room) and replacing the shared-node rewrite test (see pin limits).
- Final run: 574 passed / 0 failed. cargo check --tests: no warnings in ni_runtime_dtors.rs.

## Commit
056a8c4 on branch port/s2-w97 (PC worktree A:\Project\openfo3-s2-w97), parent b16892b.
Rows: (ledger-S021.tsv, 00aa2220), (ledger-S021.tsv, 00aa6820), (ledger-S021.tsv, 00aa6c20),
(ledger-S021.tsv, 00aade20), (ledger-S021.tsv, 00aadf30). Not pushed. No ledger flips.

## Pin limits (in-principle unpinnable)
- BSPortalSharedNode second array teardown (step 5) LIVE branch: unpinnable in principle.
  Between the first teardown's zero stores and the second teardown's reload, the body performs
  only the unconditional [+0xc0]=0 store — no hook/call intervenes through which a test could
  install a new buffer (verified against the binary order; a free-hook install during teardown #1
  is overwritten by teardown #1's own zero stores). Its deadness in every reachable state is
  pinned by the full-order and field-order tests (exactly one array_free event), and the
  base-table store at +0xb0 is pinned by final state. The analogous LIVE branch of the same
  shared member shape IS pinned in BSMultiBoundRoom, where the memory-manager free of the owned
  frustum intervenes between the two teardowns.
- BSPortal extent: only a lower bound (≥0x108) is proven (no deleting wrapper in evidence);
  modelled as BS_PORTAL_EXTENT_LOWER_BOUND, not an extent constant.
- All other conditional stores/calls in the 5 bodies are pinned in observable (non-no-op)
  states, including: BSPortal's dead checked release (zero-before-load pinned three ways,
  including a member installed by the pre-teardown itself), the array members' in-branch zero
  stores (sentinel words survive when the buffer is null), BSNodeReferences' per-slot zeroing
  bound, and BSMultiBoundRoom's second teardown live branch via the intervening free hook.
