# S2-RA-S003-NEXT22-FIX — scoped re-audit of ONE element of 0045cc40 (fix f18ad65)

Lane: S2-RA-S003-NEXT22-FIX (VM scoped element re-audit)
Scope: ONLY the second-node comparison element of row 0045cc40 in
crates/fo3_esm/src/animation_dispatch.rs, fixed in commit
f18ad6550f981760394deb7c8aa174eed9d287ed (parent 96e656f) on PC worktree
A:\Project\openfo3-s2-w01. Rest of 0045cc40 already RA-PASS per
S2-RA-S003-NEXT22-STATUS.md and was NOT re-audited here.
No ledger edits, no code edits, no PC builds/tests (by brief).

## Stages (Improvement #22)
- [x] Stage 1: status created early; source records read (RA fail + W3 fix); exe MD5 verified
- [x] Stage 2: own disassembly of 0045cc40 — second-node raw cmp, first-node null corner unreachable
- [x] Stage 3: commit via PC git archive -> scp -> SHA-256+size verified -> safe extract; git show diff scope
- [x] Stage 4: fixed expression case table (own 0/non-0 x node(1) null/0/non-0); new test vs binary
- [x] Stage 5: naming grep on changed file; verdict with UNPROVEN-MARKER GATE applied

## Evidence

### Binary (own objdump, GNU objdump intel syntax, VM exe MD5 cca1519163124089e768cfe336c416a5 — matches brief)
Body 0045cc40, relevant slice (addresses are my disassembly offsets, not port identifiers):
- 45cc44-4e: player global [0x107a104] null -> je 45cd0e (return false).
- 45cc54-5d: push 0; call 0x76ff40 (node(0)); test eax,eax; je 45cd0e (return false).
  => a null first-node result returns false BEFORE any node comparison.
- 45cc63-6a: second global [0x106deb0] null -> return false.
- 45cc70-83: edi = [esi+8] (own node); push 0; call 0x76ff40 again; cmp edi,eax; je 45ccf5
  (input-query branch). This cmp is also raw, but it can only be reached with a non-null
  first-node result already established (previous test), so the own==0 / node(0)==null
  corner is UNREACHABLE as a match — both records' claim CONFIRMED. (Binary re-calls
  node(0); the port caches the first result. Identical under the established seam
  contract that player_node is a pure query; not part of the scoped element.)
- 45cc85-97 (THE SCOPED ELEMENT): edi = [esi+8] reloaded; push 1; call 0x76ff40 (node(1));
  cmp edi,eax; je 45ccf5. There is NO test eax,eax / null gate between the call and the
  cmp — a RAW dword comparison. Own node 0 with node(1) returning null (raw 0) IS equal
  and enters the input-query branch. Claim (1) CONFIRMED.
- 45cc99-a8: third comparison, own [esi+8] vs selected field [ecx+0x5f8], je 45ccf5 (already RA-PASS, noted only for branch target).
- 45ccf5-fc: input-query branch: push 0; push 0x40c; call 0x61ac60; its al is the result.

### Port code (from the verified commit archive, see transfer below)
animation_dispatch.rs sha256 76bcd2afcf692aecda961d319dcf8cd57bd08c3da3ff7f8950754f9c1cb6ff47
— matches the W3 fix record's PC-side hash for the fixed file (independent cross-check).
- Gate order in NodeMatch::matches: player_present -> player_node(0) None => return false
  -> extra_present -> disjunction -> fall-through gates. Same order as binary gates above.
- Fixed line (line 90): `self.node == (env.player_node)(1).unwrap_or(0)`
  inside `self.node == first_node || ... || self.node == env.selected_node`,
  branch body `return (env.input_query)(0x40c, 0);`
- Short-circuit parity: binary reaches the node(1) call only when the first comparison
  fails (je skips it otherwise); Rust `||` likewise evaluates player_node(1) only when
  the first comparison is false, and exactly once. Call-count behaviour matches.

