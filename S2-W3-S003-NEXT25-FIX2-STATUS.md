# S2-W3-S003-NEXT25-FIX2 — Implementation Fix (single held row)

Scope: ONE row — the header-load failure path of the state-copy function in
crates/fo3_esm/src/file_state.rs, stacked on commit
51215374e14500931aee7cd994dd82bb55431542, PC worktree A:\Project\openfo3-s2-w01,
branch port/s2-w01. No other file/row touched. No ledger flips. Local commit only.

## Stages
- [x] Stage 0: early status created; RA record read; exe MD5 verified
      (cca1519163124089e768cfe336c416a5 — matches brief)
- [x] Stage 1: PC w01 state verified read-only: HEAD = 5121537 exactly
      (log top `5121537 S003 NEXT25 fix: ...`), branch port/s2-w01, tree clean
      (empty porcelain). No stacking question arises.
- [x] Stage 2: own disassembly of the function + common tail; RA trace verified
      (evidence below — full agreement, no disagreement to report)
- [x] Stage 3: code fix (failure path yields state 0, falls through to common tail)
- [x] Stage 4: load-failure test adjusted (expectations from binary trace)
- [x] Stage 5: VM test run from SHA-256-verified archive snapshot
- [x] Stage 6: transfer to PC, SHA-256 verify, process check, local commit

## Own disassembly evidence (this lane, objdump on the VM exe copy,
## scratch dis_main.txt; addresses are evidence-only, none in code)

Function entry (source in ecx→esi, destination = stack arg):
- `cmp [esi+0x240], 0; jne 0x448d3e` — nonzero key skips the load entirely.
- Zero key: `call 0x447470` (load row); `test al,al; jne 0x448d2b` (success).
- FAILURE: `0x448d27: xor eax,eax` then `0x448d29: jmp 0x448d4d` — state := 0
  and a jump straight into the COMMON TAIL. No return, no skipped tail.
- Success: `[esi+0x258] := 0`, `[esi+0x25c] := 0`, `call 0x448030` (advance),
  then fall into `0x448d3e`: `eax := [esi+0x240]` (reloaded key), push,
  `call 0x455100` (lookup), `add esp,4` — lookup result in eax reaches the
  same tail at 0x448d4d.
