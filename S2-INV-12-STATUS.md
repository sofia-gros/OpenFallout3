# S2-INV-12 STATUS — investigation lane INV-12 (COMPLETE)

- Question: case sensitivity of FUN_00c020cb, the 4-char key compare holding row 0055ac50
  (f3blk_00540000_o2.cpp, RA-83 HOLD). Port implements it as case-insensitive (`eq_ignore_ascii_case`).
- Started and completed 2026-12-07 JST. Read-only analysis: no port code modified, no ledger flip,
  no push. PC access read-only only (file hash + byte reads via ssh-pc.sh, hidden window).
- Pre-authorization: project own work pre-authorized (2026-11-26, reaffirmed 2026-12-07).
  No tool result was flagged in this lane.

## ANSWER: case-INSENSITIVE — PROVEN. FUN_00c020cb is the MSVC CRT `_strnicmp`.

## Proof chain (full detail + byte extracts in inv-12/evidence.txt)
1. Binary identity: PC original `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe`
   MD5 = CCA1519163124089E768CFE336C416A5, identical to the VM analysis copy
   (md5 cca1519163124089e768cfe336c416a5, sha256 03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107),
   the same v1.7.0.3 image INV-09/10/11 used.
2. Canon: caller at f3blk_00540000_o2.cpp:45870/:45893 is `!FUN_00c020cb(key->Name(), &DAT_00de4f84, 4)`;
   the callee body exists in no f3staging file (declarations/call sites only). units.json maps the
   address 0x00c020cb to the CRT name `__strnicmp` (16 distinct keys; incl. this row's own unit
   `?FUN_00c020cb@task2172@f3m_0055ac50@@`) — used as a lead, NOT as proof (INV-04/INV-10 lesson).
3. Address check: unlike INV-10, the DAT address here is real — units.json maps DAT_00de4f84 to
   0x00de4f84 itself and the binary bytes there are `53 6b 69 6e 00` = **"Skin\0"** (.rdata).
   The binary caller at 0x55adb8/0x55ae4c pushes (Name(), 0xde4f84, 4) and calls 0xc020cb,
   keeping the child iff eax==0 — element-identical to canon.
4. Callee machine code at 0x00c020cb (file off 0x8014cb): the CRT `_strnicmp` dispatcher —
   locale-initialised flag [0x1179b64] set → `_strnicmp_l` (0xc01fdb, locale NULL);
   clear → argument validation then tail-jump to the C-locale worker 0xc0f5f0.
5. C-locale worker 0xc0f5f0 is decisive: constants 'A' (0x41), 'Z' (0x5a), 0x20; per byte of BOTH
   strings, `if 'A'<=c<='Z' c+=0x20` before comparing; bounded by n; NUL ends the compare;
   returns 0 iff equal after folding. The locale worker 0xc01fdb likewise converts both operands
   through the locale lowercase mapper 0xc00a3b (`_tolower_l`: ctype flag + lowercase table at
   +0xcc) before comparing, and falls back to 0xc0f5f0 for the single-byte locale.
   **No case-sensitive path exists anywhere in the callee.**

## Recommendation for RA-83 / the MG lane
RA-83's own stated condition — "if strnicmp-family it becomes PASS" — is met with binary proof.
Row **0055ac50's HOLD can be resolved to PASS**: the port's case-insensitive 4-byte compare matches
canon `_strnicmp(Name(), "Skin", 4)` on every defined input (folding agrees on all bytes that can
match "Skin"; the early-NUL case yields nonzero on both sides). This lane flips nothing itself.

Scratch/evidence: ~/workspace/openfallout3/inv-12/ (evidence.txt, caller.asm, caller_site1.asm,
strnicmp_entry.asm, strnicmp_l.asm, strnicmp_c_locale.asm, canon-caller.txt).
No tests run (investigation only; all counts above are grep/disassembly outputs actually read).
