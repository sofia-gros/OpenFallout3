# S2-V-TESCORE verification status (w14, stacked HEAD 26ddce4 on 138b8f0)

- 2026-12-05: verification lane S2-V-TESCORE complete. **Verdict: NOT flipped.**
  Scoped build/test PASS, but the independent element re-audit found
  2 confirmed element mismatches in TESCOMP rows and 1 named omission
  in a TESCORE row (plus minor items below). Per protocol, rows flip
  only on full PASS, so none of the 66 covered rows (TESCORE 26 +
  TESCOMP 38 + S002 0043bd80/0043bd30) were flipped.

## Scoped build+test (PC, windowless)

- Disk before build: A: 111.85 GB free / C: 32.65 GB free (floor 30 GB each, OK).
- Worktree A:\Project\openfo3-s2-w14 @ 26ddce4, clean status; port files
  pulled by base64 transfer and SHA-256-verified against the PC originals
  (form_runtime.rs dcc70e28…, form_components.rs 76fdd160…, lib.rs f23253f6…).
- CARGO_TARGET_DIR=A:\tmp\s2t-w14 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- `cargo check -p fo3_esm`: **PASS** (exit 0; warnings only).
- `cargo test -p fo3_esm`: **PASS** — **117 passed / 0 failed / 0 ignored**
  (lib 80, environment_fixtures 9, navm_walk 1, real_character 6,
  real_effects 8, real_environment 5, real_esm 6, real_navm 2, doc 0).

## Confirmed mismatches (fix lane required)

1. **004510d0 TESAIForm field copy — positional mapping WRONG for 3 fields
   (binary-arbitrated, the TESCOMP flagged item).**
   Binary arbitration: compare 00450aa0's offset sequence in Fallout3.exe
   (04, 12, 05, 06, 07, 14, 13, 0C, 10, 11) matched to its ledger-trace
   name order gives the true layout: +04 aggression, +05 confidence,
   +06 energy, +07 responsibility, +08 mood, +0C services, +10 teaches,
   +11 maxTrainingLevel, +12 assistance, +13 aggroRadiusBehavior,
   +14 aggroRadius. Copy 004510d0's binary body copies, in order:
   +04, +12, +05, +06, +07, +08 (only if source < 8; copy AND notify
   inside the guard), +13, +14 (dword), +0C (dword), +10 (only if
   ≤ 13; notify either way), +11 — each followed by owner
   (this − 0x90) notify(8) via vtable +0x48. The port's
   `AiForm::copy_fields` instead copies: aggression ✓, then
   **aggro_radius_behavior at assistance's slot (+12)**,
   confidence ✓, energy ✓, responsibility ✓, then
   **assistance (with the <8 guard) at mood's slot (+08)** — the guard
   belongs to mood — then **mood at aggroRadiusBehavior's slot (+13)**,
   aggro_radius ✓, services ✓, teaches (≤13 guard ✓) ✓,
   max_training_level ✓. I.e. assistance / mood / aggroRadiusBehavior
   are cyclically rotated. Rows affected: 004510d0 and its caller
   004511e0. Fix: reorder copy_fields to aggression, assistance,
   confidence, energy, responsibility, mood (guard <8), 
   aggroRadiusBehavior, aggroRadius, services, teaches (guard ≤13),
   maxTrainingLevel.
2. **00456390 TESFullName save — wrong tag value.** Canon and the binary
   (push immediate at 0x4563e6) pass **0x4C4C5546** to the chunk writer
   FUN_00455560. The port's `FullName::save` passes
   `tag4(b'F',b'U',b'L',b'L')` = **0x46554C4C**. (The port's other tags
   are correct: the destructible TSED/DTSD/LDMD/TDMD/SDMD/FTSD tags use
   the multichar convention of FUN_004548c0, which canon also uses
   there; only the FullName writer takes the LE-packed literal.)
3. **00449210 TESFile open — version-fixup tail missing.** Canon tail
   (ledger trace + decomp): after the stream opens, if tag != 'HEDR'
   (0x52444548) and version != 2.0 then version = 0.85 and open_file
   re-runs recursively. Both floats binary-verified (DAT_00dbafa0 = 2.0,
   DAT_00dbaf98 = 0.85). The port has no such tail and no tag/version
   members. The TESCORE lane disclosed this in its status (modelled
   point 3) but the row cannot be verified-PASS while the element is
   absent; it is also not disclosed in the code itself.

