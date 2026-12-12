# S2-RA-NISTREAM-PEND — VM independent element re-audit of NISTREAM pending rows (READ-ONLY) — DONE

Lane: S2-RA-NISTREAM-PEND (VM only, read-only; no commits, no ledger edits, no builds/tests run).
Binary arbitrated firsthand: ~/workspace/openfallout3/playercam-work/Fallout3.exe,
MD5 cca1519163124089e768cfe336c416a5 (verified), disassembled with capstone 5.0.7 (this lane).
Port evidence: (a) w13 @ da8c8fe extraction (step2-scratch-ck-nistream-impl/src — stream.rs
line numbers identical in the landed tree), and (b) the CURRENT landed integrated tree on PC,
A:\Project\openfo3-int6 @ 0865b66 (INT-26), read-only via ssh-pc.sh `git grep` — i.e. every
blocker was re-checked against the tree as it stands now, not as it stood at da8c8fe.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-nistream-pend/ (capdis.py, capdis2.py, dis1.txt, gettex_callee.txt).

## Totals

**PROOF-READY 0 / STILL-UNPROVEN 2 / STILL-BLOCKED 5.** No row flips on this record.
Scope state re-verified: NISTREAM 67 of 74 flipped; the 7 pending rows are exactly the table below.

## The exact 7 pending rows (ledger-G069.tsv)

| # | Ledger line | VA | Row | Final verdict |
|---|---|---|---|---|
| 1 | 16 | 004abee0 | NiStream::GetTexture | STILL-UNPROVEN |
| 2 | 54 | 0082a110 | FUN_00a633b0 registry hook | STILL-UNPROVEN (blocked on missing SetTexture/cache) |
| 3 | 3 | 00402670 | deleting dtor, string-map owner | STILL-BLOCKED (blocker narrowed, see below) |
| 4 | 4 | 00403060 | deleting dtor, settings-collection-map owner | STILL-BLOCKED (blocker narrowed) |
| 5 | 452 | 00c68050 | RegisterThread | STILL-BLOCKED |
| 6 | 453 | 00c681b0 | RegisterThread caller | STILL-BLOCKED |
| 7 | 454 | 00c681c0 | bhkWorldCinfo ctor | STILL-BLOCKED |

## Row 1 — 004abee0 GetTexture — STILL-UNPROVEN (evidence strengthened, not discharged)

Binary, this lane: the wrapper @0x4abee0 is element-exact and tiny — load arg2 [esp+8] and
arg1 [esp+4], push arg2 then arg1, `call 0xb28530`, add esp,8, `ret 8`. The callee is NOT an
unlocatable extern: @0xb28530 is a concrete ~0xD3-byte body in the binary. Its proven elements:
null-check on arg1 → return; virtual call [arg1]->vtable+0xC → result object; if that result is
null or arg2 is null, go to the shared cleanup; loop over the result's array (u16 count at +0xA6,
pointer array at +0xA0): per entry, RTTI-style cast via 0x826590 with type argument 3 (this lane
disassembled 0x826590: index-bounded RTTI walk over [ecx+0x24]), keep the entry only when the
cast object's field +0x1C == 0x10, compare it against arg2, and on a match call the result
object's vtable+0xF0 with the loop index; after the loop, decrement the global counter at
0x1176174 and, when it reaches ≤0, run the deferred callback stored at 0x1176178 (guarded call
through import slot 0xd9b064, then vtable+4) and zero both globals.
What remains unproven, exactly: the semantic identity of the two arguments and of the
vtable+0xC / +0xF0 targets — arg1 is dereferenced as an object pointer, so the decomp trace's
"(textureName, texture)" reading cannot be mapped onto the binary argument order from the
evidence in hand, and no element of this body can be honestly equated to a name lookup.
Port side (current tree): `NifStream::get_texture` (stream.rs:1063) returns Option<String>
from an optional registry `texture_resolver`; int6 `git grep texture_resolver` returns only the
definition/default/read sites in stream.rs (676/688/1064) — no consumer in any crate ever
registers a resolver, so the port function returns None unconditionally, produces a name string
rather than a texture object, and contains none of the callee's elements. PASS is impossible
(every element must be proven); the row stays UNPROVEN, now with the callee's element list
recorded above for the lane that implements it.

## Row 2 — 0082a110 FUN_00a633b0 — STILL-UNPROVEN / STILL-BLOCKED

Binary, this lane: @0x82a110 = push 0; push object arg; `call 0x829410`; add esp,8; `ret 4` —
an unconditional concrete call, exactly as S2-RA-NISTREAM-FULL recorded. Callee
TextureFileEntrySetter::SetTexture @0x829410, disassembled by this lane: gate on global
0x108f068 (zero → return at 0x829498); spin-lock acquire on 0x108f080 via 0x409a80;
GetTextureSizeLevel (0x828f10) on the texture; cache bucket = array at 0x108f064 + level*0xB28;
FindOrInsert (0x828f80); store level as u16 at node+0xC; if node+4 (file entry) is null, use the
passed entry or FindEntryForTexture (0xab5ce0), then register via 0x828dd0 against 0x108f068;
decrement counter 0x108f084 and release the lock on zero. None of this exists in the port:
`process_object_with_hook` (stream.rs:758) does nothing unless a registry `object_hook` is set,
and int6 `git grep object_hook` returns only the definition/default/consumer sites (675/687/759)
— never assigned. No texture palette/cache exists in any crate (int6 grep texturepalette /
TextureFileEntry: zero hits), and the callee's own ledger row (ledger-G067 line 251, 00829410)
still stands 関数がない未実装. Blocker stands in full.

