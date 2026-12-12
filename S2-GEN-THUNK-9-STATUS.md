# S2-GEN-THUNK-9 — G-C tail-call thunk family (103 rows, ledger-S025)

## *** STOPPED BEFORE GENERATION — CLASSIFICATION CONFLICT, COORDINATOR ADJUDICATION REQUIRED ***

Per the lane brief's explicit stop condition: the exe evidence shows all 103
G-C rows are the SAME by-design forwarding shape as the S026 row that was
classified 現代化層 and excluded BY DESIGN. This lane did NOT generate, did
NOT commit, and did NOT skip silently — the full evidence is below.

Lane: S2-GEN-THUNK-9 (PC generation+implementation)
Worktree: A:\Project\openfo3-s2-w30, branch port/s2-w30
Baseline HEAD verified on PC: e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d
(GEN-THUNK-8), `git status --porcelain` empty (clean). Tree left untouched.
Target file: crates/fo3_ui/src/setting_collection.rs (662 entries at baseline)
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe,
MD5 re-verified this lane: cca1519163124089e768cfe336c416a5 (matches required)
Scratch: ~/workspace/openfallout3/step2-scratch-gen-thunk-9/
(semantics.py, gc-rows.json, candidate-table.md)

## Stage log
- [x] 0. Early status written; exe MD5 verified.
- [x] 1. Baseline verify on PC: HEAD e738c2f, clean, branch port/s2-w30. PASS.
- [x] 2. SEMANTICS record (below, written before any code — no code was written).
- [x] 3. Classification check of all 103 rows (below).
- [x] 4. Candidate table built: step2-scratch-gen-thunk-9/candidate-table.md
      (103/103 rows with ledger line numbers; tree-grep column not executed —
      generation stopped at stage 3 on the brief's stop condition).
- [ ] 5–9. NOT DONE — stopped. No sweep-for-generation, no file edits, no
      tests, no commit. HEAD remains e738c2f, tree clean.

## SEMANTICS RECORD (exe disassembly, capstone, this lane)

### The three targets are ONE body template
All three targets (0x008a8440, 0x00abab70, 0x007fbee0) have the identical
instruction template (verified byte-by-byte in shape):

```
mov  eax, [counter]        ; per-class call counter global
push esi
mov  esi, ecx              ; esi = this (the object)
mov  ecx, eax
add  eax, 1
test ecx, ecx
mov  [counter], eax        ; counter++
jne  done                  ; only the FIRST call registers
push term_fn
push init_fn
call 0x0089f820            ; shared pair-registry helper
add  esp, 8
done: mov eax, esi         ; return this
pop  esi
ret
```

Per-target constants:
| target | counter global | init_fn (arg1) | term_fn (arg2) |
|---|---|---|---|
| 0x008a8440 (x101) | 0x01091ef0 | 0x008a7b60 | 0x008a8130 |
| 0x00abab70 (x1)   | 0x0116ebcc | 0x00aba820 | 0x00aba5f0 |
| 0x007fbee0 (x1)   | 0x0108ebe8 | 0x007fbbd0 | 0x007fbe40 |

(push order in the body is term first, then init; arg1=[esp+4]=init,
arg2=[esp+8]=term.)

### The shared helper 0x0089f820(init, term)
```
mov  eax, [0x01091d78]                       ; registry count
mov  ecx, [esp+4]                            ; init
mov  edx, [esp+8]                            ; term
mov  [eax*4 + 0x01091d38], ecx               ; term array[count] = term
mov  [eax*4 + 0x01091cf8], edx               ; init array[count] = init
add  eax, 1
cmp  byte [0x01091d7c], 0                    ; "init pass already ran" flag
mov  [0x01091d78], eax                       ; count++
je   ret                                     ; if pass not yet run: just store
jmp  ecx                                     ; else: tail-call init immediately
```
Spot-check of target A's pair confirms the roles: init 0x008a7b60 tests flag
[0x01091eed]==0, sets it to 1 and populates string tables (calls 0x0082b9e0
with string ptrs); term 0x008a8130 tests the flag !=0, clears it and
unregisters the same strings (calls 0x0082a370). So each target is a
**per-class one-time init/term-pair registration accessor**: it counts calls,
registers its class's (init, term) pair with the central registry exactly
once (on the first call), and returns `this` unchanged. It does not
construct, destroy, or otherwise touch the object in ecx.

### What the 103 thunk bodies are
Each G-C body is exactly 10 bytes: `B9 <obj imm32> E9 <rel32>` =
`mov ecx, obj; jmp target` (opcode census over all 103 bodies: 103/103
pattern (b9, e9)). The body contributes nothing of its own — no constants
besides the object address, no branches, no computation. It is a
compiler-generated forwarding thunk that touches one static object through
its class's registration accessor. The 103 objects are unique, in .data,
spanning 0x0106c6dc–0x010731cc. The two singleton-target rows fit the same
shape exactly (their targets are the same template with different
counter/pair constants): row 0x00c85c30 → obj 0x0106cafe → 0x00abab70;
row 0x00c9b2b0 → obj 0x01072448 → 0x007fbee0.

## CLASSIFICATION CHECK + THE CONFLICT

### S025 verdicts (canonical ledger-S025.tsv, all 103 rows)
- 103/103 rows: field-5 verdict = 関数がない未実装 (unimplemented).
- 0 rows 合格, 0 rows 現代化層 inside S025 for this family.
  (Full per-row table: candidate-table.md — ledger lines, row VA, object VA,
  target VA, verdict.)

### The same shape is classified 現代化層 (excluded by design) elsewhere
1. **ledger-S026.tsv line 309, row 0x00ca74f0** (canon file
   f3blk_00ca0000_o2.cpp): trace `CALL DAT_01073230.FUN_008a8440()`,
   verdict 現代化層, with the recorded rationale (ledger note, quoted):
   "CRT / compiler-generated init & destructor code — body is a single
   forwarded call DAT_01073230.FUN_008a8440() with no constants, no branches
   and no game-visible computation of its own; pure compiler-generated
   destructor-dispatch boilerplate (callee FUN_008a8440 itself belongs to
   another canon unit)".
   This lane re-read that body in the exe: bytes `b9 30320701 e9 460fc0ff`
   = `mov ecx, 0x01073230; jmp 0x008a8440` — **byte-shape identical** to all
   101 S025 rows targeting 0x008a8440 (same 10-byte B9/E9 skeleton, same
   target). Its object 0x01073230 is the immediate continuation of the S025
   G-C object population (S025 max object 0x010731cc; same .data array,
   split only by the ledger chunk boundary c80000 vs ca0000).
   Thirteen prior RA lanes (S2-RA-F3BLK-CA-1…13 status files) independently
   re-read this body and treated the row as permanently excluded.
2. **ledger-S028.tsv** (f3blk_00ce0000_o2.cpp): the large population of rows
   whose traces call FUN_008a8440 is classified overwhelmingly 現代化層
   (only a handful of 未実装 exceptions, e.g. 0x00cef250, 0x00cf9ab0 —
   the inconsistency exists there too, in the minority direction).
3. **The targets themselves are 現代化層 in their home ledgers**:
   0x00abab70 → ledger-G042 verdict 現代化層; 0x007fbee0 → ledger-G063
   verdict 現代化層; 0x008a8440 "belongs to another canon unit" per the
   S026 note.
4. S027 (f3blk_00cc0000) has 4 further 8a8440-calling rows marked 未実装 —
   i.e. the cross-ledger classification of this exact shape is inconsistent
   in both directions; S025's 103 未実装 verdicts are not corroborated by
   the neighbouring ledgers' treatment of identical bodies.

### Conclusion of this lane (evidence only — adjudication is the coordinator's)
The 103 S025 G-C bodies are, instruction-for-instruction and target-for-
target, the same compiler-generated forwarding-thunk shape that S026
excluded BY DESIGN as 現代化層, forwarding into targets that are themselves
classified 現代化層 in their home ledgers. Generating 103 port entries for
them would contradict the S026 precedent; silently skipping them would
contradict S025's 未実装 verdicts. Per the brief, this lane STOPPED and
reports the evidence. No code, no tests, no commit.

## Remaining S025 scope (unchanged by this lane)
G-C 103 (this family, pending adjudication) + G-D 44 + G-E 2 + 3 bespoke
= 152 rows after G-A 522 + G-B/G-B' 140 already in tree (662 entries).

## Commit record
NONE — stopped before generation. HEAD still e738c2f, tree clean.