## Minor items (recorded, not individually blocking beyond the above)

- 00449580 load_header flag remap: canon ORs the record flag byte 3
  into the file flags' top byte (`flags |= flag3 << 24; flag3 = 0`),
  the port replaces the top byte and does not consume the source byte.
  Observable only on repeated load_header calls with differing byte 3.
- 00447d60 read_chunk_data: canon emits "MASTERFILE: First()/Second()
  in GetChunkData failed with error:…" diagnostics and returns false
  on short reads; the port returns an empty Vec with no diagnostic.
  (The truncation diagnostic itself is verbatim-correct.)
- 00459100 texture add: canon guards only a null name pointer; the
  port also rejects an empty name, so a source entry with an empty
  name and nonzero texture would be dropped by the 00459510 copy.
- 0044ab80 destructible resolve: canon has an unknown-owner message
  variant ("…stage %i(%08X) on unknown owner."); the port requires an
  owner. (Leveled resolve 00457480 does model all three variants.)
- 00456190 ctor validation: the port never emits canon's
  "cFormID … is out of order." diagnostic; it is unreachable in the
  port's index-based table (type == index by construction), so no
  observable difference — recorded for completeness.
- build_file_list master hoisting: canon tests membership over the
  whole list and inserts at the current node; the port searches only
  from the current index onward and re-evaluates at the inserted
  master. Net order can differ when a master sits before the current
  file; not exercised by the scoped tests.

## Re-audit PASS scope (element-level, vs ledger-S003/S002 traces + decomp + binary)

- TESForm registry: form-type table **binary-verified** — 103 entries
  at 0x00F4A748 (stride 12: type, name ptr, code), type == index for
  all 103, port names identical; codes recomputed from names match the
  ctor's recomputation; duplicate-code diagnostic string verbatim.
  Ctor (00456190) + SetFormID inline verified against the decomp body
  (flags 8, type 0, ≤0x7ff → SetFormID(0x800), registration order).
  SetFormID: same-ID no-op, temporary (bit 14) skip, old-ID map removal
  + dynamic-ID recycle call, new-ID insert — all match.
- Dynamic IDs (S002): GetNextID 0043bd80 skip-in-use loop and Advance
  wrap `(id & 0xffffff) >= 0x7fffff → top byte kept, low = 0x800`
  match; recycle 0043bd30 all five guards match (0, top byte != 0xff,
  recycling-disabled byte at +0x5ad, id >= next, low <= 0x7ff).
- Lookups: by ID (no map → None), by editor ID (empty → None), by
  type code with 1-entry-cache-equivalent result and NONE (0) fallback
  — match (00455190 / 004551c0 / 00455100 / 00454290).
- add_file 00455d10: parent walk arbitrated from the binary
  (FUN_00447200 itself walks the +4 chain to its end, so the port's
  loop over parent_file is equivalent); master add purges non-masters
  then appends; non-master duplicate → no-op; None → remove last.
- TESFile: ctor defaults binary/trace-verified (version 0.94, next ID
  0x800, compile index 0xff, buffer 0x2800 = DAT_00F499CC at +0x22c,
  setter FUN_00447220 confirms); ctor diagnostic conditions match.
  open_file: error codes 2 / 9 / 12 and the ".tes" fallback (stem at
  first '.') match; metadata-change flag bit 1 match.
  load_header 00449580: return codes 0/2/11, CNAM/SNAM cap 512,
  DATA 8-byte append with swap, MAST append + count, HEDR swap +
  next-ID fixups (≤0x7ff → 0x800, top byte = compile index), flag
  remap bits 1/16/128, group scan (type 1 loop via advance with
  skip-ignored), loaded = (result == 2 || result == 0) — all match
  except the byte-3 note above.
  master_by_index 00446ec0 verified against its decomp body
  (index > count → none, 0 → self, else resolved[index−1], unresolved
  list → none); master_count 00446ef0, is_master 00446f00,
  resolve_masters 00447260 (case-insensitive first match, missing →
  "MASTERFILE: Missing Masterfile: %s" + false) match.
  Record/chunk reading: read_next_record_header 00447470 (master
  compile-index rewrite + 00454290 low-ID top-byte zeroing),
  advance_chunk 00447020, read_chunk_header 00448030 incl. XXXX
  extended size, read_chunk_data 00447d60 (see minor note),
  current_record_form_type 00448cc0, advance_to_next_record 00448ef0
  (skip-ignored loop conditions) match.
  close_file 004485f0: only the stream-discard part is implemented;
  the ".tes" rename/finalize part is the save lane's — disclosed in
  the lane status and in the port's code comment, not claimed.
