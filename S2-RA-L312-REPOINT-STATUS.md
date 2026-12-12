# S2-RA-L312-REPOINT — Status / Verdict

Lane: scoped independent re-audit, VM-side, read-only. NO code or ledger changes made.
Subject: Ledger-S001 line 312, VA 0x0040b160 — re-point evidence basis from w27 lineage
(b1db4de, RA-FIX PASS) to int6 `ExtraDataList::set_health_percentage`.

## RESULT: PASS — re-point basis confirmed (all 6 elements PASS; both notes judged sound;
## §4 test spec adequate, one minor missing case named)

## Verification performed (this lane, independent)
- int6 HEAD on PC = e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b (ssh-pc.sh git rev-parse).
- Fresh byte-exact `git show` fetch of extra_data.rs @ e4ba0ba (scratch:
  step2-scratch-ra-l312-repoint/int6_fresh.txt) hashes (git hash-object) to
  e3b1008551694604a74c2f63d53e2fd75bd1e881 = PC `git ls-tree` blob at that commit. MATCH.
- Canon re-disassembled myself (capstone) from VM exe copy, MD5
  cca1519163124089e768cfe336c416a5 (= RA-FIX verified copy): body 0x40b160, lookup
  0x40a4c0, ctor 0x41d330. All RA-FIX trace elements reproduced instruction-for-instruction.
- All int6 seams read in full from the fresh fetch: add, get_by_type_mut, get_by_type,
  has_type/mark_type, ExtraHealthPercentage struct, type_id arm, payload_float_at arm,
  new_for_type_37, typed accessors, the setter, its sole production caller (XHLT arm).

## Element verdicts (RA-FIX trace vs int6 @ e4ba0ba)
1. Lookup shape / gate order — PASS. Canon 0x40a4c0: presence-bit test FIRST
   (type>>3 vs 0x12 bound, byte [list+8+idx] bit (type&7)); bit clear → return 0, no scan.
   int6 `get_by_type_mut(0x25)`: `if !self.has_type(0x25) { return None }`, then
   `iter().position(...)` first-match. Gate order + first-match identical. The typed
   accessor `get_extra_health_percentage_mut` adds only a variant-pattern filter.
2. Present path store-only — PASS. Canon: `fld arg; fstp [eax+0xC]`, nothing else, ret.
   int6: `h.health = value; return;` — `health` is the variant's ONLY field and the
   payload_float_at arm (byte_offset == 0xC → v.health) proves it IS the +0xC dword.
   No other field exists to touch; no create.
3. Absent construction — PASS. Canon ctor 0x41d330 (alloc size 0x10): [obj]=vtable
   0xdb5880 (not computation), byte[obj+4]=0x25, [obj+8]=0 (next), [obj+0xC]=float arg.
   int6: `ExtraHealthPercentage { health: value }`; type_id arm → 0x25; float at +0xC
   per payload arm. Identical stores; vtable/next have no counterpart in the owned model.
4. Insertion via add — PASS. int6 `add`: prepend set {0x0C,0x0D,0x0E,0x15,0x2B} →
   insert(0); all else → push (tail); then mark_type(type_id, true). 0x25 ∉ prepend set
   (canon selector table: index 0x19 → selector 1 = append path 0x40a3a4, RA-FIX +
   disposition) → tail append + presence bit, exactly canon.
5. Allocator-failure — PASS (excluded, MATCH out-of-universe). Canon passes null into
   add 0x40a320 which dereferences it → no defined result; UB-class per owner
   2026-12-05 ruling. Unmodelled on both trees (int6: infallible Vec push).
6. Return / other effects — PASS. Both `()`, no other state. int6 `add` also calls
   invalidate_cache — unobservable: the int6 cache is never populated anywhere in the
   file (grep: only initialised [None; 0x8D] and reset by invalidate_cache).

## Note (a) — lookup seam re-judged against canon 0x40a4c0 as used HERE: SOUND / PASS
Canon 0x40a4c0 = presence gate → TLS cache probe → head-to-tail first-match scan
(cache populated only from a scan hit, via 0x40a1f0 with the found node, and the probe
validates the cache against this list's identity before trusting it). int6's
get_by_type_mut = presence gate → first-match scan, no cache. On every path this row
exercises the behaviour is exactly canon's: bit clear → absent verdict without scanning;
bit set → the type-0x25 entry is returned and stored to (bit set with no entry: canon
scan returns null → absent branch; int6 position() → None → absent branch — same).
The cache is a memo of prior first-match results for the same list, not a source of a
different node; under the model's invariant (presence bits and entries maintained
together by add/remove/clear) it cannot change the outcome. The only theoretical
divergence — duplicate type-0x25 entries plus a stale cache pointing past the first —
is not producible on this row's paths (the setter itself never creates a duplicate:
create happens only after a gated miss). Seam behaviour on this row = canon's. PASS.

## Note (b) — w27 0x77 payload-preservation sub-case unrepresentable: CONFIRMED
Canon evidence (mine): absent branch allocates exactly 0x10 bytes; ctor 0x41d330 writes
dwords at +0x0 (vtable), +0x8 (next), +0xC (float) and the type byte at +0x4. The entry
is 0x10 bytes total, so the payload region is exactly ONE dword at +0xC — there is no
payload dword 1 in canon for type 37. The w27 model's dword 1 = 0x77 was an artefact of
its generic Vec<dword> payload representation, not canon state. int6's typed
single-field `ExtraHealthPercentage` therefore loses NO defined canon state, and
dropping the sub-case in the adapted test is correct. CONFIRMED.

## §4 test-spec judgement: ADEQUATE (covers the defined-behaviour contract) — 1 missing case named
The proposed one test exercises: absent-create on empty list (value read back via
get_extra_health_percentage + float_for_type_37_at_dword_0 — both seams verified present
on int6; has_type(0x25) asserted), tail position on create (pre-added different-type
entry → type-37 entry LAST; discriminates a prepend-carry error), present-branch second
call (exactly one type-37 entry, value overwritten; discriminates duplicate-create).
Both branches + tail + presence bit are covered, matching the brief's contract.
MISSING CASE (minor, recommended addition to the slice, not a body concern): present-
branch POSITION preservation — seed a type-0x25 entry that is NOT last, call the setter,
assert it stays at its original index. This is the int6-representable residue of the
dropped 0x77 sub-case: a recreate-on-present implementation would move the entry to the
tail while passing count+value checks. No other missing case found (gate-order and
bit-set-but-absent states are not constructible through int6's public API, so their
absence from the spec is correct).

## Naming grep
Audited regions (setter, add, get_by_type_mut, struct, type_id/payload arms, typed
accessors) grepped: no FUN_/DAT_/Cls_/GlobalObjectO2 and no canon VAs (0x0040…/0x40a4c0
forms) in code, comments or tests. Whole-file grep for the identifier patterns also
clean. Hex literals present are type bytes / offsets (0x25, 0xC), not addresses. CLEAN.

## Flags
None. No tool result was flagged. PC access read-only (git rev-parse/ls-tree/show via
ssh-pc.sh, windowless); no code or ledger edits; no pushes.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-l312-repoint/ (int6_fresh.txt, dis2.py).
