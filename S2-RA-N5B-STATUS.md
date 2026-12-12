# S2-RA-N5B — Independent Re-Audit — COMPLETE

Target: commit b387656 on branch port/s2-w106 (parent e52c7ab). Verdict: **ALL 7 ROWS PASS.**

## Provenance / shape
- git diff e52c7ab..b387656 (PC worktree, measured): exactly 2 files, +1778 — new `crates/fo3_gamebryo_core/src/menu_dtors.rs` (1777 lines) + 1-line `pub mod menu_dtors;` registration in `crates/fo3_gamebryo_core/src/lib.rs`. No other files.
- Blob hashes vs git ls-tree b387656, LF-normalized hash-object on scp'd worktree copies: menu_dtors.rs 8b6c22036ca368be928060e71615cae0f2166350 MATCH; lib.rs aa41ccb9b10da541f6388134fcf276b1ad9dcc2f MATCH.
- Decompiler identifiers in added code: grep FUN_/DAT_/param_/Cls_ = 0 hits in both files.
- Exe MD5 verified: cca1519163124089e768cfe336c416a5. All 7 bodies independently disassembled by this lane (objdump, raw extraction at VA−0x400c00); dumps in step2-scratch-ra-n5b/dis_*.txt.
- Test count arithmetic: 22 #[test] in file; 579 base + 22 = 601, consistent with impl's measured PC run 601/0 (not re-run by this lane; code-level pin inspection below).

## Global-writes arbitration (SPEC correction) — IMPL LANE UPHELD, PREP §2 REFUTED on every item
My own disassembly confirms each claimed body-internal global write; N5-PREP §2's "bodies do not touch menu-manager globals" is false for these writes:
- CharGen 00636530: `mov [0x1075f5c],eax` (eax=0) at 636567, before ListBox call at +0x58. CONFIRMED.
- Message 00668bb0: `cmp byte [0x1076ce9],0` at 668be0 (evaluated first), then byte `[0xf6a35c]=1` (668bec), dword `[0x1076cec]=0` (668bf2), conditional byte `[0x1076cea]=1` (668bf9, je-skipped). CONFIRMED, order as implemented.
- Repair 006729a0: `mov ecx,[esi+0x48]; push 0xfa9; call 0xbed770` at 6729ce–6729de — ungated (no null test), BEFORE `mov [0x1076ee8],0` at 6729e8 and ListBox at +0x5c. CONFIRMED.
- RepairServices 006743d0: `mov [0x1076f68],0` at 674407, before ListBox at +0x68. CONFIRMED.
- Credits 0063c090: `mov ecx,[0x10770ac]; test; je skip; call 0x67a7d0` at 63c0bf–63c0d1 — global tile object released only when non-null; slot never written. Then member +0x2c checked release (InterlockedDecrement at member+4 via [0xd9b064], deleting call via vtable+4 only on zero). CONFIRMED.
- Dialog 0063e350: `mov eax,[0x1076138]` (63e37f) loaded BEFORE `mov byte [0x107613c],0` (63e386); gate `cmp dword [eax+0x12c],0` (63e38c) reads through the GLOBAL pointer; on non-zero, this menu's +0x12c value is passed to 0x4c2660 and this slot cleared (63e39c–63e3ab); then call 0x6c94e0 (global controller destroy, 63e3b1); then `mov [0x1076138],0` (63e3b9); then ListBox at +0x40. CONFIRMED in full, including order.

## Menu base (00bfd0f0) trace points — all confirmed in binary and in port
- Flag clear: ecx=id−1001, `cmp ecx,0x3b; ja skip`, store byte 0 at [id+0x11793db] — unsigned ≤59 gate, indexed by id itself. Port: wrapping_sub ≤ 0x3b, index menu_id. ✓
- Tile member +0x14: non-null → call 0x61a7a0(member, 1). ✓
- Registry: signed id−1001; jl skip; `movzx edx, word [0x106a7c4]` (= registry 0x106a7bc + 8); jge skip; call 0x5b3880(ecx=registry, index, &zeroed local). Port matches (size as u16, local null). ✓
- Referenced object +0x04: non-null → [obj+0x3c]=0 → RELOAD slot → re-test → vtable[0] deleting call with flag 1. Port models reload+re-test exactly. ✓
- List-active byte [this+0x1d] compared (bfd193) BEFORE unconditional `mov [edi+4],0` (bfd196). ✓ Walk (when byte≠0): per node value non-null → 0xbef530(value) then 0x86ba60 free (manager 0x1090a78), follow node+4 until null. ✓
- Member-list teardown 0x6c8220(this+8) TWICE, with manager step between: 0x6191a0 returns 0 → lookup 0x6e4eb0(manager=[0x107a0d4], 14, 0) → query 0xbe97a0 ≠ 0 → lookup again (same stack args 14,0) → `or word [result+0x1b92], 8`. Port matches, incl. second lookup reusing key 14/arg 0. ✓

