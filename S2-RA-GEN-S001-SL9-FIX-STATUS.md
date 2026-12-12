# S2-RA-GEN-S001-SL9-FIX — STATUS (independent element re-audit, read-only)

Lane: S2-RA-GEN-S001-SL9-FIX. Scope: GEN-S001-SL9-FIX @ **0b315eb** (w27, branch port/s2-w27, stacked on d63275e): crates/fo3_gamebryo_core/src/tes_form.rs +374/−10. Rows L34 0x00401bb0, L152 0x00405930. Disclosures D-FIX-1…5.
Method: own capstone disassembly of the real exe (VM copy, MD5 cca1519163124089e768cfe336c416a5 ✓) + own diff fetch via PC `git show` (SHA-256 below). Scratch: `step2-scratch-ra-gen-s001-sl9-fix/` (disx.py, gate.txt, alloc.txt, helper.txt, append.txt, map.txt, flag.txt, tes_form_fix.rs, tes_form_base.rs, diff.txt). No code changes, no ledger edits, no flips.

## HEADLINE VERDICT
- **L34: PASS** — the D-SL9-1 divergence is closed element-for-element (see §2–§6).
- **L152: PASS** — same shared base-ctor elements, plus its composite wrapper verified (§8).
- Disclosures D-FIX-1…5: all **NON-BLOCKING** (reasons in §7). The two claimed no-op omissions are **confirmed truly no-ops in this trace** (§4).

## 1. Diff @ 0b315eb — CONFIRMED exact
- PC `git log`/`git status`: HEAD 0b315eb on port/s2-w27, parent d63275e, tree clean. `git show --stat`: exactly 1 file, 374 insertions(+), 10 deletions(-) — tes_form.rs only.
- Blob SHA-256 (PC certutil on `git show` output, mojibake aside the hashes are legible): fix tes_form.rs `85e8e073386a270130a5e2729a64ae1a9d491366859502be474a0eca3e08e5ee` — identical to the copy audited here; base (d63275e) tes_form.rs `fd08cb1511259c2475f0a4e204cda0260d9a8c940226729133cbad0a3bd17ab0` — identical to the blob the original RA audited. Own diff (467 lines) accounts for the full +374/−10.

## 2. The gate (own listing, gate.txt) — CONFIRMED
Bytes of 0x00456190 from 0x4562d6:
- `mov ecx,[0x106cdcc]; cmp ecx,0; je 0x456364` (final registration) — no current file → skip.
- `cmp byte [ecx+0x5ac],0; jne 0x456364` — flag set → skip.
- Otherwise `call 0x43bd80` (ecx = file), result stored to [+0x0c] at 0x4562f2.
So allocation is taken **iff 0x106cdcc ≠ 0 ∧ byte[file+0x5ac] == 0**, exactly as claimed.
- Flag spot-checks (flag.txt): `mov byte [ebp+0x5ac],1` at **0x446780** and `mov byte [ebp+0x5ac],0` at **0x446861** — set/cleared bracketing one file pass, consistent with compile-in-progress semantics.
- Port split: `TesFormBase::new()` = the jump-to-final path with form_id 0 (final registration is a no-op at ID 0, §6), `new_in_current_file` with `compiling()` true returns exactly `new()` (counter untouched, no helper, no registration), and with the flag clear it runs allocation → helper → ≤0x7ff branch → final registration in canon's order. The split reproduces the gate exactly; no allocation occurs when the flag is set. ✓