- DataHandler build_file_list 00442330: revalidate purge (load_header
  failure → remove, close either way), "*.esm" then "*.esp" passes,
  zero-size skip, insertion (same-group + last-write-time descending
  via CompareFileTime >= 0, masters before non-masters), vanished-file
  removal, master hoisting (see minor note), final resolve-all +
  close-all, always true — match.
- TESAttributes 00451770/004517a0/004517f0: ctor all-5s, 7-byte copy
  (offset helper resolves to direct byte access), differs loop match
  (null-other case is a seam: the port takes a reference).
- TESCOMP spot-checks (8+ rows across families, all PASS except the
  two mismatches above): clip-rounds compare 0044a0f0, weight compare
  0045bfd0, value copy 0045bf30 (MarkAsModified(2)), attack-damage
  compare 00451580, AI compare 00450aa0 (incl. teaches + 32) and
  set-confidence 00450ee0, component size 00454fe0 (**uses-assigns-1
  quirk PRESENT**: `size = 1`, not `+=`), destructible compare
  0044aa60 (**canon self-comparison quirk PRESENT**: the other side's
  debris is compared against itself in canon, so the port compares no
  debris and documents why), destructible queue-loads 0044a6e0,
  destructible save 0044a890 (header/stage layout, swap field set,
  model save tags, FTSD end tag), destructible resolve 0044ab80
  (messages, type 0x2a/0x2b bound-value tail), reaction compare
  00459ac0, reaction save-size 00459ba0 (chunked → size = 6, +2,
  +8/reaction; log line with line 0x557 and the TESReactionForm.cpp
  path), reaction load 0045a1e0 (**diagnostic strings binary-verified
  verbatim** at 0x00DB6120/0x00DB60B0/0x00DB5F90/0x00DB5F08/0x00DB5EA8/
  0x00DB5E48 with line numbers 1415/1433 and path at 0x00DBDC40;
  marker 0x424C4F4B), reaction resolve 00459ea0 (message
  binary-verified at 0x00DBDC88), reaction set 0045a060 / clear
  00459e40, produce copy/compare 00459670/004596b0, full-name compare
  00456400 / copy 00456600, container copy 00452f80 + entry copy
  004525d0 + clear 00452c70, container transfer 00453150 (scripted
  per-copy flow, receipt text formats, icon type set), model copy
  00457b70 / compare 00457bb0, texture find 00458c10 (−1 never
  matches) / add 00459100 (see minor note) / clear 004590a0,
  texture-swap compare 00458fd0 / copy 00459510, leveled resolve
  00457480 (all message variants), leveled copy 004576a0 + clear
  00457330 (second-list part has no port counterpart — disclosed by
  the lane).
- Caveats (task item 5): all disclosed in lane status files, and in
  code comments where applicable — in-memory stream (code + status),
  close_file partial (code + status), group_type_code_2 = 0 (code +
  status; binary .data value at 0x00F4AB10 is 0, confirmed),
  name-sorted enumeration (code + status), next_id initial 0 and the
  GetNextID lock not modelled (status). The open_file version-fixup
  tail is disclosed in status only (see mismatch 3).
- Naming (task item 6): grep for FUN_/DAT_/Cls_ over both new files
  and lib.rs = zero, code and comments.

## Disposition

- Rows stay 関数がない未実装 / 関数あるが中身が違う (00449580,
  00442330 were divergent; the rest missing) pending a fix lane for
  the 3 named items (AI copy rotation, FullName tag, open_file tail)
  plus the minor items at the coordinator's discretion, then an
  S2-V-TESCORE re-run scoped to the changed rows (re-audit of the
  remaining rows stands).
- S2-V-TESCORE done; verification slot released.
