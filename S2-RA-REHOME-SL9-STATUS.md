# S2-RA-REHOME-SL9 — STATUS (independent element re-audit, read-only)

Lane: S2-RA-REHOME-SL9. Scope: re-home copy at A:\Project\openfo3-s2-w44 commit e463b0b9d1ccf3b9479db0b1fd41c4dce25f52c2 vs w27 original @ 0b315eb and vs canon, for ledger-S001 lines 34 (0x00401bb0) and 152 (0x00405930), both currently 合格 (verified: col5=合格 on both lines).
Method: (1) git blob SHA-1 + LF-normalized SHA-256 identity proofs via PC git show (read-only, windowless ssh-pc.sh); (2) full-tree diff w44@e463b0b vs int6@92f6225; (3) own capstone disassembly of VM exe copy (MD5 cca1519163124089e768cfe336c416a5 ✓) spot-verifying gate+allocator store, global-map registration, one composite ctor; (4) D-FIX-1..5 preservation (properties of the identical file); (5) naming grep; (6) unproven-marker gate over evidence set.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-sl9/. No code/ledger edits. No PC builds.

## Stages
- [x] Stage 0: early status; inputs read (impl, analysis, RA-FIX records); ledger lines confirmed 合格; exe MD5 confirmed.
- [x] Stage 1: identity proofs — DONE (see §1 below)
- [x] Stage 2: capstone spot-verification (a)(b)(c) — DONE (see §2)
- [x] Stage 3: D-FIX preservation, naming grep, marker gate, verdict — DONE (see §3–§5)

## 1. Identity & no-behavioural-change — CONFIRMED
- tes_form.rs @ e463b0b (w44) git blob = **ca418fb68aaaf72dc55855e0268eb0aef6a0d591**; @ 0b315eb (w27) git blob = **ca418fb68aaaf72dc55855e0268eb0aef6a0d591** — identical (own PC `git rev-parse <commit>:<path>` on both repos).
- Cross-proof (CK-NEXT30 style): fetched both files via PC `git show` to this lane's scratch; raw bytes cmp-identical (27,448 bytes, already LF — no CRLF to normalise); SHA-256 of LF-normalised content = **85e8e073386a270130a5e2729a64ae1a9d491366859502be474a0eca3e08e5ee** for both; locally computed git blob SHA-1 over the LF-normalised content = ca418fb6… for both; 693 lines, 14 `#[test]` counted.
- Full-tree diff int6 92f6225 → e463b0b (own PC git): exactly 2 files, 694 insertions, 0 deletions — `A crates/fo3_gamebryo_core/src/tes_form.rs` (+693) and `M crates/fo3_gamebryo_core/src/lib.rs` (+1). lib.rs diff body shown in full: the single added line is `+pub mod tes_form;` after `pub mod flag_predicates;`, nothing else. Tree file count 455 → 456 (+1 exactly). w44 tree clean; parent of e463b0b = 92f6225.
- int6 untouched: HEAD still 92f62253ac3842da01b217673490b62d3c0b96d8, status clean. fo3_esm::form_runtime blob identical at both commits (e171a08783eb7a88746d0e1b3f145cb4298b5ef8). Tree-wide `git grep MagicItem @ e463b0b` hits ONLY the new tes_form.rs — no int6 surface outside the new module claims L34/L152, and form_runtime is unused by the copy (the copy is self-contained; no TesFormBase reference in fo3_esm).

