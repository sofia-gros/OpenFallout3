# S2-RA-N4F — Independent Re-audit (Tile, 5 dtors) — COMPLETE
Target: e52c7ab on port/s2-w104, parent b16892b. Verdict: ALL 5 PASS.

## Provenance/shape
- git diff b16892b..e52c7ab: ONLY tile_dtors.rs (+1455) + lib.rs (+1 `pub mod tile_dtors;`). 1456 ins.
- Blob hashes (LF-normalized hash-object of PC worktree copies) == git ls-tree e52c7ab:
  tile_dtors.rs ba7588607fb35252b85c886bea5cfebd45e69075; lib.rs 63944d69e45fb51d5dbdf2063d8a89fca464197a.
- Decompiler identifiers (FUN_/DAT_/param_/Cls_) in added code: 0 hits.
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (matches required).
- Own objdump disassembly of all 5 bodies in step2-scratch-ra-n4f/*.txt.
- Ledger: all 5 rows in audit/chunks/ledger-S024.tsv field5 == 関数がない未実装 (lines 236/301/307/401/432). Not flipped.
- Re-ran on PC: cargo test -p fo3_gamebryo_core tile_dtor = 24 passed/0 failed, 555 filtered (total 579 consistent with impl claim 579/0).

## C1–C4 arbitration (all CONFIRMED from own disassembly)
- C1 CONFIRMED: 0xbf10fa mov eax,[esi+0x2c]; 0xbf10fd and [esi+0x30],0xffffe7ff (~0x1800, bits 11+12); then call 0xaaace0. Port matches (load parent, &= !0x1800, detach).
- C2 CONFIRMED: 0xbf1162 eax=[edi+4] ([+0x14]); table store [+0x10]=0xdd8ff8; je 0xbf1185 skips call AND zero stores at +0x14/+0x1c/+0x18 (edi+4/+0xc/+8). Port matches, order data/0x1c/0x18.
- C3 CONFIRMED: 0xbfc20e push 0 precedes 2nd GetID (vtable+0x34); push eax; call 0xbfcc60; add esp,8 => bfcc60(second_id, 0). Port unregister(second_id,0).
- C4 CONFIRMED both parts: 0xbeb2ae eax=[esi+0x10] (THIS, not owner); eax=[eax+0x18]; call 0xbea8d0. And 0xbeb2cb je (extra==0) -> 0xbeb2eb skips [ebx+0x2c]=0 at 0xbeb2e4 => store inside extra!=0. Port matches (chain_head_0x10 of this; write_unaligned inside extra!=0).
- Structural: TileText 0xbf1a6f call 0xbf1040 and Tile3D 0xbfe18e call 0xbf1040 = tail-chain to Tile body CONFIRMED. TileMenu 0xbfc252 call 0x51e0b0, no bf1040 call = base hook CONFIRMED.

## Per-row
- 00bf1040 Tile destroy_tile PASS — full trace matches: vtable dd94ec, EnterCS 0x1179690, 61a560, bit13-clear->{887da0(0xeaa128), bef620}, bit10-set->66bcc0(0x1179678,&local), &=~0x400, 66bcc0(0x1179684) ungated, ret!=0&&bit11->sub [0x1179664],1, C1, aaace0(parent) ungated, LeaveCS, checked decref parent+0x2c (target+4, vtbl+4), free [+0x20] gated + zeros +0x20/word+0x26/word+0x24 ungated, C2 string step, bd12d0(this+4), no base.
- 00bf1a20 TileText destroy_tile_text PASS — vtable eaa254, bit13-clear->bef620, chain bf1040.
- 00bfe0e0 Tile3D destroy_tile_3d PASS — vtable eaa284, bit17-set->61a880([+0x48]), bit13-clear->bef620, free+zeros +0x48 then +0x40 (slot/word+0x4e/+0x4c; slot/+0x46/+0x44), chain bf1040.
- 00bfc1b0 TileMenu destroy_tile_menu PASS — vtable dd951c, menu!=0: GetID, (id-1001)<=0x3b unsigned -> byte[id+0x11793db]=0, 2nd GetID, C3, bfc570(menu,0,0) with reloaded this, menu!=0 recheck -> vtbl+0(menu,1); bit13-clear->bef620; base 51e0b0 (NOT Tile body).
- 00beb270 Tile::Extra destroy_tile_extra PASS — vtable ea9614, owner=[+0x0c]!=0: C4 resolve, [owner+0x28]=result, extra=[owner+0x2c]!=0 checked decref (target+4, vtbl+4) + C4 clear; [+0x0c]=0 ungated; tail 845a20.

## Blast radius (shared helpers)
- checked_ref_release used at Tile parent site and Extra extra site: both binary sites identical shape (null gate, InterlockedDecrement(p+4) via [0xd9b064], ==0 -> [vtbl+4](p), slot never written by helper) — helper correct at BOTH sites.
- destroy_tile chained by TileText/Tile3D: binary direct call bf1040(ecx=this); port passes base at offset 0 with same hooks/counter — verified at both sites incl. double-unlink and vtable overwrite (text test observes TILE_TEXT word at own unlink, TILE word at chained unlink). TileMenu correctly does NOT use it.

## Test-pin gate: PASS (24 tests = claimed +24; 555 base + 24 = 579)
Every conditional pinned in non-no-op state: counter-gate combos (nz+bit11->41->40 & flags 0 incl. C1 bits; zero+bit11->kept; nz+bit11-clear->kept), C2 null path leaves +0x18/+0x1c = 7/8 while table word still stored, detach:0 on null parent, decref count1->deleting / count2->no-deleting at both helper sites, buffer/string free gates with ungated word clears on null, Tile3D bit17/bit13 and order release<unlink<free, TileMenu boundaries 1000 (no clear)/1001 (clear at [1001], not at second id)/1060 (clear)/1061 (no clear, retirement still runs), second-GetID value 1042 used for unregister (distinct scripted ids), reset (menu,0,0), scalar-delete flag 1, Extra resolve-arg provenance (arg 0x11000 from THIS's chain head; owner block carries no chain head so owner-load would fail), result stored owner+0x28, owner+0x2c cleared on both decref outcomes (extra count 1->deleting, 3->surviving).
- One inherent non-pin (not a failure): the C4 store's skip on extra==0 is unobservable by construction (slot already holds 0, the loaded value); gate placement is proven by disassembly (je skips the store) and the store itself is pinned non-no-op for extra!=0 on both decref outcomes.
