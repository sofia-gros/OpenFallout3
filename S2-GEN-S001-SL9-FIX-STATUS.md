# S2-GEN-S001-SL9-FIX — STATUS

Lane: S2-GEN-S001-SL9-FIX (STEP 2, fix for RA-GEN-S001-SL9 disclosure D-SL9-1 BLOCKING).
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27. Target rows: L34 0x00401bb0 MagicItemObject::new, L152 0x00405930 MagicItemForm::new (shared TESForm base ctor 0x00456190).

## Scope
- Decode from the binary (VM copy, MD5 cca1519163124089e768cfe336c416a5 ✓): full conditional in 0x00456190 around 0x4562d3–0x45635d; allocator 0x43bd80 full body; helper 0x455d10 full trace; global map 0x106dd14 registration (key/value); semantics of byte [file+0x5ac] from other readers/writers.
- Model in crates/fo3_gamebryo_core/src/tes_form.rs: both contexts (no current file / byte set → form_id 0, no registration; current file + byte clear → allocated ID, 0x800 branch, registration effect in model registry).
- Tests pin BOTH branches, derived from canon decode.
- Also correct L34 third-vtable value 0xdb34b4 (not 0xdb466c) IF it appears in port comments/docs.

## Baseline
- Impl commit d63275e (GEN-S001-SL9-IMPL), baseline test count 165 passed / 0 failed (per impl + RA records).
- w27 HEAD check: DONE — PC `git log` shows HEAD = d63275e exactly, branch port/s2-w27, tree clean. Fix stacks directly on d63275e.

