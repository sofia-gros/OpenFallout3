# S2-RA-S003-NEXT25-FIX2 — SCOPED INDEPENDENT ELEMENT RE-AUDIT

Scope: row 00448d10 only, commit 41ee789a85925a1255052802c7be29ec86af1018 (parent 5121537), PC worktree A:\Project\openfo3-s2-w01, single changed function in crates/fo3_esm/src/file_state.rs (58 ins / 15 del).
Audit only — no commits, ledger edits, flips, pushes, GitHub writes.
Evidence basis: REAL-EXE VA. VM exe copy MD5 verified this lane: cca1519163124089e768cfe336c416a5 — matches brief.
Match standard: computation TRACE must match; syntactic vehicle may differ; early-exit placement and short-circuit order watched.

Stages:
- [x] 1. Prior audit (00448d10 HELD — header-load failure path) + FIX2 record read
- [x] 2. Independent disassembly of 00448d10 (objdump, this lane, scratch dis_448d10.txt)
- [x] 3. Port at 41ee789 read + diff confinement 5121537..41ee789
- [x] 4. Element comparison: fixed failure path + tail; test assertions vs binary trace
- [x] 5. Naming grep at 41ee789
- [x] 6. Unproven-marker gate + verdict

## Own disassembly evidence (0x448d10–0x448d98, this lane)

- `448d16: cmp [esi+0x240], edi(0); jne 0x448d3e` — nonzero key skips the load path entirely (no zeroing, no advance).
- Zero key: `448d1e: call 0x447470` (load); `448d23: test al,al; jne 0x448d2b` (success).
- FAILURE edge: `448d27: xor eax,eax` (state := 0); `448d29: jmp 0x448d4d` — straight into the COMMON TAIL. No return; zeroing/advance/lookup all bypassed.
- Success: `448d2d/448d33: mov [esi+0x258],0 / mov [esi+0x25c],0`; `448d39: call 0x448030` (advance); fall into `448d3e: mov eax,[esi+0x240]` (RELOADED key), push, `448d45: call 0x455100` (lookup), result in eax reaches the same tail.
- COMMON TAIL at 0x448d4d, exact order:
  1. `448d4d: edi := [esp+0xc]` (destination); `448d51: ecx := [edi+8]; shr ecx,0xe; test cl,1` — DESTINATION's own 0x4000 bit read FIRST (before any dest write).
  2. `448d5a: mov [edi+4], al` — state byte stored at dest+4 (0 on failure path).
  3. Bit set: `448d5f: edx := [esi+0x248]; or edx,0x4000; [edi+8] := edx`. Bit clear (`je 448d70`): `eax := [esi+0x248]; [edi+8] := eax` — verbatim copy.
  4. `448d79: edx := [edi]` (vtable); `448d7b: eax := [esi+0x24c]` (value); `448d81: edx := [edx+0x128]`; `push 1; push eax; ecx := edi; call edx` — slot +0x128 with (value, 1).
  5. `448d8e: push esi; ecx := edi; call 0x455d10` — attach with the source.
  6. `pop edi; pop esi; ret 4`.

## Diff confinement (5121537..41ee789, verified on PC this lane)

PC HEAD = 41ee789a85925a1255052802c7be29ec86af1018 exactly, tree clean, parent 5121537.
`git diff --stat`: 1 file (crates/fo3_esm/src/file_state.rs), 58 insertions / 15 deletions — matches brief.
Three hunks only: (a) the function's doc sentence (failure clause rewritten), (b) the function body, (c) its existing test's failure half. No other file, function, or test touched.
Worktree file scp'd (explicit single project path) — SHA-256 ea945dd8aba775543dc6986911132f6dcf6c4bccc7f0ad553056a4ccdae6ad00, identical to the FIX2 lane's recorded edited-file hash.
Success and nonzero-key paths element-for-element unchanged from the RA-audited 5121537 shape: success = zero pair -> advance -> lookup of the re-read key (port reads self.data_key at the lookup call, after load+advance — same reload semantics as binary 448d3e); nonzero = lookup directly, no zero/advance. Only the failure branch changed: `return 0` replaced by state := 0 falling through to the unchanged tail.