## 3. Allocator 0x43bd80 (own listing, alloc.txt) — CONFIRMED element-for-element
- Candidate = [file+0x194] (0x43bd93). Used iff **either**: (1) 0x455190(candidate) ≠ 0 — own listing of 0x455190: lookup in the global map at [0x106dd14] via 0xbea7b0, returns value or 0; **or** (2) 0x6ce750(candidate) with ecx=[0x1079858] — own listing: dereferences the object pointer, calls 0x7b5b30, `setne al` on pointer-or-0.
- Skip path (0x43bdb6): counter += 1; if (counter & 0xffffff) **>= 0x7fffff** (`cmp 0x7fffff; jb` loop-continue) counter = (counter & 0xff000000) + 0x800; retest from the new counter.
- Free path (0x43bde5): eax = candidate+1 stored to counter, with the **same** wrap test on (eax & 0xffffff) overwriting counter with (eax & 0xff000000)+0x800 when it fires; lock released; returns the candidate in edi. Counter therefore ends one past the returned ID, with the low-24 wrap to 0x800 at 0x7fffff preserving the top byte, on both paths.
- Port `allocate_form_id`: computes next = candidate+1 (wrapping), applies `next & 0xffffff >= 0x7fffff → (next & 0xff000000)+0x800` **before** the used check, returns candidate if `!is_id_used(candidate)` where `is_id_used` = map-contains OR also_used_ids-contains (same OR, same short-circuit order map-then-set). Because the counter update formula is identical on canon's skip and free paths, applying it uniformly before branching is trace-equivalent, including wrap-on-skip and wrap-on-success. ✓

## 4. The ≤0x7ff branch (gate.txt) — CONFIRMED, both omissions truly no-ops
- Branch: `cmp eax,0x7ff; ja 0x456364` (unsigned) at 0x456310; then `cmp eax,0x800; je 0x456364` at 0x456317 — **dead, confirmed**: after the `ja`, eax ≤ 0x7ff, so eax == 0x800 is impossible.
- Flags: `mov edx,[ebx+8]; shr edx,0xe; test dl,1; jne 0x45635d` — bit 14 set jumps directly to the store [+0x0c]=0x800, skipping erase/rewind/pre-insert but **not** the final registration. Port implements exactly this (`flags & 0x4000 == 0` gates only the pre-insert of 0x800; the final register still runs). Unreachable in these rows (flags = 8) but correctly modelled.
- Bit-14 clear: if eax ≠ 0, erase key eax from the map (ecx=[0x106dd14], call 0x899cf0, 0x45632d); reload eax, if ≠ 0 call rewind 0x43bd30(file, eax) (0x456340); then insert map[0x800] = this (0x880f70, 0x45634c); fall to [+0x0c] = 0x800 (0x45635d).
- **Omission 1 — map erase: NO-OP confirmed by my own reading.** The allocator (§3) returns only IDs for which 0x455190 (map find) returned 0, i.e. absent from this same map; between allocation and the erase the only intervening call is helper 0x455d10, whose full body (helper.txt) contains no map call (its callees are 0x447200, 0x446f00, 0x61c430, 0x49fac0, plus list-node free calls in prune paths that do not touch the map). Erase therefore always misses.
- **Omission 2 — rewind 0x43bd30: NO-OP confirmed by my own reading of its body (alloc.txt).** It stores [file+0x194] = id only if ALL hold: id ≠ 0 ∧ (id & 0xff000000) == 0xff000000 ∧ byte[file+0x5ad] == 0 ∧ id < [file+0x194] (unsigned, `jae` exits) ∧ (id & 0xffffff) > 0x7ff (`jbe` exits). The ctor calls it only from this branch, where id ≤ 0x7ff — the last condition can never hold (and the top-byte condition also fails for id ≤ 0x7ff). Always a no-op from this call site.
- **Byte +0x5ad unmodelled: no consequence in this trace.** It is read only inside 0x43bd30, whose effect is unreachable here per above; nothing else in either row's trace reads it.
- One transient I checked and cleared: the port's bit-14-clear pre-insert `register(0x800, base)` passes a copy whose form_id field still holds the low ID, but the immediately following final `register(form_id = 0x800, base)` in the same call overwrites the same key with the corrected copy — final registry state (key, stored contents, count = 1) is identical to canon, where the pointer insert precedes the [+0x0c] = 0x800 store and the final insert overwrites in place. Not a divergence.

