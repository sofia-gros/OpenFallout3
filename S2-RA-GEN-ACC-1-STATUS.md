# S2-RA-GEN-ACC-1 — Independent Element Re-Audit

Scope: Re-audit of S2-GEN-ACC-1-IMPL (commit 853c0cb1037da0acf33d1911a1b2aeb04d557742, branch port/s2-w31)
- 2 implemented accessor rows (ledger-S001 line 165 VA 0x00405e30 ENIT 0x54494e45; line 204 VA 0x00408d80 SPIT 0x54495053)
- 48 exclusions (EXCL-CLASS / EXCL-NAME) — verify decisions
- Flagged conflict: ledger-S016 line 320 VA 0x006d4180 (returns 0x15)
- Tests + naming grep

Stage: COMPLETE — verdicts below

## VERDICT
- Implemented row ledger-S001 line 165 (VA 0x00405e30, ENIT): **PASS**
- Implemented row ledger-S001 line 204 (VA 0x00408d80, SPIT): **PASS**
- Exclusion audit: **all 48 exclusions upheld, 0 wrongly excluded**
- Flagged conflict S016:320 (VA 0x006d4180): **binary side is right** — repair-pass item (below)

## 1. Implemented rows — element evidence
Committed files fetched via git show over ssh-pc from commit 853c0cb1037da0acf33d1911a1b2aeb04d557742 (branch port/s2-w31). Identity: git blob SHA-1 chunk_ids.rs = f40698e24b85f8b95fa326314b7b839c7bc097a1, lib.rs post-image = 354acb7d8bd1ce457a190e4a2b665b8e53559df9 (both match the commit's own index lines); `git diff-tree` lists exactly 2 files (crates/fo3_esm/src/chunk_ids.rs new, crates/fo3_esm/src/lib.rs +1 line `pub mod chunk_ids;`) — the whole diff, nothing else.
- 0x00405e30: own capstone sweep of the VM exe copy (MD5 cca1519163124089e768cfe336c416a5 ✓) gives bytes B8 45 4E 49 54 C3 = `mov eax,0x54494e45; ret` exactly, followed by CC padding. Port: `pub fn enit_chunk_id() -> u32 { 0x5449_4E45 }` — constant equal, free function (no args, no self), matching ledger SIG `unsigned int __cdecl FUN_00405e30()` and decomp def f3blk_00400000_o2.cpp:714.
- 0x00408d80: bytes B8 53 50 49 54 C3 = `mov eax,0x54495053; ret`. Port: `pub fn spit_chunk_id() -> u32 { 0x5449_5053 }` — same shape, decomp def at f3blk_00400000_o2.cpp:720.
- Name grounding (found by me, not from the lane): f3_decomp/include/layout_support.h:1251-1252, inside the CHUNK_ID_* enum: `CHUNK_ID_SPIT_ID = 1414090835` (= 0x54495053) and `CHUNK_ID_ENIT_ID = 1414090309` (= 0x54494E45); identical definitions in src/fallout_shared/tesscriptfunctions_layout_support.h:1185-1186 and many other decomp headers. The names enit/spit are grounded in the canon headers.

## 2. Exclusion audit (48 rows)
Method: scripted sweep (audit4.py) of ALL 48 VAs through f3_decomp/build/units.json — the defining unit's bound symbol for every VA — plus all cross-unit symbol-map ref-binds; full manual checks on 16 rows; named-tree (non-staging) source greps for every contested VA/identifier.
- EXCL-CLASS (35): every defining symbol carries a stand-in owner exactly as the lane recorded (S_004017d0, FUN_004018a0_Owner, S_00405e40, NativeFlagOwner ×3, Cls_004ae3b0/…e510/…e540/…e570/…e5a0, AddrBc, Stub004bafc0, Cls_004bafe0/…b000/…b020, FloatValueOwner, IntAt80, Stub004bc700, StandIn, WorldSpace1313/1314, S_00501200, Obj6a8d60, Owner6ce2b0, S_006e04b0, Owner006f7f20, O_007e1280/…b080/…b090, Obj_7f1400, S ×4). Ledger traces name the same stand-ins.
- Contested ref-binds (checked in full, exclusion still upheld): some *other staging units* bind a few VAs under real-sounding class names, but the binds are mutually inconsistent per unit and never appear in the named tree:
  - S007:32 (0x00501200): bound as Node:: in one unit and TESWorldSpace:: in another (different return types Node* vs TESWorldSpace*). No non-staging source references the VA or FUN_00501200; landed port tree has no TESWorldSpace struct.
  - G022:125/126 (0x007eb080/90): bound variously as DialoguePackage::, InteractionPackage::, Package479::, Package::, Obj38:: with return types Actor*/InteractionActor*/Arg8ee*/void*. No named-tree reference; no landed DialoguePackage.
  - G022:221 (0x007f1400): one bind as SpectatorPackage::; spectatorpackage.cpp in the named tree never references this VA/FUN name; no landed SpectatorPackage.
  - S004:579/580 (0x004bc700/10): binds as Context/Item2460/Item/Weapon77/Weapon and AmmoForm75/Weapon — inconsistent.
  - S007:19/20 (0x005010d0/e0): binds as LandValue/Value4ce320/Value5d0/Value and Cell/ReferenceValue/Source4d53/Source — inconsistent stand-ins.
  Per-unit caller-side renames that disagree with each other do not ground a class identity; the defining unit (authoritative home) is a stand-in in every case. No real named class exists for any EXCL-CLASS row in decomp headers, named-tree source, or the landed tree.
- EXCL-NAME (13): every defining symbol is a bare FUN_ free function (S004:537 _FUN_004ba420 plain-C; others ?FUN_…@@YAHXZ/YADXZ/YGMHHH@Z/YGFH@Z/YGMHMH@Z). No descriptive decomp symbol, no header constant, no landed precedent for any: the constants (0x400, 901, 905, 0xc0, 3, 0x20-ret4, 2, 0x387, 0x388), the fld1 stdcall (S015:520) and the stack-arg return (S017:364 — whose ref-binds as Actor/PChar/PlayerLike methods are the same mutually-inconsistent caller fiction as §3) have no callers or only inconsistent binds in the decomp source. G022:265's global is only `extern int DAT_00f71430` (f3blk_007e0000_o2.cpp:3980) — address-labelled only. Exclusions upheld.

## 3. Flagged conflict — ledger-S016 line 320, VA 0x006d4180 (REPAIR-PASS ITEM)
Binary (own sweep): B8 15 00 00 00 C3 = `mov eax,0x15; ret` — plain ret (no ret-imm), no ecx/this read, no stack args: a free __cdecl function returning 21. All 8 direct E8 call sites (0x6ce93e, 0x6cea68, 0x6cece3, 0x6d7381, 0x6d756c, 0x6d7f1b, 0x6e0ca7, 0x6e0d97) verified aligned against function_index.json boundaries (audit2.py); callers pass the result onward as a plain value (e.g. pushed as an argument to FUN_006e13b0). Several callers do load ecx from [0x10799fc] before the call — that is what produced the decomp's method fiction — but the callee ignores ecx entirely.
Decomp side: the *defining* unit itself binds it free — `?FUN_006d4180@f3m_006d4180@@YAHXZ`, defined f3blk_006c0000_o2.cpp:2458 as `int FUN_006d4180(){ return 0x15; }` — agreeing with the binary and with the ledger's own SIG/symbol. The "SaveGameManager method" treatment exists only in caller units, and inconsistently: SaveGameManager:: (char thiscall), SLSaveManager:: (unsigned int thiscall), Manager:: (int thiscall), F4F20Counter:: (int thiscall), and BGSSaveLoadManagerVersion::GetVersion (unsigned char thiscall) — five incompatible identities for one address.
**Ruling: the binary (and the ledger row itself) is right; the decomp caller context is wrong.** The lane's EXCL-NAME outcome was correct (it must not be implemented as a SaveGameManager method). Repair-pass item: the slice record / any downstream use of the decomp caller cast `((SaveGameManager*)DAT_010799fc)->FUN_006d4180()` (f3blk_006c0000_o2.cpp:13112, 13140) should be corrected to the free-function identity; the function is implementable in future as a free constant function returning 0x15 once a grounded descriptive name exists (the GetVersion bind hints at semantics but is one of five conflicting binds, so it does not ground a name today).

## 4. Tests + naming
- Committed tests assert enit_chunk_id() == 0x5449_4E45 and .to_le_bytes() == "ENIT"; spit_chunk_id() == 0x5449_5053 and == "SPIT". Both expected values equal the exe immediates I read from the binary (0x54494e45 / 0x54495053), not echoes of anything else.
- Naming grep over both committed files (scripted, on git object content): no FUN_, DAT_, Cls_, GlobalObjectO2, and no canon VA literals (0x00405e30 / 0x00408d80) in code, comments, or tests. Clean.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-acc-1/ (audit1.py binary bodies + call sites, audit2.py call-site alignment, audit4.py units.json exclusion sweep, committed_files.txt).

## Evidence so far
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓
- Commit identity: git blob SHA-1 chunk_ids.rs f40698e24b85f8b95fa326314b7b839c7bc097a1, lib.rs (post) 354acb7d8bd1ce457a190e4a2b665b8e53559df9 — match git show index lines; diff-tree = exactly the 2 claimed files.
- Binary bodies (own capstone sweep, audit1.py): 0x00405e30 = B8 45 4E 49 54 C3 (mov eax,0x54494e45; ret); 0x00408d80 = B8 53 50 49 54 C3 (mov eax,0x54495053; ret); 0x006d4180 = B8 15 00 00 00 C3 (mov eax,0x15; ret). All plain ret, no ecx/this use.
- Name grounding (found independently): f3_decomp/include/layout_support.h:1251-1252 defines CHUNK_ID_SPIT_ID = 1414090835 (=0x54495053) and CHUNK_ID_ENIT_ID = 1414090309 (=0x54494E45) inside the CHUNK_ID_* enum; same definitions in src/fallout_shared/tesscriptfunctions_layout_support.h:1185-1186 and many other decomp headers. Decomp staging defs f3blk_00400000_o2.cpp:713-724: `unsigned int __cdecl FUN_00405e30(){ return 0x54494e45; }` and FUN_00408d80 likewise — free __cdecl, matching units.json symbols ?FUN_00405e30@@YAIXZ / ?FUN_00408d80@@YAIXZ and ledger SIGs.
Read-only audit. No code changes, no ledger edits.
