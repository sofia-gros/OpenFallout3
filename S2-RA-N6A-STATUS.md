# S2-RA-N6A STATUS — independent re-audit of slice N6-A (commit 5ac1638)

Checker lane, 2026-12-06. Method: fresh objdump of canon binary for all 10 bodies
(my dumps byte-identical to N5-PREP dumps), element-for-element vs the committed code
fetched from the PC worktree (tar SHA256 f3fdd615…66e8 verified PC↔VM).
Canon exe md5 cca1519163124089e768cfe336c416a5 — VERIFIED.
Ledger: all 10 rows field5 == 関数がない未実装 at the stated lines/VAs — VERIFIED, nothing flipped.

## Provenance
- git diff 6a0fa42..5ac1638 = exactly 2 files: lib.rs +1 line (blob a739f244…), new
  menu_dtors_extra.rs 4126 lines (blob 195fb025…). No other file touched; menu_dtors.rs unchanged.
- Decompiler-identifier grep (FUN_/DAT_/param_/unaff_/LAB_/ghidra) over added code: 0 hits.

## Per-row verdicts
| # | VA | Owner | Verdict |
|---|---|---|---|
| A-1 | 006421e0 | HackingMenu | **PASS** |
| A-2 | 00649c10 | HUDMainMenu | **PASS** |
| A-3 | 0065a270 | LockPickMenu | **PASS** |
| A-4 | 00666ca0 | MapMenu | **PASS** |
| A-5 | 0066cc10 | RaceSexMenu | **PASS** |
| A-6 | 0067f3f0 | StartMenu | **FAIL** (one element, see below) |
| A-7 | 0062e040 | SurgeryMenu | **PASS** |
| A-8 | 006313b0 | StatsMenu | **PASS** |
| A-9 | 00633eb0 | BarterMenu | **PASS** |
| A-10 | 00639770 | ComputersMenu | **PASS** |

**Result: 9 PASS / 1 FAIL.**

### A-6 StartMenu — the single divergent element
In the allocate-if-null branch for [0x10770b0], the binary zeroes the fresh block in the
order **[block+4]=0 first (67f4bc), then [block]=0 (67f4bf)**. The port zeroes in the
opposite order: `write_unaligned(slot as *mut u32, 0)` (offset 0) then
`write_unaligned(slot.add(4) …)` (offset 4). Assignment order is part of the computation
trace under RULES.md, so this row does not reach 100%. Everything else in the body matches:
bit-6 gate on [esi+0x1a0] → float call with [0x1076358]; object call (6,1) on [0x11790c8];
tile gate on [0x10770ac] (non-null, byte+0x1a0 bit0 clear) with byte [0x107903b]=0 BEFORE
fade_query(0xffff,0,0) and fade_apply on non-zero; controller call on [0x10799fc];
[0x10770ac]=0 then tile entry on ADDRESS 0x1077160; alloc/free/clear shapes in all three
slot states; checked release of member +0x1b4 (no clear); ListBox order 0x16c(0x67e7d0),
0x13c(0x63dfc0), 0x10c/0xdc/0xac/0x7c (shared 0x67f130); base last. The swapped stores are
both zero stores to adjacent words with no intervening read/call, so the final state is
identical and no test can observe the order — but the trace order differs. Fix is swapping
the two write_unaligned lines.

### Claim arbitration (all impl claims CONFIRMED from my own disassembly)
- SurgeryMenu: three globals [0x1077304]/[0x1077334]/[0x107739c] are checked-decref-and-clear
  (decrement at +4 via import 0xd9b064, vtable+4 call on zero, store inside the non-null
  branch), NOT plain clears. Member +0xf0 released twice (first with clear, re-read second
  without), +0xf4 without clear. Vector iterator +0xc8 (size 4, count 6, dtor 0x424aa0). TRUE.
- HUDMainMenu: [0x10762b4]'s +4 object gets deleting call (vtable[0], flag 1) first; manager
  vtable+0xe8 call with [0x1076350]; checked releases of [0x1076350]/[0x1076340]; +0x15c list
  drained node-by-node (free value; move next up / clear value at end; 0x6c8220 + free per
  node); [0x10762b4]=0 lands AFTER the drain, BEFORE the four list-head destroys
  (0x238/0x230/0x224/0x21c). Then member +0x198 (0x618880), sub-object +0x168 (table
  0xe05658, clears 4/12/8), destroy on +0x15c head, base last. TRUE in full.
