# S2-RA-L264-REPOINT — Status / Verdict

Lane: scoped independent re-audit, VM-side, READ-ONLY. NO code, ledger, or commit changes made.
Subject: Ledger-S001 line 264, VA 0x0040a320 — the ExtraDataList add body itself.
Current ledger field 5 (read myself, all 8 fields): **関数がない未実装** (field 4 port_location = `-`;
fields 7/8 record the old census's "no port counterpart" — superseded by the int6 tree, which the
census did not cover). Canon trace in field 6 used as the check text; the binary arbitrated.
Re-point basis under audit: int6 `ExtraDataList::add`, crates/fo3_gamebryo_core/src/extra_data.rs
at HEAD acfd3e1d5587c6a1ce7a1e7c583ca73732b63bfd.

## RESULT: PASS — every element of 0x40a320 proven in int6's `add` (re-point/flip-ready
## on the element audit). TEST-PRESENCE: ABSENT for add's own prepend-set contract —
## a test slice is required; spec in §4 below.

## Verification performed (this lane, independent)
- PC HEAD confirmed = acfd3e1d5587c6a1ce7a1e7c583ca73732b63bfd (ssh-pc.sh git rev-parse,
  windowless, read-only). Fresh per-file `git show` of extra_data.rs at that commit;
  CRLF-normalized content hashes (git hash-object) to bfb634c61a9f8b8d5e2566d20fb83ca7e07ea89a
  = PC `git ls-tree` blob at that commit. MATCH.
- Canon re-disassembled myself (capstone) from the VM exe copy, MD5
  cca1519163124089e768cfe336c416a5 (matches the brief): body 0x40a320 in full including both
  jump targets and the merged tail, selector byte table at 0x40a3c8 and jump table at
  0x40a3c0 decoded from exe bytes, lock-enter 0x409a80, cache-store helper 0x40a1f0,
  probe helper 0x40a1a0, lookup 0x40a4c0, plus an exe-wide census of writes to the cache
  generation counter 0x106c964.
- Whole ExtraDataList context read from the fresh fetch: struct (entries Vec, presence
  [u8; 0x12], cache [Option<usize>; 0x8D]), Default, mark_type/has_type, add, remove family,
  get_by_type/get_by_type_mut, and the type_id() arms for all five prepend-set variants.