## 2. Fresh binary spot-verification (own capstone, scratch disx.py; gate.txt / reg.txt / l152.txt / l34.txt)
- (a) Gate + allocator store — CONFIRMED at 0x4562d6: `mov ecx,[0x106cdcc]; cmp ecx,0; je 0x456364; cmp byte [ecx+0x5ac],0; jne 0x456364; call 0x43bd80; 0x4562f2: mov [ebx+0xc],eax`. Pre-gate stores also seen: [ebx+8]=8, [ebx+0xc]=0. Exactly the claimed gate (current-file != 0 ∧ byte[file+0x5ac]==0) and the +0x0c allocator-result store.
- (b) Global-map registration — CONFIRMED at 0x456364: `mov eax,[ebx+0xc]; cmp eax,0; je exit; mov ecx,[0x106dd14]; push ebx (this); push eax (key=form_id); call 0x880f70` (map insert). Registration iff form_id != 0, key = [+0x0c], value = this.
- (c) Composite ctor L152 (0x405930) — CONFIRMED: `call 0x456190` (TESForm base); component ctor `call 0x401b40` with ecx = esi+0x18; vtable stores `[esi]=0xdb46cc`, `[esi+0x18]=0xdb4684`, `[esi+0x24]=0xdb466c` (effect-list slot). Matches the analysis census (component +0x18, effect list +0x24). L34 (0x401bb0) also read: intermediate base `call 0x4b2ce0`, component at +0x30, stores `[esi]=0xdb3514`, `[esi+0x30]=0xdb34cc`, `[esi+0x3c]=0xdb34b4` — the third value 0xdb34b4 independently confirms the D-FIX-5 record correction.

## 3. D-FIX-1…5 preservation — each PRESERVED IDENTICALLY
The committed file is byte-identical to the RA-FIX-passed w27 file (§1), so every disclosure that is a property of that file carries over unchanged by construction:
- D-FIX-1 (registry stores a base copy, not canon's pointer) — preserved identically; the copy-model is verbatim. The TESForm-model duplication (analysis Q-ADJ-1) does NOT affect these 2 rows' traces: their evidence basis is this verbatim RA-FIX-passed per-file model; int6's fo3_esm::form_runtime is a different rows' surface, is blob-untouched, and is neither referenced nor used by the copy (§1 grep proof).
- D-FIX-2 (file-list entry resolve as raw+resolved context fields; pruning branches unreachable on a fresh form) — preserved identically (verbatim fields/logic).
- D-FIX-3 (≤0x7ff map-erase + rewind 0x43bd30 omitted as proven no-ops in the ctor trace; +0x5ad unmodelled; bit-14 path implemented) — preserved identically.
- D-FIX-4 (allocator lock + one-time registry init unmodelled, global-only) — preserved identically.
- D-FIX-5 (L34 third vtable 0xdb34b4 exists only in impl-lane STATUS prose; nothing in code/comments) — preserved identically; my own L34 disassembly (§2c) confirms 0xdb34b4 is the true binary value and my naming grep (§4) confirms it appears nowhere in the copied file.
- D-SL9-2/3/4 likewise preserved identically (verbatim port), per the analysis §Disclosures.

## 4. Naming grep — CLEAN
Own grep of the committed tes_form.rs: zero `FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2`; zero canon VAs or vtable hex (0x004…, 0xdb…, 0x106…, 0x43bd…, 0x455…, 0x880f…). Only long hex literals are the allocation constants 0x7fffff / 0x800 / 0x7ff in code and comments — gameplay-visible constants, not addresses (same judgement as RA-FIX §9).

## 5. Unproven-marker gate — NO BLOCKING HITS
Grep of the evidence set (impl status, analysis status, RA-FIX status, copied file) for unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named: every hit lies inside D-SL9-2/4 or D-FIX-2/3/4 items that the RA-FIX record explicitly judged NON-BLOCKING with stated reasons, or is the descriptive phrase "correctly modelled". No "unproven", "residual risk", "not isolated", "spot-check only", "recorded-not-claimed", or "not element-proven" hit anywhere. Gate passes per the brief's rule.

## VERDICT: PASS
- L34 (0x00401bb0): PASS. L152 (0x00405930): PASS.
- The re-home is element-exact: the int6-lineage copy @ e463b0b is byte-identical to the RA-FIX-passed w27 model, the only other change is the +1 lib.rs registration line, no other file differs from int6 @ 92f6225, and my fresh binary spot-checks (gate+store, map registration, both composite ctors' vtable/component stores) match the canon traces the model encodes.
- Both rows' evidence may be re-pointed to the int6 lineage @ e463b0b9d1ccf3b9479db0b1fd41c4dce25f52c2 (branch port/s2-w44).
- Flags: none. No tool result was flagged. PC failures: 0. No code changes, no ledger edits, no flips by this lane. Test execution (189→203) is the impl lane's record; this RA is read-only and did not re-run it (the batch lane does the snapshot build).
