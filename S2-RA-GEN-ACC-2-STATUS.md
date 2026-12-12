# S2-RA-GEN-ACC-2 — Independent element re-audit of S2-GEN-ACC-2-IMPL

Scope: 50 accessor rows, ledger-S018, f3blk_00720000 first half.
Subject: commit 9c12fe2 on branch port/s2-w31 (PC worktree A:\Project\openfo3-s2-w31), parent 853c0cb.
Mode: READ-ONLY. No code changes, no ledger edits. Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-acc-2/

## VERDICT: PASS 50 / FAIL 0
All 50 rows proven element-by-element from my own sweep of the binary. The 2 folded
MiddleHighProcess rows (0x0073b340, 0x0073b3a0) are judged PROVEN (reasoning in §4a).
Layout/disjointness: ACC-2 field sets are offset-disjoint from ACC-3's in both shared
structs (HighProcessState, MiddleHighProcessState) — integration union is safe.

## Stages
- [x] Stage 0: exe MD5 verified = cca1519163124089e768cfe336c416a5 ✓; ledger/classid/IMPL files present
- [x] Stage 1: identity + diff scope
- [x] Stage 2: own capstone sweep of all 50 bodies
- [x] Stage 3: global row 0x00727070 pointee
- [x] Stage 4: identities + 3 PROBABLE re-confirmations
- [x] Stage 5: layout simulation + ACC-3 disjointness
- [x] Stage 6: test constants recomputed
- [x] Stage 7: naming grep; verdict

## §1 Identity / diff scope (git over ssh-pc.sh, PC worktree A:\Project\openfo3-s2-w31)
- git log: 9c12fe2 parent 853c0cb ✓ (subject matches the lane claim).
- git diff-tree 9c12fe2: exactly 2 files — A crates/fo3_combat/src/ai_process.rs (+582),
  M crates/fo3_combat/src/lib.rs (+1, −0). Total 583 insertions ✓ lane claim.
- Blob SHA-1 of fetched content == PC commit blobs (raw bytes, LF, no CRLF):
  ai_process.rs 92740745a28526bef058620562c7ae259ee459ba ✓ (SHA-256 b2fddf7d45b6584dfe8bd57a6345e7b4eba5baed06c05b04075834b629a97cdf)
  lib.rs 3b1d54c151705fdfaf42f495d70e5557cb51b937 ✓ (SHA-256 681988930d2d6fcd995df92ede8aa2563039809080fcdda64b5cb5a8c616b716)
- lib.rs diff vs parent 853c0cb = exactly one added line: `pub mod ai_process;` (line 45) ✓.

## §2 Own sweep (sweep_ra.py / sweep_out.txt — capstone 5.0.7, my own script)
All 50 bodies disassembled from the exe bytes; every body's skeleton/disp/width/ret
equals the port accessor (getter table mechanically compared in layout_out.txt):
- 0x00721a50 fld1; ret 8 · 0x00727070 fld [0xdb7260]; ret 8 · 0x007271a0 mov eax,0x101; ret 0x18
  · 0x007271c0 fldz; ret 0xc — port const methods carry arg counts 2/2/6/3 = ret-imm/4 ✓
- 0x0072a410: bytes 66 b8 05 00 / c2 04 00 = mov ax,5; ret 4 → port u16=5, 1 arg ✓
- REFINEMENT 1 VERIFIED: 0x0072b240 = 0f bf = movsx eax, WORD [ecx+0x2e4] → port field i16,
  getter `as i32` ✓ (a plain mov would be a different element; the lane is right)
- REFINEMENT 2 VERIFIED: 0x0073b1b0 = 0f be = movsx eax, BYTE [ecx+0x13c] → port field i8,
  getter `as i32` ✓
- All other rows: mov al (byte) / mov eax (dword) / fld dword at exactly the port's offsets;
  all plain `ret` (c3) except the 5 const rows above. Return channels: al/eax/x87 stack ✓.
- Signedness from ledger SIG (each of the 50 ledger lines read; VA + canon file
  f3blk_00720000_o2.cpp + verdict 関数がない未実装 all match): byte rows u8 except
  0x00729ae0 SIG char → port i8 ✓ and 0x0073b340 SIG char → port i8 ✓; dword rows i32
  except 0x0073b230 SIG unsigned int → port u32 ✓.