## Element comparison — FIXED failure path vs binary

| Element (binary) | Port at 41ee789 | Verdict |
|---|---|---|
| state := 0 on load failure (xor eax,eax) | else-branch yields 0 as `state` | MATCH |
| zeroing of +0x258/+0x25c SKIPPED (jmp bypasses 448d2d/33) | position_pair zeroed only inside the success branch | MATCH |
| advance call SKIPPED (bypasses 448d39) | advance(self) only inside success branch | MATCH |
| lookup SKIPPED (bypasses 448d3e-45) | lookup called only in success / nonzero branches | MATCH |
| state byte stored at dest+4 (mov [edi+4],al = 0) | tail runs unconditionally: set_state_byte(state as u8) = 0 | MATCH |
| flags: dest+8 bit 0x4000 gates OR of source [esi+0x248] with 0x4000, else verbatim | `if destination.flags() & 0x4000 != 0 { set_flags(self.flags \| 0x4000) } else { set_flags(self.flags) }` | MATCH |
| vtable slot +0x128 called with (value at +0x24c, 1) | set_value(self.value, 1) | MATCH |
| attach call 0x455d10 with source, last | attach_source(self.identity) last | MATCH |
| return value = state | function returns `state` (0 on failure) | MATCH |

Ordering note: the binary reads dest+8 (flags gate) before the dest+4 byte store; the port stores the byte, then reads destination.flags(). Distinct fields (+4 vs +8), the port's flags() is a pure getter — no observable interaction (same stance as the original RA record). No trace divergence.

## Test-assertion verification (each checked against MY disassembly above)

Fixture: source flags = 0x40000, value = 99, identity = 42, position_pair = [1, 2].
Failure half (rewritten in this commit; previously asserted the OLD port behaviour — destination untouched, no calls):
- return 0 — binary state 0. ✓
- lookup call count 0 — failure jmp bypasses call 0x455100. ✓
- advance call count 0 — bypasses call 0x448030. ✓
- position_pair still [1, 2] — zero stores bypassed. ✓
- state_byte == 0 with destination pre-seeded 0xEE — mov [edi+4], al with al=0; the pre-seed makes the store observable. ✓
- dest bit set (pre-seeded flags 0x4000): d.flags == 0x40000 | 0x4000 — or edx,0x4000 on source flags. ✓
- dest bit clear (default flags 0): d.flags == 0x40000 verbatim. ✓
- values == [(99, 1)] — slot +0x128 with (value, 1). ✓
- attached == [42] — attach call with the source. ✓
Every assertion derives from the binary trace; none matches the old port behaviour. No fabrication flag.

## Naming grep

grep over file_state.rs at 41ee789 for FUN_/DAT_/Cls_/GlobalObjectO2 and canon VA patterns (0044xxxx/0045xxxx/448af0/448d10/4479f0/447a50/45be20/45a840/458a30/0x448*/0x447*/0x455*): zero matches — CLEAN.

## Unproven-marker gate

PASS gate checked: every element of the failure path and the full common tail (zero-key branch, load call, failure edge xor/jmp, success zeroing+advance+reloaded-key lookup, nonzero-key path, dest flags read shr 0xe/test cl,1, state-byte store at dest+4, flags verbatim/OR 0x4000, slot +0x128 (value,1), attach call, ret) is proven from THIS lane's own objdump of the real exe — no element rests on either prior record. No unproven element remains.

## Final verdict

**RA PASS (00448d10)** at 41ee789a85925a1255052802c7be29ec86af1018. The FIX2 change is confined to the one function + its doc sentence + its existing test; the fixed failure path (state 0, zeroing/advance/lookup skipped, common tail executed in binary order) matches the binary element-for-element; success and nonzero-key paths unchanged. No ledger flips by this lane.
