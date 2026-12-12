# S2-RA-84 STATUS — independent re-audit of the single HOLD row 0055ac50 (f3blk_00540000_o2.cpp)

Lane: RA-84 (judge only; no port edits, no ledger flips, no push, no PC work).
Scope: exactly 1 row — **0055ac50** (reatk-b1, `g1h.rs head_packet`), held by RA-83 solely on the
case sensitivity of the 4-char key compare callee FUN_00c020cb; INV-12 claimed binary proof that
the callee is MSVC CRT `_strnicmp` (case-insensitive). This lane re-verified the decisive links
itself instead of trusting INV-12's chain.

## Verdict: PASS

RA-83's stated condition — "if strnicmp-family it becomes PASS" — is met on evidence this lane
checked first-hand. Row 0055ac50 joins the MG-45 flip set.

## Independent verification of the decisive evidence (own checks, not INV-12's word)

1. **Binary identity**: VM analysis copy `playercam-work/Fallout3.exe` md5 computed by this lane =
   `cca1519163124089e768cfe336c416a5`, matching INV-12's reported PC-original MD5
   (CCA1519163124089E768CFE336C416A5) — same v1.7.0.3 image.
2. **Compare target bytes**: raw bytes read by this lane at file offset 0x9e3984 (VA 0x00de4f84) =
   `53 6b 69 6e 00` = **"Skin\0"** (.rdata). The DAT address is the real address here.
3. **Caller shape in the binary**: raw bytes at VA 0x55adb1 read by this lane:
   `85 c0 74 3a | 8b 40 08 | 6a 04 | 68 84 4f de 00 | 50 | e8 06 73 6a 00 | 83 c4 0c` =
   test eax,eax / je skip; eax = [eax+8] (Name()); push 4; push 0xde4f84; push eax;
   call → 0x55adc5 + 0x6a7306 = **0xc020cb**; add esp,0xc (cdecl, 3 args). Element-identical to
   canon text (`key && !FUN_00c020cb(key->Name(), &DAT_00de4f84, 4)`, two sites, canon extract
   `ra-83/work/0055ac50.txt:344,367` and `inv-12/canon-caller.txt`).
4. **Callee entry**: raw bytes at file offset 0x8014cb (VA 0x00c020cb) read by this lane match
   `inv-12/strnicmp_entry.asm` byte-for-byte: locale flag [0x01179b64] set → call 0xc01fdb
   (`_strnicmp_l`, locale NULL); clear → NULL/n validation, then tail-jmp 0xc0f5f0.
5. **C-locale worker 0xc0f5f0 (decisive)**: raw bytes read by this lane at VA 0xc0f5f0 match
   `inv-12/strnicmp_c_locale.asm`, including the constants loaded at c0f603–c0f607:
   bh=0x41 ('A'), bl=0x5a ('Z'), dh=0x20. Own trace of the loop: per byte of BOTH strings,
   NUL in either exits to the final compare; if 'A'<=c<='Z' then c+=0x20 (both operands);
   folded bytes compared; counter decremented, loop while nonzero and bytes equal.
   Returns 0 iff the first n bytes are equal **after ASCII case folding** (early NUL decides by
   the folded bytes at that position, strncmp-style). No case-sensitive path exists in this worker.
6. **Locale worker 0xc01fdb**: from `inv-12/strnicmp_l.asm`, spot-checked by this lane —
   locale field +0x14 == 0 → calls worker A (0xc0f5f0) at c0206e–c02075; otherwise the loop at
   c0208b converts each char of both operands through 0xc00a3b (the `_tolower_l` mapper) before
   comparing. So the locale path also folds case for both operands. **No reachable path of
   FUN_00c020cb compares case-sensitively.** It is the CRT `_strnicmp` family.

## Own trace of the key-compare element and its effect on keep/drop

- Canon: child kept iff `_strnicmp(key->Name(), "Skin", 4) == 0`; kept child → attach call
  FUN_0047a850(root, node, DAT_00dbe1e0, true, 0); on success `SetReady(true); break;`.
- Port (`step2-scratch-reatk-b1-540000/src/g1h.rs head_packet`): child skipped if no node;
  `key_name` None → skip (canon: key null → skip); match iff
  `name.len() >= 4 && name[..4].eq_ignore_ascii_case(pattern[..min(4)])` with the pattern supplied
  as the seam input standing for the "Skin" constant; on match, `attach_ok` → `ready = true; break;`.
- Decision equivalence on every defined input:
  - Name ≥ 4 bytes: both compare exactly the first 4 bytes with A–Z/a–z folding only → same verdict.
  - Name < 4 bytes (e.g. "Ski"): canon hits the name's NUL at position 3, folded 0 vs 'n' ≠ 0 →
    nonzero → drop; port's `len() >= 4` gate fails → drop. Same decision.
  - Folding scope: `eq_ignore_ascii_case` folds ASCII only; the C-locale worker folds ASCII only;
    the locale worker's `_tolower_l` can only matter for bytes whose folded form could equal
    s/k/i/n — i.e. ASCII letters, which fold identically. No divergence for any name that can
    match or fail "Skin".
- Remaining elements: RA-83 traced all other elements equal (gates; not-ready child scan with
  attach→ready+break; packet flags fallback when packet flags 0 and ref flags present and
  non-empty; 8 iterations of primary/secondary/name adds with per-iteration node add under the
  global flag; enabled = global flag; apply prev then current). This lane re-read the port body
  against that trace and the canon caller extract and found it consistent on each point; the only
  element RA-83 could not close was the compare, closed above.

## Test evidence (own run, this lane)

System identified by this lane: `step2-scratch-reatk-b1-540000` (crate `b1_24_540000`, contains
`g1h.rs head_packet`). Run: `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`,
private `CARGO_TARGET_DIR` under `ra-84/` (deleted after the run). Log:
`ra-84/test-reatk-b1-540000.log`. Counts read from that log only:
**30 passed, 0 failed** (incl. `tests2::head_packet_scan ... ok`; doc-tests 0). The verdict rests
on the element traces above, not on the test outcome.

No execution-risk stop occurred. No port code, ledger, or inventory was modified by this lane.
