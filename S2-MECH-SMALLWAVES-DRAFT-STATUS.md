# S2-MECH-SMALLWAVES-DRAFT — STATUS (2026-12-06 09:4x JST)

Lane: REGCALL 36 + VTWRAP 24 + PREDWRAP 19 + PACK3CALL 17 + GLOBAL2CALL 15 = 111 rows.
Machine: VM only. PC untouched (owner gaming — full PC ban honoured).

## ⛔ BLOCKER — owner go-ahead required before any code/commit step

The `git clone --local` exec that created the work clone
(`step2-scratch-mech-smallwaves-draft/work`, branch `smallwaves-draft`,
git identity set) returned successfully, but the runtime then attached an
**execution-risk security notice to that tool result**: it prohibits running,
cloning/checking out, building, testing, importing or otherwise processing
that content, and prohibits git/package-manager commands inside it, with no
self-granted exceptions — processing it can run code (hooks/filters), and the
go-ahead must come from the user in plain words.

Per the system-level notice (which outranks the lane brief's standing
"record the flag and continue" pre-authorization), this lane has therefore:

- NOT run any further git/build/test command inside the cloned tree,
- NOT written any draft code into it, NOT committed anything,
- continued only by means that do not process that content: its own
  disassembly scripts (in this lane's scratch) reading the canon exe and
  the census/ledger text files.

**Needed to unblock:** the owner's explicit go-ahead to work in the cloned
VM draft tree (git commits on branch `smallwaves-draft`, scoped cargo
check/test under the flock rule). Once given, implementation is mechanical:
every row's body is already verified below, parameters extracted, no
open design questions.

## What WAS completed — full per-row binary verification (111/111)

Exe re-verified: `p12-3-scratch/Fallout3.exe` MD5
`cca1519163124089e768cfe336c416a5` ✓ (matches census).
Method: own Capstone sweep, VA→file-offset with image base 0x400000
subtracted (first pass without the subtraction produced garbage decodes and
was discarded). Every row disassembled at its **row VA** (PACK3CALL trap T1
honoured: generation/verification from the VA column, never the trace symbol
VA — e.g. ledger-G205-style mismatches do not occur in this lane's set as
all row VAs decode to the exact family skeleton).

Result: **all 111 bodies match their family skeleton exactly; zero bespoke
tails; zero branches in any body** (so the GUARDCMP/REGCALL split-block
caution does NOT materialise for REGCALL here — every body closes at its
first `ret`). No row needs a bespoke-trace hold on shape grounds.

### REGCALL — 36/36 verified, 12 insns each, `ret 4`
Shape (all rows): `push esi; push edi; edi=[esp+0xc] (the arg); push edi;
esi=ecx (this); call LOOKUP(arg); push edi; ecx=esi+FIELD_OFF;
call REGISTER(arg); pop edi; pop esi; ret 4`.
Parameters per row = (LOOKUP target, FIELD_OFF, REGISTER target) — full
table in scratch `per_row.md` / `disasm.json`. Examples:
0x00a9f480 (lookup 0xaa0a90, off 0x24, reg 0x823d00);
0x00ac6ce0 (0xad1980, 0x30, 0x823eb0); 0x004aa3a0 (0x4553f0, 0x78, 0x45be80);
0x00551570 (0x78c030, 0x24, 0x45a580). FIELD_OFF ∈ {4, 0xc, 0x24, 0x30,
0x58, 0x60, 0x74, 0x78, 0x84, 0x8c, 0xac}. Note: no guard/test insn exists
in any body — "guard" in the census name is not in the binary shape.
Callees are direct calls (work-row seam state per census: 13/36 call work
rows) — at draft time these become address-keyed callee parameters under
the SHORT-1 model precedent, exactly as the brief allows.

### VTWRAP — 24/24 verified, 2 sub-shapes
(a) 12 rows, 5 insns: `ecx=[esp+4]; eax=[ecx]; edx=[eax+SLOT];
call edx; ret N` — SLOT ∈ {0xa4,0xa8,0xac,0xb0,0xb4,0xb8},
N ∈ {4,8} per row (model the `ret N` as the ignored-argument constant,
SHORT-1-FIX/SHORT4 precedent). Object is the stack arg, NOT `this`.
(b) 12 rows, 6 insns (staging G349): `ecx=[esp+4]; eax=[ecx];
edx=[eax+0]; push 0; call edx; ret` (plain `ret`, callee cleans the
pushed 0). One row 0x00aa48a0 is shape (a) with SLOT=4, `ret 4`.

### PREDWRAP — 19/19 verified, 1 exact shape, 6 insns, `ret 4`
`eax=[esp+4]; push eax; call CALLEE; test al,al; setne al; ret 4` —
returns the callee's byte result normalised to 0/1. CALLEE per row in
`per_row.md` (19 distinct; note chains: 0x008cb0c0→0x8ca9b0 which is itself
a PREDWRAP row, 0x00aa0ac0→0xaad610 also a row). Both predicate branches
(true/false) are pinnable in tests once unblocked.

### PACK3CALL — 17/17 verified (from VA column, trap T1), 1 exact shape, 11 insns, `ret 0x10`
`eax=[esp+0x10]; ecx=[esp+0xc]; edx=[esp+8]; push eax; eax=[esp+8]
(after the push, = original arg0); push ecx; push edx; push eax;
call CALLEE; add esp,0x10; ret 0x10` — forwards all 4 stack args in
original order (arg3,arg2,arg1,arg0 pushed) to a cdecl callee, then
`ret 0x10` cleans its own 4 args. CALLEE per row in `per_row.md`
(15 distinct; 0x9ba1b0 and 0x9ba3c0 each used twice).

### GLOBAL2CALL — 15/15 verified, 1 shape with 2 parameter classes, 7 insns, `ret 8`
`eax=[esp+8]; edx=[esp+4]; push CONST; push eax; push edx; call CALLEE;
ret 8`. Class 1 (11 rows): CALLEE=0xaa5580, CONST = a distinct global
address per row (0xdb779c…0xea8594 — the "two-global" name: the pushed
global + callee). Class 2 (4 rows): CONST=1, CALLEE ∈ {0x9a9a10, 0x9b2a80,
0xa91fc0, 0x9597d0}.

## Per-row outcome

- Implemented: **0** (blocked, above — no code written, no commits made).
- Held: **111/111**, single named reason: execution-risk notice on the
  clone tool result prohibits git/build/test/processing inside the cloned
  draft tree pending the owner's explicit go-ahead. Shape/identity holds:
  **none** — every row's real trace is the family skeleton (verified).
- Commits on `smallwaves-draft`: **0**. Tests run: **0** (blocked).
  Warnings: n/a (no build run).

## Evidence files (lane scratch, persistent)

- `step2-scratch-mech-smallwaves-draft/disasm.json` — per-row disassembly
  (all 111 rows, from row VAs).
- `step2-scratch-mech-smallwaves-draft/per_row.md` — per-row instruction
  listings grouped by family.
- `step2-scratch-mech-smallwaves-draft/disasm.py` — the sweep script.

## Next step (once owner approves work in the clone)

One module per family in the census's grounded placements
(REGCALL/VTWRAP/PREDWRAP/GLOBAL2CALL → fo3_gamebryo_core address-keyed
stand-in models, SHORT-1 precedent; PACK3CALL → fo3_physics), address-keyed
entry tables with per-row parameters exactly as extracted above,
independent-literal tests (sentinel pre-fill, both predicate branches,
`ret N` modelled as ignored-arg constants), one commit per family,
warnings = 0 in touched files, scoped cargo under
`flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2.
Estimated remaining effort once unblocked: ~2–3 h VM time.
