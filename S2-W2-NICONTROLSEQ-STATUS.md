# S2-W2-NICONTROLSEQ status
- Lane: S2-W2-NICONTROLSEQ, worktree A:\Project\openfo3-s2-w19 (port/s2-w19), base 2413b32.
- Canon: src/gamebryo2.2/corelibs/nianimation/nicontrollersequence.cpp — 51 rows (5 divergent, 46 missing), ledger G061.
- Implementation: new module crates/fo3_render/src/controller_sequence.rs (~2,660 lines) + lib.rs registration. Drafted from the f3_decomp byte-verified C++ bodies; ledger traces as check.
- Binary-verified constants (read from Fallout3.exe on PC): morph text-key prefix "m:" (len 2, global ptr 0x00f781d0 -> 0x00e2cfb4), ease-out zero constant = 0.0f, tread controller type name "BSTreadTransfController", "Bip01" name.
- State: files scp'd to worktree; awaiting git status check, then local commit. NO builds/tests (coordinator verification queue).
- Unproven/blocked: viewer-string format literals (runtime-initialized globals, not statically recoverable); transition default duration constant (runtime-initialized); attach function's RTTI type identities + collaborator node/controller types (other canon files); FUN_00a33570 / FUN_00a32290 / AddFromOld bodies live in other canon files (calls modelled as hooks); invalid-index constant readback was garbage (runtime-initialized) — u16::MAX used.
- COMPLETE: local commit 5790555 on port/s2-w19 (2 files, +2670), tree clean, no push. Entered coordinator verification queue.
