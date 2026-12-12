# S2-RA-S003-NEXT12-FIX re-audit status — FINAL

- Lane: VM re-audit, VM-side only, NO PC builds/tests run. Scope: the 2 changed rows 0045d9e0 + 0045da70 and blast radius of commit 57500dc8836f3912f64733d167d57faf9da1e28c (stacked on 428cfaea3cd4bbd06d0a8a119070c539f69dca73), PC A:\Project\openfo3-s2-w01, branch port/s2-w01 (PC `git log`/`git status` read-only via ssh-pc.sh confirms HEAD 57500dc, parent 428cfae, clean tree).
- Audited code: VM archive copy step2-scratch-s003-next12-fix/verify/crates/fo3_esm/src/animation_state.rs; stripping CRs, `git hash-object` = 7d4dd190a597d8b4dc5c4cdeb48f50ecf365ba2b, exactly the committed blob (base blob fc73bb4d...). All other elements of both rows were PASS in S2-RA-S003-NEXT12; only the byte-read element was re-judged here.

## Canon arbitration (own objdump / PE reads of VM Fallout3.exe)
- 0045d9e0: strlen loop over 0xdbe198 (0x45d9fa–0x45da0b); my own PE section read: bytes at 0xdbe198 = "a:\0" CONFIRMED. Length==0 → return 0 (0x45da11). Per entry: null text skipped, _strnicmp call 0xc020cb at 0x45da35, ==0 gate (je 0x45da53), then at **0x45da57 `movsbl (%esi,%ecx,1),%edx`** — UNCONDITIONAL signed-byte read of text[length] (ecx = length, esi = text), no bounds check, then tolower call 0xc00b52. CONFIRMED as the fix lane cited.
- 0045da70: *timeOut = 0.0 first (0x45da79–7b); strlen of supplied prefix (0x45dab4–c9); length==0 → return 0. Per key: _strnicmp == 0 gate (0x45daf4/fc), time >= duration gate (fcompp at 0x45db00–0e, jnp → 0x45db21), *timeOut = key time written at 0x45db29–2c, THEN at **0x45db32 `movsbl (%edi,%edx,1),%eax`** — UNCONDITIONAL signed-byte read of name[length] (edx = length, edi = name), then tolower call. CONFIRMED as cited. Port preserves the write-before-read order (time_out write precedes the return expression).

## Input-class table (byte-read element, both rows)
| input class | canon | fixed port | match |
|---|---|---|---|
| text/name LONGER than prefix | reads real byte at [length], tolower(signed byte) | `.get(length)` = Some(same byte) → `lower_of_signed_byte` (byte as i8, ASCII fold) | YES — identical to old indexing too |
| text/name EXACTLY equal to prefix (case-insensitive) | reads C NUL terminator at [length] → tolower(0) = 0 | `.get(length)` on length-byte slice = None → unwrap_or(0) → lower_of_signed_byte(0) = 0, NO panic | YES — this was the divergence, now fixed |
| text/name SHORTER than prefix | UNREACHABLE: _strnicmp compares up to length bytes; at the first position past the short string its byte is 0 (terminator) while the prefix byte there is non-zero (all prefix bytes in [0,length) are non-zero by strlen), and case-folding never maps a non-zero byte to 0, so _strnicmp != 0 and the read never executes | UNREACHABLE: `prefix_matches_case_insensitive` returns false when text.len() < length (explicit guard, line 25), read never executes | YES — fix lane's reachability claim VERIFIED in both |
| empty prefix | strlen == 0 → early return 0 before any entry/key is examined (0x45da11 / 0x45dacf) | `length == 0` → return 0 before the loop (both functions) | YES (for 0045d9e0 the class is vacuous — prefix is the fixed "a:" — but the guard exists identically) |

Note: the read sits only inside the `prefix_matches_case_insensitive(...) == true` branch, which guarantees text.len() >= length, so `.get(length)` can return None ONLY in the exactly-equal class — precisely the class where canon reads the NUL. No other behaviour of the expression can differ from the old direct index.

## Blast radius
- PC `git diff 428cfae..57500dc`: **exactly 1 file, 2 insertions, 2 deletions** — line 332 `text.as_bytes()[length]` → `text.as_bytes().get(length).copied().unwrap_or(0)` (TextHolder::prefixed_character) and line 417 `name.as_bytes()[length]` → same form (SequenceSet::prefixed_key_character). Nothing else.
- Shared helpers untouched and unshared: `prefix_matches_case_insensitive` (def line 21) and `lower_of_signed_byte` (def line 33) are private fns in animation_state.rs; grep of the fixed file shows call sites ONLY at 331/332 and 411/417 — the two audited functions. No other row in the file (hence none of the other 20 NEXT12 rows flipped in BATCH-45) calls them, and the fix edited no helper body. The other 20 rows are byte- and behaviour-untouched by this commit.

## Naming grep
`grep -nE "FUN_|DAT_|Cls_|GlobalObjectO2"` on the full diff AND on the whole fixed file (comments included): **zero matches** (both greps exit 1 / no lines).

## Per-row verdicts
| row | port item | verdict |
|---|---|---|
| 0045d9e0 | TextHolder::prefixed_character | **PASS** — byte-read element now matches canon on every input class |
| 0045da70 | SequenceSet::prefixed_key_character | **PASS** — byte-read element now matches canon on every input class |

## Flip-ready count
**2 / 2 PASS.** Both rows are flip-ready. No ledger rows flipped by this lane; no PC builds/tests run.