## 5. Helper 0x455d10 (own listings, helper.txt + append.txt) — CONFIRMED
- edi = arg ([file+0x198], non-zero — the ctor calls only then). Resolve 0x447200 (own listing): eax = [obj+0x04]; if 0, returns 0; otherwise walks the +0x04 chain and returns the tail node. Helper: if resolve ≠ 0, edi := resolve; else edi keeps the original arg. Effective = resolved ≠ 0 ? resolved : raw — exactly the port's `effective_form_list_entry` rule over its (raw, resolved) context fields.
- Effective == 0 path is unreachable from the ctor (arg ≠ 0 ⇒ effective ≠ 0); on a fresh list it would only store 0 to +0x10 anyway.
- Predicate 0x446f00 (own listing): `byte [obj+0x3e8] & 1`.
  - True branch: prune loop at 0x455dc8 exits immediately on a fresh form ([+0x14] == 0 ∧ [+0x10] == 0 → jump to append at 0x455e2a); append 0x61c430 on the empty head (own listing): value ≠ 0, tail = head with [head] == 0 → `mov [esi],edx` at 0x61c484, i.e. +0x10 := value, +0x14 untouched.
  - False branch: search loop (0x455e50) finds nothing on a fresh form ([+0x10] == 0, no next) and falls to 0x49fac0 at 0x455e7a; own listing of 0x49fac0: head value [esi] == 0 → `mov [esi],eax` at 0x49fb0d, i.e. +0x10 := value, +0x14 untouched.
- Both predicate branches therefore give, on a fresh form: **+0x10 := effective([file+0x198]), +0x14 stays 0** — exactly what the port models (`field_10 = effective…`, `field_14` never written in `new_in_current_file`). ✓

## 6. Final registration (gate.txt + map.txt) — CONFIRMED
- 0x456364: eax = [+0x0c]; if eax ≠ 0, insert map[[0x106dd14]] via 0x880f70 with key = eax, value = this (ebx).
- Insert 0x880f70 (own listing): existing key → 0x880fdc stores the value over [node+8] in place (no count change); new key → creates a node and increments the count at [map+0x0c]. Port `FormRegistry::register` = BTreeMap insert (overwrite on existing key, len grows only on new key) — semantics match.
- Port registers the final form_id under the same condition (`form_id != 0`), including the 0x800 replacement case (final ID 0x800 ≠ 0, registered once net). ✓ (Pointer-vs-copy value representation is D-FIX-1, §7.)

