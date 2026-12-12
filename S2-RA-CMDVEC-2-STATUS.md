# S2-RA-CMDVEC-2 — STATUS: COMPLETE — OVERALL VERDICT: **PASS**

- Lane: Independent re-audit of CMDVEC-FIX (import c06a52c + fix cf1c298, branch cmdvec-fix, ~/workspace/openfallout3/step2-scratch-cmdvec-fix/repo; working tree clean, on cmdvec-fix).
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-cmdvec-2/ (ra2_disasm.py + ra2_disasm_out.txt, fix.diff, fixed.rs / import.rs / mutant_oldcv.rs + test binaries and logs, target-cargo/).
- Method: canon re-derived from my own capstone disassembly of the VM exe copy; fix diff inspected hunk by hunk; adequacy proven by an actual mutant run, not construction alone. VM only; no PC access attempted. Snapshot CK remains PC-window work (see below).

## 1. CV semantics — canon trace re-derived independently ✓

Canon exe: ~/workspace/openfallout3/work/p3/Fallout3.exe, MD5 verified by my own md5sum: **cca1519163124089e768cfe336c416a5** ✓.

My disassembly of 0x00424aa0:
```
00424aa0 push esi
00424aa1 mov esi,[ecx]          ; pointee
00424aa3 test esi,esi
00424aa5 je 0x424abf            ; -> pop esi; ret (verified: 00424abf pop esi / 00424ac0 ret)
00424aa7 lea eax,[esi+4]
00424aaa push eax
00424aab call dword ptr [0x00d9b064]
00424ab1 test eax,eax
00424ab3 jne 0x424abf           ; nonzero result -> no release
00424ab5 mov edx,[esi]
00424ab7 mov eax,[edx+4]        ; vtable+4
00424aba mov ecx,esi
00424abc pop esi
00424abd jmp eax                ; tail-call release
```
My own IAT parse identifies 0x00d9b064 = **KERNEL32!InterlockedDecrement** (neighbours coherent: 0x00d9b060 SetEndOfFile, 0x00d9b068 InterlockedIncrement, 0x00d9b06c InterlockedCompareExchange). This confirms the RA-CMDVEC finding and refutes the draft's old seam CV2.

Four-state trace: canon vs fixed model (`destroy_pointer_array`, CheckedVirtual branch, read directly at cf1c298):

| State | Canon | Fixed model | Match |
|---|---|---|---|
| pointee null | ret immediately; no decrement, no release | `if slot.pointee == 0 { continue; }` — no decrement, no event | ✓ |
| count 2 | InterlockedDecrement → 1 (written back), result ≠ 0 → no release | wrapping_sub → 1 stored, `CheckedVirtualDecremented(p,1)` only | ✓ |
| count 1 | decrement → 0, result = 0 → tail-call [vtable+4] exactly once | remaining 0 → Decremented(p,0) then `VirtualRelease(p)` once | ✓ |
| count 0 | decrement unconditionally → −1 (0xFFFFFFFF), result ≠ 0 → no release | wrapping_sub → −1 stored, Decremented(p,−1) only | ✓ |

Decrement precedes the release test in both; reverse-order array iteration unchanged and matches the exit-thunk behaviour verified in RA-CMDVEC. Seam CV2 is removed in the fixed module doc and replaced with the IAT identification — no seam remains for this behaviour. ✓

## 2. Invariance — diff cf1c298 vs c06a52c ✓

- Single file changed: crates/fo3_ui/src/startup_registrations.rs (+150/−33). Import-commit file SHA-256 re-verified by me: 6f42bb7d91db4ae2a79b926569702eeaa11e2c8cfb0ce883f69077964abff26e = the hash RA-CMDVEC recorded for the draft ✓.
- 22 hunks, classified: module doc / CV2 seam text (1), PointerReleaseKind doc (1), PointerSlot doc (1), PointerReleaseEvent enum + destroy doc (1; one additive variant `CheckedVirtualDecremented(u32,i32)`), the CheckedVirtual branch of destroy_pointer_array (1), exactly **15** per-row CV test re-pins (grep count of the new expectation line = 15), the reverse-order shared CV test (1), the global LIFO shared test (1, count 0→1 re-pin + new expectations), and the 4 new tests (in the final hunk).
- Programmatic check: **zero** changed lines mention ReferenceCounted / ReferenceCountReleased / factory-registration identifiers. The ReferenceCounted branch appears in the diff only as unchanged context; CMDINIT (34) descriptors, runner and tests are in no hunk. RC destructor canon spot-check (my disassembly of 0x008865a0: refcount at +0x64, `add dword [ecx+0x64],-1`, delete via jmp 0x00888c10 only at zero) still matches the untouched RC model.

## 3. Test adequacy — proven by mutant run ✓

- Fixed file, standalone `rustc --edition 2021 --test` (rustc 1.99.1, under flock, CARGO_BUILD_JOBS=2): compiles with **0 warnings**; **64 passed / 0 failed**.
- Scoped cargo reproduction in the real crate: `cargo test -p fo3_ui --lib startup_registrations` (private CARGO_TARGET_DIR in my scratch, flock): **64 passed / 0 failed** (450 filtered out).
- Import-commit file standalone: 60 passed / 0 failed — the old test set indeed did not discriminate (baseline sanity).
- **Mutant run (decisive):** fixed file with only the CV branch reverted to the OLD unconditional-release body (new event variant left defined), same standalone harness: **44 passed / 20 failed**. The 20 failures are exactly: all 15 per-row CV tests, both shared CV tests (reverse-order, global LIFO), and 3 of the 4 new tests (count 2→1, count 1→0 event sequence, count 0→−1). The 4th new test (null pointee) passes under both models — correct, since the old model also handled null; it pins the canon null state against a decrement-on-null regression rather than against the old model. All 34 CMD + 6 RC + other shared tests still pass under the mutant, confirming they do not depend on the CV branch.

## Verdict

**PASS.** The CV trace matches canon on all four states; the fix's changes are confined to the CV branch, CV docs/seam, CV test expectations, the 2 shared CV tests, and the 4 new tests; the discriminating tests demonstrably fail against the old model. The RA-CMDVEC FAIL is resolved: the full 55-row family now stands at **55/55 PASS by audit** (34 CMDINIT + 6 VEC-RC carried over undisturbed from RA-CMDVEC, 15 VEC-CV now passing).

Explicitly outstanding (not part of this verdict): the snapshot CK — PC-side test reproduction / build confirmation in the integration tree — remains PC-window work, as it was for RA-CMDVEC. No implementation, ledger, or STEP2-STATUS.md edits were made by this lane.
