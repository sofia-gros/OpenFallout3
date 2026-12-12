# S2-RA-S003-NEXT31-FIX lane status (independent re-audit, read-only)

- Lane: S2-RA-S003-NEXT31-FIX — scoped re-audit of NEXT31-FIX commit 57a9ca7afdc9d2f256d75063a8cfef36ab37f1c6 on PC worktree A:\Project\openfo3-s2-w01 (branch port/s2-w01), stacked on ce22b15bdf59ca7869d677bae248c7cd14c82005 (PC HEAD verified == 57a9ca7, porcelain empty).
- Scope ONLY: row 0044fd40's world-gate element in setup_actor_from_owner. NO ledger edits, NO code edits, NO flips. All other elements of the row were PASS in RA-NEXT31 and were NOT re-audited (duplicate-check rule).
- Scratch: step2-scratch-ra-next31-fix/ (diff.txt, committed.rs, dis_gate.txt).

## FINAL VERDICT: PASS — the world-gate element of row 0044fd40 now matches canon

### Diff confinement (verified myself via PC git diff ce22b15..57a9ca7)
- Exactly 1 file (crates/fo3_esm/src/tagged_holders.rs), +10/−5, exactly 4 hunks: (1) doc-comment gate sentences, (2) seam parameter rename `world_ready` → `world_gate_open`, (3) the single call site `if world_gate_open()`, (4) a clarifying comment at the test's gate binding. Nothing else in the row, no other row, NEXT30-FIX content untouched. Matches the fix record's claim exactly.
- Naming grep over the diff: ZERO matches for decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2), canon VAs, or hex addresses. No `world_ready` remains anywhere in the committed file (grep over git-show extraction, CRLF-normalized SHA-256 86ecd4ff12aafbe070a07d6eb420c9157408f73b58174891f2f13048ec38b4e3).

### (1) Seam semantics + doc comment — exact canon condition
Committed doc (setup_actor_from_owner): "When the world gate call (a supplied call) reports the gate open — the world object absent, or present with its readiness check failing — the first virtual call … runs … and the second virtual call … runs". That is precisely !global || !check() — the canon combined condition, no more, no less. The seam name `world_gate_open` carries the same meaning (open = block runs).

### (2) Call-site polarity — correct
Committed body: `let value = fill_value(...); if world_gate_open() { if actor_is_first(actor.id) && actor.extra != 0 { call_first(actor.id); } call_second(actor.id, 0, 1); }` — the virtual-call block runs iff the seam returns true, and everything after the block is unconditional, matching canon's fall-through past the skip target. Exactly one call site exists in the file (grep-verified); no other binding of the seam exists in production code.

### Binary re-verification (my own objdump, VM exe MD5 cca1519163124089e768cfe336c416a5 — matches)
- 0x44fdea `mov ecx,[0x1079858]` (world global); `test ecx,ecx; je 0x44fdfd` → global null falls INTO the block at 0x44fdfd.
- Else `call 0x40a110; test al,al; jne 0x44fe2f` → check true SKIPS the block.
- Block at 0x44fdfd: vtable +0xfc check call, +0x244 first call (gated on its result and field +0x60), +0x1cc second call with (0, 1); 0x44fe2f continues with the rest.
Canon confirmed: block runs iff global absent OR check 0x40a110 returns false. The port's new seam contract states exactly this.

### (3) Test discrimination — gate-open case correct; gate-closed case ABSENT (explicit finding, judged acceptable)
- Test `actor_setup_runs_the_full_sequence` binds the gate `&mut || true` with the comment "The world gate is open — the world object absent or its readiness check failing — so the virtual-call block runs", and its expected log is ["fill 7 2d", "first 7", "second 7 0 1", "notify 55", …] — the virtual calls run, in canon order and position. The test discriminates: under the old inverted contract this same binding/expectation enshrined the wrong predicate; now true = gate-open and the expectation is canon-correct. If the call site were inverted (`if !world_gate_open()`), this test's log would lose "first 7"/"second 7 0 1" and fail.
- EXPLICIT GAP NOTE: the suite contains NO gate-closed case for this row — no test binds the gate seam to `|| false`. (The only other invocation in the same test uses a wrong form type 0x10, binds the gate `|| true`, and returns before the gate is ever evaluated; it tests the type gate, not this element.)
- Reasoned verdict on the gap: ACCEPTABLE, not a proof gap for this element. The element under audit is the seam's documented contract plus its polarity at its single call site. The gate-closed behaviour in the port is the direct complement of the one proven branch: the block is the entire body of the single `if world_gate_open()`, there is no else, no second call site, and no other consumer of the seam in the file — a false value can only skip the block, which is exactly canon's skip to 0x44fe2f with the remainder running unconditionally (also the shape the committed code has). The canon sub-cases (absent vs check-false) are both inside the caller-supplied seam binding, not in this function's code, so a `|| false` test would only re-prove Rust `if` semantics, not any port logic. The risk the original FAIL identified — an inverted documented contract enshrined by the test — is fully closed by the corrected doc, the renamed seam, and the now-canon-correct gate-open test. (Noted for the record; a future `|| false` case would be cheap belt-and-braces but is not required for this element's PASS.)

### Not done / not claimed
- Test suite not re-run by this lane (read-only element re-audit; the fix lane's VM run — lib 307/0, integration 37/0, doc 0, total 344 — is recorded in S2-W3-S003-NEXT31-FIX-STATUS.md and is not independently re-verified here).
- No ledger flips made; the row's flip decision belongs to the scoped RA + CK + batch flow.