- StatsMenu: [0x107724c] value destroyed (0x6312d0) + freed BEFORE slot clear; clear is
  unconditional and sits before the ListBox calls. [0x1077248]=0 first, unconditional.
  Member +0x64 via 0x631350 + free, slot never written. ListBox 0x1ec/0x1bc/0x18c distinct,
  0x15c/0x12c shared 0x630df0. Vector +0x28 (0x10, 3, 0x62d6a0). TRUE.
- BarterMenu: walks two list heads inside the global object ([0x1075e6c]+0xf8, then reload,
  +0x100; per node 0x47fd30 + free, stop on null value or null next), list-head-destroys
  both heads (reload for the second), then TES-singleton call 0x43c1c0 on [0x106cdcc]
  UNCONDITIONALLY, then [0x1075e6c]=0, member destroys +0x100/+0xf8, shared ListBox
  0x633cb0 on +0xc4/+0x94, base last. TRUE. Modelling judgement: the two typed
  HudListNode fields reproduce the binary's observable trace exactly (walk order, values,
  calls); in the 32-bit original the heads are 8-byte (value,next) pairs at +0xf8/+0x100
  with no overlap, and the 64-bit typed model keeps them as separate fields — observable
  trace matches. PASS stands.
- StartMenu: [0x10770ac] read + gated fade sequence and allocate-if-null-then-free on
  [0x10770b0] — TRUE (except the zeroing store order above).
- ComputersMenu: [0x1075ff4]=0 unconditional BEFORE the [0x1075ff8] object is used
  (0x638300 + free); [0x1075ff8]=0 before the +0x98 list-head destroy. TRUE.
- Base chaining: destroy_menu (N5-B Menu base, 0xbfd0f0) is the LAST call at all 10 sites. ✓
- MapMenu ListBox calls match binary VAs by member: 0x1b0→0x6635a0, 0x180→0x663170,
  0x150→0x662d40, 0x120→0x664750, 0x88→0x63fda0, in binary order, via distinct hook slots.

## Blast radius (per-site, from binary)
- drain_hacking_list ×2 sites (642215–64229a vs 64229c–64231a): identical instruction
  sequence; only head/tail/count offsets differ (+0x168/16c/170 vs +0x174/178/17c). Global
  side identical: node link ← [0x106e588], [0x106e5a4]−=1, [0x106e588]←node, flush import
  0xd9b06c (0x106e5a0, 0, [0x106e5a0]) only on reaching zero, member count −1, then value
  deleting call (vtable[0], flag 1) when non-null. Helper matches at both sites.
- checked_ref_release — 12 sites in the binary (impl record's "×11" undercounts by one):
  HUD ×2, LockPick ×2, Surgery ×6 (3 globals + member +0xf0 twice + +0xf4), RaceSex ×1
  (+0xd4), StartMenu ×1 (+0x1b4). EVERY site: null-skip, decrement at object+4 via import
  0xd9b064, vtable+4 call only on zero. Clear behaviour per site matches the code exactly:
  inside-branch clears at HUD ×2, LockPick ×2, Surgery globals ×3 and Surgery +0xf0 first;
  no clear at Surgery +0xf4, Surgery +0xf0 second, RaceSex +0xd4, StartMenu +0x1b4.
- inline_sub_object_teardown ×4 sites (HUD +0x168, Map +0x1e0, RaceSex +0xdc both phases):
  gate on field+4, call with field+4, clears in order 4, 12, 8 — matches at every site.
- reset_sized_buffer ×3 sites (RaceSex buffers at +0x98 then +0x90, Computers +0xb4):
  free-if-non-null, data=0, word+6=0, word+4=0 — matches at every site.

## Test-pin gate
- 44 new tests present (Hacking 5, HUD 4, LockPick 5, Map 4, RaceSex 4, Start 5, Surgery 4,
  Stats 4, Barter 5, Computers 4). Every conditional store/call is exercised in a non-no-op
  state: checked releases pinned in null / decrement-nonzero / decrement-zero branches,
  global slots pre-filled, Start alloc pinned in all three states (non-null free; null→
  alloc success with block pre-filled 0xFF and asserted zeroed + freed; alloc failure with
  no free). No impossibility exceptions claimed or needed. The one unpinnable element is
  the StartMenu zeroing STORE ORDER (both stores write 0, no observable difference) — it is
  judged from the binary alone, above.
- Independent re-run on a clean git-archive snapshot of 5ac1638 (PC, mtimes reset, private
  target dir A:\tmp\ra-n6a-target): **cargo test -p fo3_gamebryo_core → 887 passed, 0 failed**
  — reproduces the impl lane's count exactly.

## Notes
- No port code, ledgers, or STEP2-STATUS.md edited by this lane.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-n6a/ (fresh disasm, code snapshot).