## 7. Disclosure judgements
- **D-FIX-1 (registry stores a base copy vs canon's pointer) — NON-BLOCKING.** Within these rows' traces, every base-field store (+0x04/+0x08/+0x0c/+0x10/+0x14) happens inside the base ctor before any insert, and the composite ctors afterwards write only the vtable slot (+0x00, not model state) and the component/intermediate fields — never a base field. The copy captured at insert therefore equals the pointee's base contents at the end of both rows, and key set / overwrite-on-reinsert / count all match (§6). Pointer identity and post-construction aliasing are outside these rows' construction-time observable state; flagging as a standing model limitation for future rows that mutate a registered form, not a divergence here.
- **D-FIX-2 (entry resolve represented as raw + resolved context fields; pruning branches unmodelled) — NON-BLOCKING.** The in-trace rule (resolved ≠ 0 ? resolved : raw) is implemented exactly (§5); the resolved tail is context input of the same raw-value kind this model already uses for pointer-valued fields, and the entry object graph belongs to the file object's own rows. The pruning branches act only on pre-existing list entries — verified unreachable on a construction-fresh (empty) list through both predicate branches (§5).
- **D-FIX-3 (≤0x7ff erase + rewind omitted; +0x5ad unmodelled; bit-14 path implemented) — NON-BLOCKING.** Both omissions are proven no-ops in this trace by my own reading of 0x43bd30 and of the allocator/helper (§4), and +0x5ad has no other reader in the trace. The bit-14 direct-to-store path is implemented and matches the bytes (§4).
- **D-FIX-4 (allocator lock + one-time registry init unmodelled) — NON-BLOCKING.** The lock at 0x106ce80 (acquire 0x409a80 / refcount 0x106ce84 / release import) is threading infrastructure — modernisation-layer category, no single-threaded trace effect on any modelled value; the one-time init (counter 0x106dd10 / guard 0x106dd0c, already disclosed in the original audit) is global-only with no object effect.
- **D-FIX-5 (L34 third vtable 0xdb34b4 appears only in impl-lane STATUS prose) — NON-BLOCKING (record item, confirmed).** My naming/VA grep of the fix file (§9) found no vtable hex at all, and the original RA's grep of the d63275e file was likewise clean; there is nothing in code or comments to correct. The error lives only in the impl lane's STATUS prose, outside the port.

## 8. Regression check — CONFIRMED
- Own diff (§1): all 10 deleted lines are doc-comment prose only (module header, three field docs, two ctor docs ×2) — **no executable line of `new()`, of either composite `new()`, or of any pre-existing type was changed or removed**. The no-current-file path is therefore byte-for-byte the d63275e behaviour the original RA passed element-by-element, and the rest of both composite ctor traces (intermediate fields, component, effect list) is untouched by this commit. The new code is purely additive (`new_in_current_file` ×3, `CurrentFile`, `FormRegistry`).

## 9. Naming grep — CLEAN
Grep of the fetched tes_form.rs @ 0b315eb for `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2` and canon VAs/vtable hex (0x004…, 0xdb…, 0x106…, 0x43bd…, 0x455…, 0x880f…): **zero matches**. Identifiers are content names (TesFormBase, CurrentFile, FormRegistry, allocate_form_id, effective_form_list_entry, reserve_id…); comments carry layout offsets only (+0x04, +0x194, +0x198, +0x5ac…). Note the ID constants 0x800/0x7ff/0x7fffff are gameplay-visible allocation constants, not addresses.

## 10. Tests — exist and discriminate (canon-derived expectations)
14 tests total = 4 pre-existing (unchanged) + **10 new**, names exactly as the fix lane lists. Each expectation below was re-derived from my own binary reading, not from the port:
- `…_with_current_file_allocates_id`: counter 0x801 (>0x7ff, `ja` path) → ID 0x801, counter 0x802, registered under 0x801, count 1. ✓
- `…_low_id_becomes_800`: counter 5 → ID 0x800, counter 6, not registered at 5, registered at 0x800. ✓
- `…_zero_counter_becomes_800`: counter 0 → allocated 0 takes the ≤0x7ff branch (erase/rewind skipped at ID 0 per the bytes) → 0x800, counter 1. ✓ Discriminates the ID-0 sub-case.
- `…_skips_used_ids`: 0x900 taken via the registry (first construction), 0x901 marked via the second used set (`reserve_id`) → second construction returns 0x902, counter 0x903. Discriminates **both** used sets independently — dropping either check changes the result. ✓
- `…_counter_wraps_on_success`: allocating 0x7ffffe → counter wraps to 0x800 (next = 0x7fffff hits the >= 0x7fffff test, top byte 0 preserved). ✓
- `…_counter_wraps_on_skip`: same wrap on the skip path (canon's skip path carries the identical wrap code) → next allocation is 0x800, counter 0x801. ✓
- `…_compiling_file_keeps_zero_id`: flag set → ID 0, field_10 0 despite a non-zero entry (helper gated too), counter unmoved, registry empty. ✓
- `…_registers_file_list_entry`: three sub-cases in one test — raw (entry 0x1000, resolved 0 → 0x1000), resolved (resolved 0x2000 → 0x2000), absent (entry 0 → helper not called, field_10 0); field_14 = 0 throughout. ✓
- `magic_item_form_construction_with_current_file` / `magic_item_object_construction_with_current_file`: both composite ctors in a current file (0x801 direct; 5 → 0x800 for the object), registry contents equal to the constructed base, component/intermediate fields all zero. ✓
(Test execution itself was the fix lane's PC run, 175 passed / 0 failed; this RA is read-only and did not re-run it.)

## Per-row verdicts
| row | VA | verdict | basis |
|---|---|---|---|
| L34 | 0x00401bb0 | **PASS** | D-SL9-1 closed: gate (§2), allocator (§3), ≤0x7ff branch + proven no-op omissions (§4), helper (§5), final registration (§6) all element-match; rest of trace unchanged from the original RA's PASS elements (§8) |
| L152 | 0x00405930 | **PASS** | same shared base-ctor elements via 0x456190; composite wrapper unchanged (§8) |

All elements of the SL9-FIX change are element-verified PASS against the binary. No code changes, no ledger edits, no flips by this lane.