## Blast radius (chain at every call site)
Each small menu stores its own vtable word (CharGen 0xe04c0c, Message 0xe0706c, Repair 0xe0754c, RepairServices 0xe0765c, Credits 0xe04eec, Dialog 0xe05004 — all match binary stores), runs its member teardown at the binary's exact offset (CharGen +0x58→0x630df0, Message +0x3c→0x63dfc0, Repair +0x5c→0x633cb0, RepairServices +0x68→0x633cb0, Dialog +0x40→0x63dfc0; Credits has no ListBox member), then calls 0xbfd0f0 with this UNCHANGED (mov ecx,esi). Port: menu base sub-object at offset 0 in every #[repr(C)] state struct, destroy_menu(&mut state.menu) — this/offset semantics correct at all 6 chain sites. No other callers affected; new module only.

## Per-row verdicts
- ledger-S024.tsv:421 00bfd0f0 Menu → destroy_menu — **PASS**
- ledger-S014.tsv:276 00636530 CharGenMenu → destroy_char_gen_menu — **PASS**
- ledger-G016.tsv:87 00668bb0 MessageMenu → destroy_message_menu — **PASS**
- ledger-G016.tsv:186 006729a0 RepairMenu → destroy_repair_menu — **PASS**
- ledger-G016.tsv:205 006743d0 RepairServicesMenu → destroy_repair_services_menu — **PASS**
- ledger-S014.tsv:350 0063c090 CreditsMenu → destroy_credits_menu — **PASS**
- ledger-S014.tsv:382 0063e350 DialogMenu → destroy_dialog_menu — **PASS**

## TEST-PIN GATE — SATISFIED
- Menu base: full-path order test pins tile release, registry store (index 29), +0x3c clear, deleting call, list walk order, double teardown, lookup×2 and OR-word == 8 in observable state. Boundary pins: id 1000 (neither store), 1030 (both), 1060 with size 61 (flag clears, index 59 stored — last in-range), 1061 with size 60 (neither — unsigned diff 60 > 59 and signed 60 !< 60). Manager-active and query-fail branches pinned. ✓
- Dialog resource gate: dedicated test dialog_menu_gate_reads_global_object_not_this_menu pins gate following the GLOBAL object's +0x12c in both directions (global 0 + this non-null → no destroy; global 1 → this resource destroyed), plus gate-open order (resource → controller → listbox) and gate-closed resource retention. ✓
- Small menus: global clears/sets pinned non-no-op (pre-filled globals), Repair ungated fade release pinned with NULL fade control, Credits zero/non-zero count and null tile/member branches pinned, Message pending source both ways pinned. ✓
- Claimed impossibility JUDGED ACCEPTABLE: between the +0x3c store (bfd181) and the slot reload (bfd184) no body instruction writes [this+4] (the store targets the referenced object, not the slot), so the second null state is unreachable from any state the body itself can produce. The port models the reload+re-test exactly and the reachable non-null branch is pinned; this satisfies the gate under the unreachable-branch standard.

## Ledger state
All 7 rows re-checked in audit/chunks: field 5 == 関数がない未実装 for every row (not flipped, per brief). Ready for coordinator flip on this PASS.

## Notes
- Placement deviation (impl in fo3_gamebryo_core, SPEC said fo3_ui): consistent with sibling dtor slices and with the brief's test gate (579→601 in fo3_gamebryo_core); not a defect.
- Execution-risk rule: no flagged tool results in this lane.