## Stages
- Stage 0: status file created; RA status + impl status + current tes_form.rs read. DONE
- Stage 1: binary decode. DONE (below)
- Stage 2: model change in tes_form.rs. DONE — `TesFormBase::new_in_current_file(&mut CurrentFile, &mut FormRegistry)` added (plus `MagicItemForm::new_in_current_file` / `MagicItemObject::new_in_current_file`); `new()` kept as the no-current-file construction. New model types: `CurrentFile` (next-ID counter +0x194, form-list entry +0x198 and its resolved chain tail, compile-in-progress flag +0x5ac) and `FormRegistry` (global form map: ID → form base, insert overwrites; plus the allocator's second used-ID set). The helper's fresh-form effect is modelled as field_10 := effective entry. The two provably-no-op sub-calls in the ≤0x7ff branch (map erase, counter rewind) are omitted with the evidence recorded in Stage 1. Module/field doc prose updated; no canon VAs in code comments (layout offsets only, per file convention).
- Stage 3: tests. DONE — existing 4 tests kept as the no-current-file case; 10 new tests pin the current-file case (allocation >0x7ff, low-ID → 0x800, zero-counter → 0x800, used-ID skipping across both used sets, counter wrap on success and on skip, compiling-file gate, file-list entry raw/resolved/absent, both composite ctors in a current file). Expected total = 165 + 10 = 175 passed / 0 failed.
- Stage 4: scoped PC verification. DONE — tes_form.rs scp'd to w27 (MD5 c54e26ee5b83440da2c7d8ae48c0a5f5 VM↔PC identical; git status showed only tes_form.rs modified). Run script: A:\Project\openfo3-re\staging\run-sl9fix.ps1 (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-w27, telemetry before + after). Results: cargo check OK (CHECK_EXIT=0; only the 2 pre-existing manifest warnings for unused slotmap/thiserror deps); cargo test -p fo3_gamebryo_core = **175 passed, 0 failed** (TEST_EXIT=0) — exactly the expected 165 baseline + 10 new. New tests, all ok: tes_form_base_construction_with_current_file_allocates_id, tes_form_base_construction_low_id_becomes_800, tes_form_base_construction_zero_counter_becomes_800, tes_form_base_construction_skips_used_ids, tes_form_base_construction_counter_wraps_on_success, tes_form_base_construction_counter_wraps_on_skip, tes_form_base_construction_compiling_file_keeps_zero_id, tes_form_base_construction_registers_file_list_entry, magic_item_form_construction_with_current_file, magic_item_object_construction_with_current_file.
- Telemetry: before RAM free 17,132 MB / total 32,690 MB, GPU 3,163 MiB / 8,188 MiB, A: free 89.5 GB, C: free 33.1 GB; after RAM free 17,107 MB, GPU 3,162 MiB, drives unchanged (both above the 30 GB floor).
- Pre-commit process check (Improvement #19 hardening): proc-check.ps1 listed NO running cargo/rustc processes at all — none against w27.
- Stage 5: commit. DONE — see below.

## COMMIT (COMMIT-THEN-RECORD)
- Commit: **0b315eb** on branch port/s2-w27, stacked directly on d63275e (SL-9 impl). Local only, no push. Tree clean after commit. 1 file changed, 374 insertions(+), 10 deletions(-): crates/fo3_gamebryo_core/src/tes_form.rs only.
- Changed rows (2, both via the shared TESForm base ctor model):
  - L34 0x00401bb0 MagicItemObject composite ctor — `MagicItemObject::new_in_current_file` added; `new` unchanged (no-current-file case).
  - L152 0x00405930 MagicItemForm composite ctor — `MagicItemForm::new_in_current_file` added; `new` unchanged.

## Residual disclosures for the RA-FIX lane
- D-FIX-1 (modelled, judge the modelling): the registry stores a COPY of the form's base (TesFormBase) as the map value, where canon stores the form pointer. Observable construction-time state (key set, stored base contents at insert time, overwrite-on-reinsert) matches; pointer identity / later mutation aliasing is not represented.
- D-FIX-2 (modelled): the file-list entry's resolve step is represented by two context fields (raw +0x198 value and its resolved chain tail) because the entry object graph is outside this model; the helper's effective-value rule (resolved != 0 ? resolved : raw) is implemented in-trace. The helper's list-pruning branches act only on pre-existing list entries and are unreachable for a construction-fresh form (empty list) — evidence in Stage 1.
- D-FIX-3 (omitted as provably no-op in-trace, evidence in Stage 1): the ≤0x7ff branch's map-erase of the allocated ID (allocator guarantees absence) and the counter rewind call 0x43bd30 (its (id & 0xffffff) > 0x7ff precondition cannot hold for id ≤ 0x7ff; byte +0x5ad therefore also unmodelled). The flags-bit-14 direct-to-store path IS implemented (test on flags bit 0x4000) though unreachable from these rows (flags = 8 at that point).
- D-FIX-4 (not modelled): the allocator's global lock (threading infrastructure) and the base ctor's one-time global registry initialisation (global-only, no object effect; already disclosed by the impl lane as D-SL9-1's companion note).
- D-FIX-5 (record only): L34's third vtable store value 0xdb34b4 (RA §3 correction) does not appear in the port's comments/docs — grep of tes_form.rs @ d63275e found no vtable hex at all — so there was nothing in code to correct; the error exists only in the impl lane's STATUS prose.
- Stage 5: commit on port/s2-w27 + record hash here immediately. DONE — 0b315eb (see COMMIT section).

## Stage 1 — Binary decode (own capstone, scratch step2-scratch-gen-s001-sl9-fix/: base.txt, alloc.txt, helper_full.txt, mapins.txt, maperase.txt, check1.txt, release.txt, scan5ac2.txt, ctx5ac_*.txt)

### TESForm base ctor 0x00456190 — full conditional trace
1. [+0x10]=0, [+0x14]=0 (0x4561c5/c8); one-time global registry init (counter 0x106dd10 / guard byte 0x106dd0c; call 0x456070 if counter==0) — global-only, no object effect (already disclosed by impl lane, unchanged).
2. [+0x04] byte=0 (0x4562c8), [+0x08]=8 (0x4562cc), [+0x0c]=0 (0x4562d3).
3. Gate (0x4562d6–0x4562eb): ecx = current-file global [0x106cdcc]; if null → jump to step 7 (final registration check). If byte [file+0x5ac] != 0 → jump to step 7.
4. Allocation (0x4562ed): call 0x43bd80 with ecx=file; [+0x0c] = return value (0x4562f2).
5. Per-file helper (0x4562f5–0x456308): eax = [file+0x198]; if eax != 0: call 0x455d10(this=form, arg=eax). Runs BEFORE the ≤0x7ff test.
6. The ≤0x7ff branch (0x45630d–0x45635d): eax = [+0x0c]; `cmp eax,0x7ff; ja step 7` (unsigned). `cmp eax,0x800; je step 7` is unreachable dead check (eax ≤ 0x7ff already). Then edx = [+0x08] flags; `shr edx,0xe; test dl,1; jne 0x45635d` — if flags bit 14 set, skip directly to the store. Otherwise (bit 14 clear — ALWAYS the case in these rows, flags was just set to 8): if eax != 0: erase key eax from global map (ecx=[0x106dd14], call 0x899cf0, 0x45632d–34) and call rewind-check 0x43bd30(file, eax) (0x456340–47); then insert map[0x800] = this (call 0x880f70, 0x45634c–58). Fall through to 0x45635d: [+0x0c] = 0x800.
7. Final registration (0x456364–0x456373): eax = [+0x0c]; if eax != 0: insert map[eax] = this (0x880f70). Return this.

Two sub-effects in step 6 are PROVABLY no-ops in this trace (evidence, so the model may omit them):
- Map erase of the allocated ID: the allocator (below) only returns IDs absent from the same global map, and nothing between allocation and the erase inserts that ID (helper 0x455d10 does not touch the map) → erase finds no key.
- Rewind-check 0x43bd30(file, id) (full body in release.txt): it rewrites [file+0x194] = id only if id != 0 ∧ (id & 0xff000000) == 0xff000000 ∧ byte [file+0x5ad] == 0 ∧ id < [file+0x194] ∧ (id & 0xffffff) > 0x7ff. The ctor calls it only with id ≤ 0x7ff, so the last condition never holds → always a no-op from this call site. (Byte +0x5ad is read only here; not modelled.)

### Allocator 0x43bd80 (this = file) — full body (alloc.txt)
- Acquires a global lock (object at 0x106ce80, refcount at 0x106ce84, acquire 0x409a80 / release via import 0xd9b06c) — threading infrastructure, not modelled (modernisation-layer class; no single-threaded trace effect).
- Loop: candidate = [file+0x194] (the file's next-ID counter). Candidate is IN USE if either check hits: (1) 0x455190(candidate) — lookup in the global form map at 0x106dd14 via map-find 0xbea7b0, returns the registered form or 0 (check1.txt); (2) 0x6ce750(candidate) with ecx=[0x1079858] — membership test in a second used-ID set held in the object pointed to by 0x1079858 (via 0x7b5b30, returns pointer-or-0 → setne).
- If in use: [file+0x194] = candidate+1; if ((candidate+1) & 0xffffff) >= 0x7fffff then [file+0x194] = ((candidate+1) & 0xff000000) + 0x800; retry with the new counter value.
- If free: [file+0x194] = candidate+1 with the same wrap rule applied; release lock; return candidate.
- Net semantics: returns the first free ID at/after the counter; the counter ends one past the returned ID (low 24 bits wrap to 0x800 — preserving the top byte — upon reaching 0x7fffff).

### Helper 0x455d10 (this = form, stack arg = [file+0x198]) — trace on a FRESH form (helper_full.txt + callees)
- The form's +0x10/+0x14 are an embedded singly-linked list head: {value at +0x10, next-node pointer at +0x14}; heap nodes are the same 8-byte {value, next} shape.
- edi = arg; if edi != 0: edi = resolve(edi) via 0x447200 — follows the +0x04 link chain to its tail; if the chain head's +0x04 is 0, resolve returns 0 and the helper keeps the ORIGINAL arg value. Effective value = resolved != 0 ? resolved : arg.
- If effective value == 0 (only when arg == 0; the ctor does not call in that case): removal path walks the form's list — on a fresh (empty) list it stores 0 to +0x10 and returns: no-op.
- Main path (effective != 0): predicate 0x446f00(obj) = byte [obj+0x3e8] & 1. If true for the effective value: prune list nodes whose values fail the predicate, then append via 0x61c430 — on an empty list 0x61c430 stores the value into the head node's value slot (+0x10) (listappend.txt: tail value == 0 → [tail] = value). If predicate false: search list for the value (absent on a fresh form), then append via 0x49fac0 — on an empty head ([+0x10] == 0) it stores the value at +0x10 (listappend2.txt 0x49fb0d).
- CONCLUSION: for a fresh form, whenever the ctor calls the helper (file present, gate passed, [file+0x198] != 0), the in-trace effect is exactly: **field_10 (+0x10) := effective([file+0x198])**, field_14 stays 0. This is an in-object effect on modelled fields — the fix models it. (The pruning branches act only on pre-existing list entries, which a construction-fresh form never has.)

### Global form map at 0x106dd14
- Hash map, key = form ID (u32), value = form pointer. Insert 0x880f70: on existing key, overwrites the stored value in place (0x880fdc: [node+8] = value); otherwise creates a node and increments the count at [map+0x0c]. Erase-by-key 0x899cf0 unlinks, frees the node, decrements the count, returns bool. Find (0xbea7b0 via 0x455190) returns the value or 0.

### Byte [file+0x5ac] — semantics (scan5ac2.txt, ctx5ac_*.txt)
- Writers in the file-object family: set to 1 at 0x446780 and cleared to 0 at 0x446861, bracketing one pass of a large file method that walks the file's form list at +0x19c (adjusting entries via 0x447220) and its child-file array (count +0x1a4, entries +0x1a8) — i.e. the file's form-list finalisation/compile pass. Descriptive name: **the file's compile-in-progress flag — while set, form-ID allocation and registration are suspended**.
- Other readers agree: 0x453965 (in the form-name/current-file function at 0x453960) skips its current-file step while the byte is set; 0x49e228 and 0x49e644 skip a current-file notification call (0x501140) while the byte is set.
- [+0x198] descriptive identity: the file's form-list entry pointer — the value the file registers into each newly constructed form's embedded file list (+0x10) via the helper above. Modelled as an opaque raw value plus its resolved chain tail, per the port's raw-pointer-value convention (cf. component name).

### Vtable record item
- Grep of w27 tes_form.rs @ d63275e for `db466c`/`db34b4`: NO matches — the wrong value 0xdb466c for L34's third vtable store appears only in the impl lane's STATUS prose, not in port comments/docs. Nothing to correct in code (noted here per task).