- COMMON TAIL at 0x448d4d, exact element order:
  1. `edi := [esp+0xc]` (destination); `ecx := [edi+8]; shr ecx,0xe;
     test cl,1` — the DESTINATION's own 0x4000 bit is read first.
  2. `mov [edi+4], al` — state byte stored at dest+4 (0 on the failure path).
  3. Bit set: `edx := [esi+0x248]; or edx,0x4000; [edi+8] := edx`.
     Bit clear: `eax := [esi+0x248]; [edi+8] := eax` (verbatim copy).
  4. `edx := [edi]` (vtable); `eax := [esi+0x24c]` (value);
     `edx := [edx+0x128]`; `push 1; push eax; ecx := edi; call edx` —
     slot +0x128 called with (value, 1).
  5. `push esi; ecx := edi; call 0x455d10` — attach, source as argument.
  6. `pop edi; pop esi; ret 4`.
  This matches RA's trace element-for-element, including both refinements
  (lazy load only on zero key; OR gate = destination's own bit).

## Code change (only the one function, copy_to_destination, plus its doc
## sentence and its existing test — nothing else in the file)

Before: `if key == 0 { if !load_header { return 0; } zero pair; advance; }
state = lookup(key); <tail>`.
After: `state = if key == 0 { if load_header { zero pair; advance;
lookup(reloaded key) } else { 0 } } else { lookup(key) }; <same tail>`.
Element-by-element effect on the failure path (the only behaviour change):
- state value 0 (was: function returned 0 immediately);
- position pair NOT zeroed, advance NOT called, lookup NOT called
  (binary: the failure jump bypasses all three — unchanged from before);
- state byte 0 now STORED at the destination (was: untouched);
- flags now copied with the 0x4000 OR governed by the destination's own
  bit (was: untouched);
- value slot now called with (value, 1) (was: skipped);
- attach now called with the source identity (was: skipped);
- return value 0 (unchanged).
Success and nonzero-key paths are element-for-element unchanged. The doc
comment's failure clause was rewritten to match ("a failed load skips the
zeroing, the advance, and the lookup and leaves the state at zero, and the
copy below runs either way"). Naming grep over the edited file for
decompiler identifiers and canon address patterns: zero matches — CLEAN.
Edited file SHA-256: ea945dd8aba775543dc6986911132f6dcf6c4bccc7f0ad553056a4ccdae6ad00
(pre-edit: 1b3315f77009d1493379d46feedbbed9fcb9d204e1696b76ad58d05eb6b7995f,
identical to RA's recorded hash for the audited tree).

## Test change (expectations derived from the binary trace above)

The existing zero-key test's failure half asserted the OLD port behaviour
(destination untouched, no slot/attach calls). It now asserts the binary:
return 0; lookup call count 0; advance call count 0; position pair left at
[1, 2]; state byte stored as 0 (destination pre-seeded with 0xEE so the
store is observable); with the destination's own 0x4000 bit set, flags end
as source flags | 0x4000; with it clear, flags end as the source flags
verbatim; value slot called with (99, 1); attach called with identity 42.
No new test functions were added (one existing test adjusted).

## Test expectations (recorded BEFORE the run)

Full fo3_esm suite on the VM from the archive snapshot of the finished
tree: lib = 247 + 0 net new tests = **247 passed / 0 failed**;
integration = **37 passed / 0 failed**. Any other numbers = mismatch,
to be reported as such.
Snapshot tar SHA-256 (PC side): 7836911020082371111E5A33F8A8382C9912C55E704E9E735CB7EC668A858CC8

## Test results (VM, archive snapshot of the finished tree)

Snapshot: `git archive HEAD` (5121537) tar made on the PC, SHA-256 verified
identical after scp to the VM (7836911020082371111e5a33f8a8382c9912c55e704e9e735cb7ec668a858cc8),
extracted with the tarfile next()+extractfile() method with per-file length
checks (407 files), edited file_state.rs overlaid (SHA-256
ea945dd8aba775543dc6986911132f6dcf6c4bccc7f0ad553056a4ccdae6ad00).
Run: `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR in this lane's scratch, cargo/rustc 1.99.1,
full `cargo test -p fo3_esm`:
- lib: **247 passed / 0 failed** — matches the pre-recorded expectation.
- integration: 9+1+6+8+5+6+2 = **37 passed / 0 failed** — matches.
- doc-tests: 0. Total 284 passed / 0 failed.
- Warnings: only the pre-existing lib warnings (unused import, unused
  variable) in other modules; none in the changed code.

## PC transfer + commit

- Edited file scp'd to A:\Project\openfo3-s2-w01\crates\fo3_esm\src\file_state.rs;
  PC-side SHA-256 EA945DD8ABA775543DC6986911132F6DCF6C4BCCC7F0AD553056A4CCDAE6AD00
  — identical to the VM edited file. `git diff --stat`: 1 file,
  58 insertions / 15 deletions (scoped to the one function, its doc
  sentence, and its test).
- Process check immediately before committing: one cargo.exe (PID 24156,
  `cargo test -p fo3_esm`) whose child test binary runs from
  A:\tmp\s2t-snap-w01\ — a snapshot tree, NOT the live w01 worktree.
  No rustc/cargo against the live worktree — not a conflict, proceeded.
- Committed locally on port/s2-w01, stacked directly on 5121537;
  post-commit tree clean. No push, no ledger flips.

## Commit

**41ee789a85925a1255052802c7be29ec86af1018** — "S003 NEXT25 FIX2: file
state copy falls through to the copy tail with state zero when the header
load fails" (parent 51215374e14500931aee7cd994dd82bb55431542).
Changed row: the single RA-HELD row (header-load failure path of the
file-state copy function in crates/fo3_esm/src/file_state.rs).
Next: scoped re-audit RA-NEXT25-FIX2, CK, and batch follow this commit.

## Commit
TBD.
