# S2-RA-S003-NEXT25 — Independent Element Re-Audit

Scope: 7 genuinely-new NEXT25 rows at NEXT25-FIX commit 51215374e14500931aee7cd994dd82bb55431542
PC worktree A:\Project\openfo3-s2-w01 (branch port/s2-w01), file crates/fo3_esm/src/file_state.rs
Rows: 00448af0, 00448d10, 004479f0, 00447a50, 0045be20, 0045a840, 00458a30
Out of scope: 6 duplicated rows (already RA-PASSed on NEXT23) — not re-audited.
Audit only — no commits, no ledger edits, no flips.
Evidence basis: REAL-EXE VAs, VM exe copy ~/workspace/openfallout3/playercam-work/Fallout3.exe
(MD5 verified this lane: cca1519163124089e768cfe336c416a5 — matches).
Match standard: computation trace must match (conditions+order, iteration, assignment/call
order, side effects, constants); syntactic vehicle may differ.

## Stages
- [x] Stage 0: early status created, implementation + FIX records read, ledger rows read
- [x] Stage 1: port code at 5121537 extracted (scp of worktree file, PC HEAD verified =
      5121537, tree clean; SHA-256 1b3315f77009d1493379d46feedbbed9fcb9d204e1696b76ad58d05eb6b7995f
      — identical to the FIX lane's recorded fixed-file hash)
- [x] Stage 2: exe bodies disassembled at all 7 VAs (objdump, this lane, scratch
      ~/workspace/openfallout3/step2-scratch-ra-next25/dis_*.txt), element-by-element comparison
- [x] Stage 3: seam judgements, naming grep, unproven-marker gate
- [x] Stage 4: verdict table + final verdict line

## Per-row verdicts

| VA | verdict | basis (binary trace vs port) |
|---|---|---|
| 00448af0 | **PASS** | Binary: +0x268/+0x26c zeroed first; target = [+0x264]+0x18; gate = key [+0x240] == sentinel global (ds:0xf4a768) evaluated FIRST, else test [+0x248]&0x40000 clear → seek via stream [+0x10] vtable slot +0x14 with (target, dword ds:0xe2c4d0); then +0x258/+0x25c zeroed; tail-jmp advance 0x448030. Port identical element order, incl. Rust `||` short-circuit (equality first, flag test only on inequality) and wrapping_add(0x18). Globals verified in image: ds:0xe2c4d0 = 0 (objdump -s; enum table 0,1,2), ds:0xf4a768 = 0 — port takes both as supplied parameters, doc states the zero. |
| 00448d10 | **HELD** | Success/nonzero paths match the binary element-by-element (see refinement note below). DIVERGENCE on the header-load failure path — see below. |
| 004479f0 | **PASS** | Binary: param null → return, nothing. Else alloc 0x1c (call 0x86b930), push onto list at +0x290 (call 0x49fac0), then copy source dwords +0,+4,+8,+0xc,+0x10,+0x14 in that order (7th dword is the link, not copied). Port: None → nothing; Some → insert(0, *source). Binary links before copying, port's Vec insert is atomic — no call/callback intervenes between link and copy in the binary, record contents and head position at return are identical; intrusive list modelled as Vec per standing modelling. |
| 00447a50 | **PASS** | Binary: current = [+0x290]; null → return. Next node [+0x294] present: head link := node[+4], head item := node[+0], node link zeroed, node cleanup call 0x6c8220, node freed (0x86ba60), old current freed (0x86ba60). No next node: head item := 0, old current freed. Net trace: head item removed, remainder preserved in order, old item released in both branches. Port: remove(0) when non-empty, nothing when empty — identical at the modelled level; node cleanup/free is the intrusive-list machinery modelled by the Vec (same stance as 004479f0). |
| 0045be20 | **PASS** | Binary: argument stored at +4 BEFORE the cast call 0xc0050a(this, 0, &0xf49e6c, &0xf46078, 0) (argument pushes are prepared earlier but have no state effect; the store instruction precedes the call); cast null → return; success → TAIL jmp to target vtable slot +0x48 with argument 2. Port: field = value first, then optional cast_notify(2). Store-before-cast order, slot +0x48, constant 2 all match. |
| 0045a840 | **PASS** | Binary: movzx word at +8; != 0xffff → return the word zero-extended; == 0xffff → inline NUL scan of pointer at +4 (start ptr+1, load/increment/test loop, subtract) = strlen, returned as int. Port: stored_len == 0xffff → text.len() (byte length of the modelled String); else stored_len as u32 (zero-extension matches movzx). |
| 00458a30 | **PASS** | Binary: old = [+0xa4]; cmp old,new equal → return. Old non-null: InterlockedDecrement(old+4) via import [0xd9b064]; result == 0 → destroy via old vtable slot +4. Store [+0xa4] = new (unconditional once changed, BEFORE the increment); new non-null → InterlockedIncrement(new+4) via import [0xd9b068]. Port: identity gate; old taken → decrement_ref_count()==0 → destroy(); store; new → increment_ref_count(). Order matches exactly, including store-before-increment (implementation record's claim confirmed from the instructions). |

## 00448d10 — HELD detail (element named: header-load failure path)

Binary trace (this lane's disassembly, 0x448d10–0x448d98):
- [+0x240] != 0 → skip load path entirely (no zeroing, no advance).
- [+0x240] == 0 → call load row 0x447470; test al,al:
  - success (al != 0): zero +0x258, zero +0x25c, call advance 0x448030, fall into lookup.
  - **failure (al == 0): `xor eax,eax` (state := 0), `jmp 0x448d4d` — the COMMON TAIL, not a
    return.** Execution continues: state byte (0) stored at dest+4; dest flags = source flags
    with 0x4000 OR-ed iff the destination's own bit is set; dest vtable slot +0x128 called
    with (value at +0x24c, 1); attach row 0x455d10 called on the destination with the source.
- Lookup path: push reloaded [+0x240] (the possibly just-loaded key), call 0x455100, result
  in eax feeds the same common tail.

Port: `if !load_header(self) { return 0; }` — on failure the destination is left untouched
and the value-slot and attach calls are skipped. That is a computation-trace mismatch in
side effects on the failure path. The implementation record's "failure returns 0 with the
destination untouched" misreads the inlined state helper's return-0 as the outer function's
early return; the ledger trace itself (`ASN out->state = state()` followed unconditionally
by the flag branch, the set call and the attach call) agrees with the BINARY, not the port.
Secondary note: the port also returns the state value as i32, while the canon signature is
void and the binary's eax at `ret` is the attach call's residue — the HELD rests on the
failure-path side-effect divergence, not on this.

Refinement verification (per brief, verified not assumed): CONFIRMED against the
instructions — (a) lazy header load: the load row 0x447470 runs only when [+0x240] == 0,
followed (on success) by the +0x258/+0x25c zeroing and the advance call before the lookup
of the reloaded key; (b) the flag OR gate is the DESTINATION's own flags: `mov ecx,[edi+0x8];
shr ecx,0xe; test cl,1` reads dest+8 bit 0x4000 before any dest write, and only then is the
source flags dword [+0x248] stored with `or 0x4000` (set branch) or verbatim (clear branch).
The port matches the binary on both refinements. (The dest-flags read precedes the state-byte
store in the binary and follows it in the port; the read is of dest+8 and the store is to
dest+4 — distinct fields, a pure getter in the port's trait, no observable interaction.)

## Seam judgements (precedents cited)

- 00448af0 / 00448d10: chunk advance (0x448030), header load (0x447470), state lookup
  (0x455100) and attach (0x455d10) are already-合格 collaborator rows supplied as closures;
  the sentinel and seek-origin are supplied values whose image contents were verified above
  (both read 0). Caller-side seams under binary-verified gates, port neither invents a sink
  nor changes the trace — NON-BLOCKING per RA-NEXT22 (0045e6c0) and RA-NEXT24 (00447550)
  precedent. 00448d10's HELD is a trace divergence in the row's own body, not a seam issue.
- 0045be20: runtime cast (descriptor pair 0xf49e6c/0xf46078) + target slot +0x48 modelled as
  one optional closure — same caller-side cast-seam shape as the RA-PASSed NEXT23 rows
  (e.g. 004516e0). NON-BLOCKING under the same precedents.
- 004479f0 / 00447a50: allocator (0x86b930), list push (0x49fac0), node cleanup (0x6c8220)
  and free (0x86ba60) are the intrusive-list machinery, modelled by the Vec — no diagnostics
  sink, no invented behaviour. NON-BLOCKING.
- 00458a30: reuses the landed animation_state CountedObject/RefCountedObject model (count
  at +4, destroy slot). Raw-pointer identity is modelled by object identity; a same-identity
  duplicate Box passed in is dropped uncounted — CountedObject is a plain struct whose drop
  has no side effect, mirroring the binary, where a same-pointer pass has no second object.
  NON-BLOCKING (same modelling stance as the landed gated holder).
- 0045a840: the text pointer is modelled as a String whose byte length stands for the NUL
  scan (no interior NUL by construction). NON-BLOCKING.
- No row's own body formats or writes diagnostics — the RA-NEXT22/NEXT24 "own-body
  diagnostics ⇒ HELD" condition does not arise for any of the 7 rows.

## Naming grep

grep over file_state.rs at 5121537 for FUN_/DAT_/Cls_/GlobalObjectO2 and for canon VA
patterns (0044xxxx/0045xxxx/448af0/448d10/4479f0/447a50/45be20/45a840/458a30): **zero
matches — CLEAN.**

## Unproven-marker gate

Every PASS above rests on elements read from this lane's own disassembly of the binary at
that row's VA (instruction order, branch targets, constants 0x18/0x40000/0x4000/0x1c/1/2/
0xffff, vtable slots +0x14/+0x48/+0x128/+4, import slots for the interlocked pair, and the
two image globals read via objdump -s). The one element found unproven-as-modelled — the
00448d10 load-failure path — is HELD with the element named, not passed.

## Final verdict

**S2-RA-S003-NEXT25: 6 PASS / 1 HELD.** PASS: 00448af0, 004479f0, 00447a50, 0045be20,
0045a840, 00458a30. HELD: 00448d10 — header-load failure path: the binary assigns state 0
and continues through the destination byte store, flag copy/OR, value-slot call and attach
call; the port returns 0 early with the destination untouched. Fix direction (for the
implementation lane, not this audit): on load failure use state = 0 and fall through to the
common tail instead of returning. No ledger flips by this lane.