- Add-contract record relied on: **S2-RA-REHOME-GA-STATUS.md** (lines 25–37: add 0x40a320
  re-disassembled incl. jump-table decode, prepend set exact, == int6 add insert(0)/push/
  mark_type; duplicate case judged) and **S2-RA-GEN-S001-BESPOKE-5-STATUS.md §0x40a320
  assessment** (line 83: full disassembly + table decode, "matches RA-REHOME-GA's proven
  int6 `add` behaviour exactly"). Corroborated by S2-BESPOKE-6-PREP.md §1.6/§2.1 step 4/§2.2
  item 2. My own disassembly this lane reproduces all of it instruction-for-instruction.

## Element verdicts (canon 0x40a320, my disassembly, vs int6 `add` @ acfd3e1)
1. **Prepend-set membership — PASS.** Canon: `movzx eax, byte [edi+4]` (entry type);
   `add eax,-0xC; cmp eax,0x1F; ja append` — types outside 0x0C..0x2B append directly.
   In range: selector byte from table 0x40a3c8 (decoded by me: selector 0 at exactly
   {0x0C, 0x0D, 0x0E, 0x15, 0x2B}, selector 1 elsewhere), jump table 0x40a3c0 =
   [0x40a351 prepend, 0x40a3a4 append]. int6: `match type_id { 0x0C|0x0D|0x0E|0x15|0x2B =>
   insert(0), _ => push }` — the exact five bytes; types below 0x0C and above 0x2B fall to
   push, as in canon.
2. **Prepend link operation — PASS.** Canon 0x40a351: `eax=[esi+4]` (head); if head≠0,
   `[edi+8]=eax` (entry.next = old head); then `[esi+4]=edi` (head = entry). int6
   `entries.insert(0, extra)`: entry becomes head, old head becomes second — Vec order ==
   chain order.
3. **Append link operation — PASS.** Canon 0x40a3a4: head==0 → jump 0x40a35b (head =
   entry); else walk `[eax+8]` links to the tail and store `[tail+8]=edi`. int6 `push`:
   entry becomes last; on an empty list it becomes the sole/head entry, matching canon's
   empty-list convergence of both paths onto head = entry.
4. **Presence-flag update — PASS.** Both paths merge at 0x40a35e: `ecx=type; eax=type>>3;
   cmp eax,0x12; jae skip; or byte [esi+8+eax], 1<<(type%8)` (the `and ecx,0x80000007`
   sequence is the signed-mod expansion; for a u8 type byte it equals type&7). int6
   `mark_type(type_id, true)`: `index = type_id>>3; if index < 0x12 { presence[index] |=
   1<<(type_id%8) }` — same guard, same bit, run after the link on both paths. The entry is
   linked unconditionally in canon even when index ≥ 0x12 (only the bit is skipped); int6
   likewise links first and guards only the bit.
5. **No dedup — PASS.** The canon body contains no comparison of the new entry's type
   against any existing entry (the only traversal is the append tail-walk over +8 links,
   which never reads a +4 type byte). int6 `add` performs no lookup. Duplicate adds yield
   duplicates in both (canon behaviour exercised by L282 per BESPOKE-6-PREP §2.1).
6. **Entry initialization on add — PASS (none, in either).** Canon add writes only
   entry.next (prepend path, head non-null), tail.next / head, and the presence byte. It
   never writes the entry's type byte, vtable dword, or payload — construction is the
   caller's ctor, completed before the call. int6 `add` takes a fully constructed
   `ExtraData` value and stores it untouched. Canon does not zero entry.next on the
   append/empty paths (it relies on ctor zeroing); the Vec model carries no next field —
   position is the linkage — so no defined state is lost.
7. **Return value — PASS.** Canon ends `mov eax, edi` (0x40a39d), `ret 4`: it returns the
   very entry pointer it was handed — an identity value, no new state; canon callers
   continue with the pointer they themselves pushed. int6 returns `()`; nothing a caller
   can observe differs.
8. **Lock pair — PASS (no list computation).** Enter: call 0x409a80 on the global lock
   object 0x106c980 (recursive owner lock: current-thread-id compare via import
   [0xd9b070], recursion counter at 0x106c984). Leave (merged tail): `--[0x106c984]`; on
   zero, release via import [0xd9b06c]. The pair brackets the link+flag update but computes
   nothing about the list. int6's `&mut self` provides the same exclusion in the owned
   model; no observable list state differs.
9. **Cache maintenance — PASS, judged independently for add itself.** Canon add touches
   the TLS first-match cache NOWHERE: the full body contains no fs:[0x2c] access, no call
   to the cache-store helper 0x40a1f0 (which only the lookup 0x40a4c0 calls, on a scan
   hit), and no write to the cache generation counter 0x106c964 — my exe-wide writer
   census finds bumps only at 0x40a162 (flush helper at 0x40a150), 0x40a437 (inside
   remove-by-type 0x40a3f0), and 0x40ed03/0x40ed73 (0x40ecb0 remove family); none inside
   0x40a320. int6 `add` calls `invalidate_cache()`, which writes [None; 0x8D] over a field
   that is never populated (grep of the whole file at acfd3e1: the only writes to `cache`
   are the Default init and `invalidate_cache` itself; `get_by_type` only reads it).
   Writing None over None has no observable effect, and canon's non-touch has none on this
   body's trace either — no divergence is producible on 0x40a320's own trace. Any
   stale-cache effect would materialize inside a later lookup body (0x40a4c0, a different
   ledger row, judged in RA-REHOME-GA and in S2-RA-L312-REPOINT note (a)); it is not an
   element of this body.
10. **Null-entry path — out of universe, matching treatment.** Canon dereferences
    entry+4 at 0x40a337 (the type-byte load), so a null entry has no defined result
    (allocator-failure path); per the owner's 2026-12-05 UB ruling it is out of the 100%
    universe. int6 construction is infallible, so the int6 path is exactly canon's
    success path. Same judgement as BESPOKE-6-PREP §2.1 and L312 element 5.

## §3 Test-presence check — ABSENT for add's own contract
Grepped all test modules of extra_data.rs @ acfd3e1 (151 `.add(` call sites in test code).
**No test calls `ExtraDataList::add` directly and asserts the prepend/append behaviour of
the five-byte set.** What exists is indirect or partial:
- `set_or_create_dword_stores_or_creates_with_type_link_position` — ONE prepend byte,
  0x0D, exercised only through the `set_or_create_value_for_type_13` wrapper
  (entry_types == [13, 126]); append side via the type-63 wrapper ([126, 63]).
- `every_setter_appends_created_entry_at_tail` — append positions for the
  SET_OR_CREATE_TABLE types, again through wrappers, never `add` itself.
- `presence_flag_gates_the_lookup`, `remove_first_duplicate_still_clears_presence_flag` —
  duplicate adds of append types 16 and 45 with count/first-match assertions (no-dedup on
  the append side only).
- `lookup_walks_past_nonmatching_entries` — adds a type-13 entry among others but asserts
  only per-type field lookups, not order; it would pass even if 0x0D appended.
No position assertion exists anywhere for prepend bytes 0x0C, 0x0E, 0x15, 0x2B, and no
test asserts add's count/has_type contract per byte. The flip therefore needs a test
slice (L312 pattern) per §4.

## §4 Test spec for the re-point slice (one test in extra_data.rs's test modules)
`add_links_prepend_set_at_head_and_all_others_at_tail` — all adds via `list.add(...)`
directly; order read via the existing `entry_types` helper; constructors exist for every
byte named (0x0C ExtraIntValue0C, 0x0D ExtraScript, 0x0E ExtraIntValue0E, 0x15
ExtraIntValue15, 0x2B ExtraTeleport, sentinel 0x7E ExtraDataValue7E):
1. **Each prepend byte**: for T in {0x0C, 0x0D, 0x0E, 0x15, 0x2B}: fresh list, add the
   0x7E sentinel, add T → entry_types == [T, 0x7E], count == 2, has_type(T) true.
2. **Append bytes incl. range edges**: for T in {0x0B (just below the selector range),
   0x0F and 0x2A (in-range, non-set), 0x2C (just above the range)}: same seeding →
   entry_types == [0x7E, T], count == 2, has_type(T) true.
3. **Mixed-add order**: add 0x10, then 0x0C, then 0x19, then 0x2B →
   entry_types == [0x2B, 0x0C, 0x10, 0x19], count == 4.
4. **No dedup, both sides**: add 0x0D twice with distinguishable payloads → count == 2,
   the second-added at index 0; add an append type (0x10) twice → count grows by 2, the
   first-added of the pair earlier in entry order.
5. **Presence-bit top edge**: add type 0x89 (flag index 17, the highest constructible
   byte below the 0x12 guard) → has_type(0x89) true. (A type byte ≥ 0x90, flag index
   ≥ 0x12, has no typed variant in the model, so canon's bit-skip-on-add state is not
   constructible through the public API — same treatment as the non-constructible states
   noted in S2-RA-L312-REPOINT §4.)

## §5 Naming grep
Add implementation and its whole ExtraDataList context (fetch lines 160–360) grepped, and
the whole file: no FUN_/DAT_/Cls_/GlobalObjectO2 identifiers, no canon VAs (0x40a320 /
0x0040… forms) in code, comments, or tests. Hex literals present are type bytes and field
offsets only. CLEAN.

## Flags
None. No tool result was flagged. PC access read-only (git rev-parse / ls-tree / show via
ssh-pc.sh, windowless); no code or ledger edits; no pushes.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-l264-repoint/ (extra_data_acfd3e1.rs,
disas264.py, dis_out.txt).
