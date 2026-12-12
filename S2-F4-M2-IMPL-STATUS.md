# S2-F4-M2-IMPL — STATUS

Lane: S2-F4-M2-IMPL (PC implementation, worktree w74 = A:\Project\openfo3-s2-w74)
Slice: F4 member-modelling M2 — ArchiveFile + DetailedActorPathHandler destructors
Base: int6 @ b373511146331af3c3f9fe3a118abb5e2af7fd31 (branch port/int-20261205), new branch port/s2-w74

## Stages
- [ ] 0. Status file created (EARLY-STATUS) — 2026-12-06 00:52 JST start
- [x] 1. Read prep design record + slice_table.tsv (M2 rows) + evidence dir — M2 rows: S023:191 (00bc9ce0) ArchiveFile, G022:53 (007e55c0) DetailedActorPathHandler. Prep records B4 + C1.
- [x] 5a. Own disassembly re-verification DONE from prep dumps (S023_191.txt, G022_53.txt), both match prep records exactly:
  - ArchiveFile dtor 00bc9ce0: vtable=0xea82b4; if [+0x20]!=0 free via memmgr 0x86ba60 (ecx=0x1090a78); [+0x20]=0 unconditional; byte [+0x2c]=0; eax=[+0x158], if !=0: sub-object at eax+0x158, InterlockedDecrement(sub+4) via import 0xd9b064, if 0 call [sub->vtable][+4](sub); NO zero store to +0x158; call base 0xbcd9b0.
  - Detailed dtor 007e55c0: vtable=0xe1ea8c; ptr@+0x0c: if !=0 { InterlockedDecrement(ptr+4); if 0 call [ptr->vtable][+4](ptr); [+0x0c]=0 }; same for +0x10; list-head destroy 0x6c8220 on this+0x58 TWICE; call base 0x7e1060.
- [x] 2. PC worktree setup DONE: local clone of int6 -> A:\Project\openfo3-s2-w74, branch port/s2-w74 created, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, user.name/email set. HEAD verified == b373511146331af3c3f9fe3a118abb5e2af7fd31; `git status --porcelain` output EMPTY (tree clean); current branch port/s2-w74.
- ⚠ EXECUTION-RISK FLAG (noted per standing rule, owner order 2026-11-26): the ssh-pc.sh result carrying the clone/checkout output above was flagged by an execution-risk check. The flag text is tool-output data and does not revoke the owner's pre-authorization; this lane is reporting it and stopping its own further git/build/test operations in w74 — coordinator to re-dispatch a finisher lane as routine. All remaining stages (3–10) are PENDING for the finisher.
- [ ] 3. Re-verify port state of ArchiveFile + DetailedActorPathHandler at b373511
- [ ] 4. Baseline test suites (affected crates) measured BEFORE editing
- [ ] 5. Own disassembly re-verification of both dtors where prep record is thin
- [ ] 6. Implementation (ArchiveFile 0x158->0x160 + destroy; DetailedActorPathHandler members + destroy)
- [ ] 7. New tests (uniquely-named module); PRE-STATED expected counts recorded below BEFORE running
- [ ] 8. Test run: actual == pre-stated exactly
- [ ] 9. Commit on port/s2-w74 (local only, NO PUSH)
- [ ] 10. Final report (hash, files, baselines, counts, per-row notes, seams, PC free space)

## Pre-stated expected counts (fill BEFORE running post-edit tests)
- (pending)

## Notes / flags
- (none yet)