## §3 Global row 0x00727070
My sweep: fld dword ptr [0x00db7260]; ret 8. Dword at 0xdb7260 read from the exe myself
= 0xff7fffff = −f32::MAX bits (recomputed: struct pack of −f32::MAX = 0xff7fffff) ✓.
Port: f32::from_bits(0xff7f_ffff) ✓. (Ledger trace's function-style rendering = known D2 artefact.)

## §4 Identities (classid.tsv: 47 IDENTIFIED match the port classes; 3 PROBABLE re-run by me)
### 4a. 0x0073b340 / 0x0073b3a0 — JUDGED PROVEN as MiddleHighProcess for the S018 rows
My own whole-exe dword scan finds exactly 3 vtable occurrences of each VA:
- BSFaceGenAnimationData vtable 0xdfb61c (COL at −4 resolves to .?AVBSFaceGenAnimationData@@
  by my own RTTI read): slots 50/51, neighbours in the 0x586310–0x588090 region ✓ lane claim.
- MiddleHighProcess vtable 0xe1685c (COL resolves to .?AVMiddleHighProcess@@): 0x73b340 at
  slot 420, 0x73b3a0 at slot 285; neighbours are the process getter cluster (slot 419 =
  0x73b330, 421 = 0x73afa0, 422 = 0x73afb0; slots 282–284 = 0x73b360/0x73b380/0x73b390) ✓.
- HighProcess vtable 0xe15224 (COL .?AVHighProcess@@): both VAs at the SAME slots 285/420 —
  the expected inheritance repetition of the MHP virtuals in the derived class.
Plus: MHP vtable slot 381 = 0x73b320, the IDENTIFIED-MHP +0x18d sibling — the
+0x18b/+0x18c/+0x18d flag cluster sits together in the MHP vtable.
Judgement: the BSFaceGen occurrence is a genuine identical-body (ICF) fold — the same code
address also serves BSFaceGenAnimationData slots 50/51. But a fold does not make the MHP
assignment ambiguous for these rows: MHP membership is proven directly by the COL-named
MHP vtable (the same M1 evidence that IDENTIFIED the other rows), it is corroborated by
the HighProcess derived vtable repeating both at identical slot indices, by the +0x18d
cluster sibling, and the S018 canon file is the AI-process file. The BSFaceGen membership
is a separate fact about a different subsystem's rows, not evidence against MHP. PROVEN.
### 4b. 0x0072a410 — CONFIRMED (PlayerTailData placement correct)
My own E8-scan of .text: exactly ONE call site, 0x770c05. Caller prologue at 0x770a10:
`mov edi, ecx` (this). Immediately before the call: `push esi` (one stack arg, matching
ret 4), `lea ecx, [edi + 0x7b0]`, `call 0x72a410` — callee this = member subobject at
+0x7B0 of the caller object, return folded into word-size arithmetic (add bx, ax).
Caller 0x770a10 sits in COL-verified .?AVPlayerCharacter@@ vtables (multiple
base-subobject vtables around 0xe18114). So: PlayerCharacter this → +0x7B0 member
subobject as callee this, 1-arg stdcall, u16 constant 5 — the port's method on a
standalone PlayerTailData struct reproduces exactly this. CONFIRMED.

## §5 Layout (layout_check.py — repr(C) simulation from the committed source)
- Every ACC-2 field lands exactly at its exe-proven displacement (45/45 fields OK),
  incl. signed types: HighProcessState field_0x2e4: i16, MHP field_0x13c: i8,
  Creature field_0x1a0: i8, MHP field_0x18b: i8, MHP field_0x16c: u32.
- All offset_of! assertions in the tests match the simulation (0 mismatches);
  all size_of assertions match: CharacterState 0x1b0, LowProcessState 0xb0,
  MiddleHighProcessState 0x23c, HighProcessState 0x3ac.
- DISJOINTNESS vs ACC-3 (commit 40a3662 on port/s2-w32, blob 1ad0095c… verified by SHA-1):
  HighProcessState — ACC-2 {0x2e4,0x2e8,0x3a4,0x3a8} vs ACC-3 45 fields: NO overlap.
  MiddleHighProcessState — ACC-2 34 fields vs ACC-3 {0x138,0x144,0x218,0x21c,0x220,0x23c,
  0x240,0x244,0x248,0x24c,0x250}: NO overlap. Lane claim CONFIRMED; union merge is safe.

## §6 Tests (contents audited against the exe; not re-run — read-only lane)
- 0xDEADBEEF as i32 recomputed = −559038737 = test's field_0x1c0 value ✓
- 0xFEEDFACE as i32 recomputed = −17958194 = test's field_0x58 value ✓
- field_0x16c u32 test value 3_735_928_559 = 0xDEADBEEF ✓; float bit patterns
  1.5→0x3fc00000, −2.5→0xc0200000, −f32::MAX→0xff7fffff all recompute ✓.
- 9 #[test] fns in the file (lane prose says "8 tests" in one line, "9 passed" in another —
  prose inconsistency only; the committed file has 9 and their expectations are exe-derived).

## §7 Naming / scope grep
- ai_process.rs + the added lib.rs line: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon VAs
  (0x0072…/0x0073…/0xdb7260 absent) — CLEAN. (Pre-existing FUN_ mentions elsewhere in
  lib.rs are parent content, untouched by this commit — outside its diff scope.)

## Per-row verdicts
PASS (50): ledger lines 22, 146, 155, 157, 188, 190, 191, 220, 250, 270, 276, 277, 341,
343, 440, 442, 451, 453, 454, 457, 459, 460, 461, 463, 464, 465, 468, 471, 472, 475, 477,
480, 482, 483, 485, 486, 488, 490, 493, 495, 498, 500, 505, 506, 508, 509, 512, 514, 515, 520.
FAIL (0). Folded rows 500 (0x0073b340) and 505 (0x0073b3a0): PROVEN as MiddleHighProcess (§4a).