## Rows 3–4 — 00402670 / 00403060 deleting destructors — STILL-BLOCKED (blocker narrowed)

Shells re-disassembled by this lane, matching the ledger traces element-for-element:
00402670: call dtor body 0x402490; `testb $1` on the flags byte; if set, Deallocate(this)
through the memory manager at 0x1090a78 (callee 0x86ba60); return this. 00403060: identical
shape with dtor body 0x402b10. Binary RTTI owners (prior lanes' walks, uncontradicted):
NiTStringTemplateMap<NiTMap<const char*,Setting*>,Setting*> (vtable 0xdb399c) and
SettingCollectionMap<Setting> (vtable 0xdb39e0).
What changed since da8c8fe: the underlying Setting types HAVE landed in the integrated tree —
int6 crates/fo3_ui/src/setting_collection.rs defines `pub struct GameSetting` (line 44) and
`pub struct SettingCollection` (line 191), from the F3BLK-CA scope. That does NOT discharge the
blocker: the rows' owners are the two template MAP types, and int6 `git grep StringTemplateMap`
and `git grep SettingCollectionMap` both return ZERO hits; no settings-map type carries a
destroy_deleting (int6 destroy_deleting hits are only fo3_nif stream.rs:437/1237 and
fo3_render controller_manager.rs:1481). New supporting fact: both callee dtor bodies are
classified 現代化層 in their own home ledgers (00402490 in ledger-G346; 00402b10 in
ledger-S001 line 71) — whether these two shells should follow that classification is a
coordinator ledger decision, not this lane's. As implemented-function rows: STILL-BLOCKED,
blocker re-stated = the owner map types NiTStringTemplateMap<…Setting*> and
SettingCollectionMap<Setting> have no port counterpart in the current tree.

## Rows 5–6 — 00c68050 / 00c681b0 RegisterThread pair — STILL-BLOCKED

All three original blockers re-verified against current evidence:
(1) Category: Havok TaskManager thread registration = CPU-thread substrate, the RULES.md
modernization exception — unchanged.
(2) Missing callee bodies: in the current decomp tree, hkMemorySystem::InitializeThreadRouter
(nistream.cpp:7366) and PointerCallback::HandlePointer (line 7371) still appear ONLY as
declarations; the RegisterThread body (lines 7429/7431) calls both. This lane's strings scan of
Fallout3.exe: "bhkTaskletThread" = 0 hits, so the binary cannot supply the missing elements
(the 0x00c68xxx addresses are decomp-build addresses).
(3) No port home: int6 `git grep` for ThreadRouter / HandlePointer / hkMemorySystem /
RegisterThread — ZERO hits in every crate. 00c681b0's whole body is the single call
g_01267830.RegisterThread() on a global TaskManager instance that does not exist in the port;
it stops with 00c68050. Both blockers stand in full.

## Row 7 — 00c681c0 bhkWorldCinfo ctor — STILL-BLOCKED

Both missing-evidence items re-verified in the current tree:
(a) Runtime-initialised global: the +0x68 field is assigned from FNV_f_01267b38, a .bss float
with no file value; in the current decomp it appears only as `extern float DAT_01267b38`
(hkpworld.cpp:1307) used live at hkpworld.cpp:1422 (DAT_012677ac = DAT_011ac3a0 * DAT_01267b38).
No later lane record anywhere in the workspace assigns it a value (this lane's grep over all
STATUS files: no hit outside the NISTREAM lane records). Assigning +0x68 would be a guess.
(b) Missing base ctor: `FNV_bhkBaseCinfo();` is declared at nistream.cpp:7543 (struct at 7485)
and the derived ctor at 7553 delegates to it, but `FNV_bhkBaseCinfo::` has ZERO definition hits
in the whole current f3_decomp tree.
(c) Binary side: this lane's strings scan finds "bhkWorldCinfo" exactly once in Fallout3.exe
(the plain-struct type descriptor .?AUbhkWorldCinfo@@; no class descriptor, COL, or vtable), so
no original ctor address is locatable. Int6 tree: `git grep WorldCinfo` / `bhkWorld` — ZERO hits;
no bhkWorldCinfo type exists in the port. The previously recorded provable elements
(+0x29=0, +0x54=0x3DCCCCCD, +0x24=0x7F7FFFEE, +0x10 setr (0.0, 0xC2C43334, 0.0, 0.0), +0xD1=3,
+0xA7=0, +0x28=3) remain correct but do not discharge (a)/(b). Blocker stands.

## Flipped-row safety / naming

Read-only lane: no code, ledger, or status files other than this one were touched, so no
already-flipped row is affected. No decompiler identifiers are introduced by this record's
verdicts (VA/callee addresses are binary evidence, cited as such).

## Summary for the coordinator

0 of 7 discharge. Two genuine changes since the original stops: (i) GetTexture's callee is
binary-located and element-enumerated (0xb28530) — the row is implementable work now, not
missing evidence, but the port has no equivalent and the argument semantics still need the
vtable-slot identification before a PASS can ever be claimed; (ii) GameSetting/SettingCollection
landed in fo3_ui (int6), narrowing — not discharging — the 00402670/00403060 blocker to the two
owner map types, whose own destructor bodies are modernization-classified in their home ledgers
(a reclassification decision for the coordinator). Rows 00c68050/00c681b0/00c681c0 blockers stand
verbatim on current evidence.