### Case table — fixed expression vs binary raw cmp (claim 2)
Seam contract (established in prior RA, stated as the assumption it is): player_node
returns Option<u32> where None encodes the raw null dword 0 and Some(v) encodes raw v.
unwrap_or(0) is therefore exactly the raw dword. All combinations:
| own node | node(1) seam | raw node(1) | binary cmp edi,eax | port `own == unwrap_or(0)` |
|---|---|---|---|---|
| 0 | None | 0 | equal -> input branch | 0==0 equal -> input branch |
| 0 | Some(0) | 0 | equal -> input branch | 0==0 equal -> input branch |
| 0 | Some(n!=0) | n | not equal | 0!=n not equal |
| n!=0 | None | 0 | not equal | n!=0 not equal |
| n!=0 | Some(0) | 0 | not equal | n!=0 not equal |
| n!=0 | Some(m) | m | equal iff n==m | equal iff n==m |
All six cases reproduce the binary. (None and Some(0) collapsing to the same raw 0 is
correct: the binary has no such distinction.) The old code `Some(self.node) ==
player_node(1)` differed exactly in row 1 (0 vs None: non-match) — the recorded defect.
Claim (2) CONFIRMED.

### New test (claim 3)
match_zero_node_equals_missing_second_node (added in the same commit, seen in git show):
owner node=0, reference=1; nodes: index 0 -> Some(7) (present, != 0, so the first
comparison is false and cannot be the matcher), index 1 -> None; selected_node=3 (!= 0,
cannot be the matcher); extra_present/player_present true; flag_bit false,
current_reference=9 (!=1), special_view false, manager_active=false, so the fall-through
would return !manager_active = true with NO input-query call. Input query records its
args and returns false. Assertions: result == false AND recorded calls == [(0x40c, 0)].
- Expectations are the BINARY's behaviour: raw cmp 0 vs null-0 is equal at 45cc95-97,
  branch 45ccf5 calls the query with (0x40c, 0) and returns its result (false here).
- The test DISCRIMINATES: under the old Option comparison the corner falls through,
  returning true with no query call — both assertions would fail. It does not enshrine
  port output (the old port's output is the opposite of what it asserts).
Claim (3) CONFIRMED (by reading the test against the disassembly; see gate note below —
this lane ran no tests, per brief).

### Diff scope (claim 4)
PC `git show --stat f18ad65`: 1 file changed, crates/fo3_esm/src/animation_dispatch.rs,
37 insertions / 1 deletion. Full `git show` diff inspected: exactly the one-line
comparison change plus the one added test above. Nothing else. Parent confirmed
96e656f (git log on the PC worktree). Claim (4) CONFIRMED.

### Transfer integrity
PC `git archive` tar: size 10,741,760 bytes, SHA-256
91c4581e39e2da55937e36ea22d83e672858771d129de64aef8554678fe112e8 — identical on PC
(Get-FileHash) and VM (sha256sum) after scp (options inline+quoted, explicit project
path only). Extracted on the VM with Python tarfile next()+extractfile(), per-member
length asserted (468 members, 10,388,673 file bytes, no path escapes) into
~/workspace/openfallout3/step2-scratch-ra-next22-fix/extracted/.

### Naming grep (claim 5)
On the changed file from the commit archive: grep for FUN_ / DAT_ / Cls_ /
GlobalObjectO2 and for canon addresses (0045…, 0x45…, 45cc40): ZERO matches. Hex
literals present are data values/masks (e.g. the 0x40c query code, bit masks) — the
binary's own call arguments/data, not identifiers, same precedent as the prior RA.
CLEAN.

## UNPROVEN-MARKER GATE (applied to this verdict)
- PROVEN by my own work: binary gate/cmp structure (own objdump), fixed expression and
  its case table (own reading of the committed file), test expectations vs binary
  (own reading), diff scope (PC git show), file/archive hashes, naming grep.
- NOT proven by this lane, and NOT claimed: test EXECUTION (no builds/tests run, per
  brief — the W3 record's 232 lib / 37 integration / 269 total on the 96e656f base is
  the fix lane's evidence, not re-run here); the rest of 0045cc40 beyond this element
  (rests on S2-RA-S003-NEXT22's RA-PASS, out of scope); seam purity of player_node
  (established contract from prior slices, assumed, not re-derived).

## Verdict
**PASS — 0045cc40 is flip-ready.** The scoped element (second-node comparison) now
matches the binary in all cases: the fix replaces the Option comparison with the raw
comparison `self.node == (env.player_node)(1).unwrap_or(0)`, the first-node null corner
is unreachable in both binary and port (early return), the new test's expectations are
binary-derived and discriminating, the commit touches only animation_dispatch.rs, and
naming is clean. No element of this row remains in doubt within the scope above.
