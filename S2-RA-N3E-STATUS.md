# S2-RA-N3E — Independent re-audit of slice N3-E — COMPLETE

Target: commit 056a8c4 (parent b16892b), branch port/s2-w97, file
crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs only.
Method: own objdump disassembly of all 5 bodies from Fallout3.exe
MD5 cca1519163124089e768cfe336c416a5 (dumps in step2-scratch-ra-n3e/dis_*.txt);
binary governs over ledger traces.

## Verdict: 5/5 PASS
- ledger-S021.tsv:29  00aa2220 BSMultiBoundRoom    PASS
- ledger-S021.tsv:129 00aa6820 BSReference        PASS
- ledger-S021.tsv:134 00aa6c20 BSNodeReferences   PASS
- ledger-S021.tsv:284 00aade20 BSPortal           PASS
- ledger-S021.tsv:286 00aadf30 BSPortalSharedNode PASS
All 5 ledger rows re-verified: field 5 == 関数がない未実装.

## Integrity
- Blob hashes via git cat-file on PC: parent a10e8dc8e612bf3ccb36844f9f8291916a1b36fe,
  child 83b8c1a5fdc400c03c3e2767fb7acf935f51c449 (child re-derived locally after LF
  normalisation of the scp'd worktree file — identical).
- git diff numstat: 1320 insertions, 0 deletions, 1 file. Parent blob (5719 lines) is a
  byte-identical prefix of child blob (7039 lines) — pure append confirmed.
- Added 1320 lines scanned for FUN_/DAT_/param_/Cls_ — none present.

## Flagged points
(a) CONFIRMED: array-member zero stores inside the non-null release branch in both
    teardowns of both rows (room je 0xaa228c→0xaa22a1, je 0xaa22d7→0xaa22ed;
    shared je 0xaadf94→0xaadfa9, je 0xaadfbe→0xaadfd2). Null buffer ⇒ size/capacity untouched.
(b) CONFIRMED: BSPortalSharedNode teardown-2 live branch unpinnable in principle — between
    teardown-1 zero stores (0xaadfa0..a6) and teardown-2 reload (0xaadfaf) the only
    instruction is the unconditional store [edi+0xc0]=0 (0xaadfa9); no call/hook intervenes,
    and a teardown-1 free-hook install is overwritten by teardown-1's own zero stores
    (call 0xaadf9e precedes them). Deadness pinned by tests (exactly one array_free);
    analogous live branch pinned in BSMultiBoundRoom via the intervening memory-manager
    free (0xaa22b8) between its teardowns.
(c) CONFIRMED: BSPortal extent ≥0x108 is a sound lower bound (member at +0x104, width 4;
    nothing in body 0xaade20..a9 contradicts; a related allocator at 0xaadeb0 uses 0x108).

## Blast radius
Shared helper destroy_bs_array_member (new, used by E-1 ×2 and E-5 ×2 call sites):
key arithmetic verified per call site against the binary — data at member+0x04,
zero-store order +0x04/+0x0c/+0x08, free entry from current table slot +0x08 for
teardown 1, literal base-table slot 0xe894a8 after storing 0xe894a0 for teardown 2
(arg loaded pre-store in binary; port's post-store read is equivalent — the store
writes member+0x00, a different field). All 4 call sites PASS.
Pre-existing helper checked_ref_release (E-4 only in this slice): decrement target
member+0x04 via import [0xd9b064] at 0xaade78, deleting call vtable+0x04 at 0xaade85 — PASS.

## Test-pin gate
19 new tests counted (room 5, reference 2, node references 3, portal 4, shared node 5).
All conditional elements pinned in observable (non-no-op) states: sentinel size/capacity
survival on null buffer (both rows), owned-slot zero inside branch (room full test),
owned slot never written (shared full test), sub-table visible at NiFree time,
zero-before-load dead release pinned 3 ways for BSPortal incl. pre-teardown-installed
member, loop bound via partial-count test, field-0xc0 ordering via field-recording free.
No ledger flips, no STEP2-STATUS edits (per brief).
