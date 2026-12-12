# S2-F4-M6-PREP — STATUS: COMPLETE (VM-only, no impl, no ledger edits)

Lane: S2-F4-M6-PREP. Completed 2026-12-06. Full spec:
[step2-scratch-f4-m6-prep/SPEC.md](sandbox://workspace/openfallout3/step2-scratch-f4-m6-prep/SPEC.md)
Disassembly evidence: `step2-scratch-f4-m6-prep/disasm/*_body.txt` (+ Projectile ctor).
Exe MD5 cca1519163124089e768cfe336c416a5 re-verified. No execution-risk flags encountered.

## Corrected M6 row census (all verified against the ledger files themselves)
The slice table's (line, VA, label) triples are CORRECT for all 6 rows (unlike M5):
- M6a (2): G020:20 00762d80 MiddleHighProcess; G019:23 00743580 HighProcess — both 関数がない未実装.
- M6b (3): G018:123 0070c9b0 Actor; S018:228 00729da0 Creature; G021:140 007cbe80 Projectile — all 関数がない未実装.
- M6c (1): S019:12 00781910 PlayerCharacter — 関数がない未実装.
RTTI class identity proven per body from its own reset tables (TD→COL→vtable walked in the exe).

## Projectile offset disposition — PINNED BY PROOF: +0x80 (R-3 closed, no carve-out)
Dtor: `lea ebp,[esi+0x80]` (0x7cc0c8) feeds the inline splice-drain (head {data@+0x80, next@+0x84},
entry resource @entry+0x1c → 0x9316f0); ebp is never reloaded, so the tail `6c8220(ecx=ebp)` before
the base call is the SECOND drain of the SAME +0x80 head — there is no second head.
Ctor 0x7c8280 zeroes [esi+0x80]/[esi+0x84] as an adjacent pair after the vtable stores.
Consumer 0x7c8650 tests [edi+0x84]==0 && [edi+0x80]==0 as list-empty. M6b is unblocked on this row.

## Biggest corrections to the existing model-prep records (details in SPEC §1)
- MiddleHigh base is 0x7637f0 (flipped MiddleLowProcess destroy), NOT 0x7617f0 — 0x7617f0 is a
  mid-body helper draining the head-pointer @+0x230. Model-prep D1 had it backwards.
- PlayerCharacter: first Destroy member is @+0x60 (not +0x48); size grows to ≥0x9b8 (not 0x988);
  there IS a final base call, 0x728140 = Character dtor; the tail phase adds ~10 teardowns the
  D6 record misses (@+0x9a8 array header, @+0x9a0/+0x8f4/+0x5f8 decrefs, @+0x78c NiTMap member,
  @+0x70c/+0x6c0 heads, 37-head vector-iterator pass, @+0x7b0 member).
- HighProcess: DetectList head-pointers drain in order +0x254,+0x260,+0x264,+0x258 with items
  PLAIN-FREED (not deleted); four embedded heads @+0x26c..+0x284 drain in the tail; healthBar
  @+0x378 is a checked decref after DetachChild. Size grows 0x44a → ≥0x45c.
- All 6 bodies have a real compiler member-destructor TAIL phase (descending SEH states) that
  impls must reproduce; several tail steps are a member's only teardown.
- No global counter decrement exists in any M6 body. 0x47fd30 is a list-owner release helper,
  not a plain DecRefCount. FUN_006c8220 head layout {data@+0, next@+4} re-verified.

## Coordinator ruling requests (SPEC §7)
- R-M6-1: confirm R-1(b)/R-2(b) precedent (keep u32 storage, raw-offset destroy access) for the
  itemised M6 scalar-vs-pointer overlaps.
- R-M6-2: ledger S018:186 (00728140, Character dtor — PlayerCharacter's base call) is classified
  現代化層 with an empty trace; binary shows a Creature-shaped game-object destructor. Judged
  MISCLASSIFIED under RULES.md's category-bound exception (bhk R4 precedent); request
  reclassification to 関数がない未実装. M6c is not blocked either way (base = hook).
- R-M6-3: ledger f6 trace repairs for G019:23, G021:140, S019:12, G020:20, G018:123 (listed in SPEC).

## Placement / tests (SPEC §5, per-slice sections)
M6a+M6b(Actor/Creature)+M6c → fo3_combat/ai_process.rs beside the existing states;
Projectile → fo3_gamebryo_core/mobile_object.rs beside flipped MobileObjectState::destroy.
No UB-carve-out rows in M6. Test estimates: M6a +13 (11..16), M6b +18 (15..22), M6c +11 (9..14).
