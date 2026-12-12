# S2-W2-TESCORE-FIX1 lane status

- 2026-12-05: fix lane complete. Commit **1b77ea7** on port/s2-w14
  (worktree A:\Project\openfo3-s2-w14, stacked on 26ddce4), local only,
  no push. Files changed: crates/fo3_esm/src/form_components.rs,
  crates/fo3_esm/src/form_runtime.rs (44 insertions / 13 deletions).
  NO builds/tests run (the S2-V-TESCORE re-run verifies). Each item was
  re-verified against canon (f3_decomp src/f3staging/f3blk_00440000_o2.cpp
  bodies + the verifier's binary arbitrations in S2-V-TESCORE-STATUS.md)
  before editing. Port files were pulled by scp, edited locally, sent
  back, and SHA-256-verified on the PC before commit (form_components.rs
  48798175…, form_runtime.rs 56c2cee6…).

## Named mismatches — all fixed

1. **004510d0 TESAIForm copy_fields — FIXED.** Reordered to the
   binary-proven sequence: aggression, assistance, confidence, energy,
   responsibility, mood (copied + notified only inside the source < 8
   guard), aggroRadiusBehavior, aggroRadius, services, teaches (copied
   only when ≤ 13, notified either way), maxTrainingLevel; owner notify
   (change flag 8) after every field as before. Canon cross-check: the
   decomp stand-in body copies offsets +04, +12, +05, +06, +07, +08
   (guarded <8), +13, +14, +0C, +10 (guarded ≤13), +11 in that order,
   and the verifier's binary arbitration names +12 = assistance,
   +08 = mood, +13 = aggroRadiusBehavior — the new port order matches
   both. Caller 004511e0 (AiForm::copy_from) only delegates to
   copy_fields and then copies the package list through its seam; no
   positional assumption of its own, so it stays consistent unchanged.
   The doc comment on copy_fields was updated (the <8 guard is mood's).
2. **00456390 TESFullName save tag — FIXED.** FullName::save now passes
   the literal 0x4C4C5546 to the chunk-writer seam (canon body passes
   exactly that literal; binary push immediate at 0x4563e6), replacing
   tag4(b'F',b'U',b'L',b'L') = 0x46554C4C. The other components' tags
   keep the multichar tag4 convention, as the verifier confirmed.
3. **00449210 open_file version-fixup tail — FIXED, with one disclosed
   modelling point.** Added at the end of the success path: if
   chunk_type != 0x52444548 ("HEDR") and header.version != 2.0, set
   header.version = 0.85 and re-open, returning the re-open's result.
   The tag member is the port's chunk_type (canon offset +0x258) and
   the version member is header.version (canon ctor default 0.94).
   Modelling point: canon re-opens by literal recursion, and on each
   re-entry a chunk-state refresh call (canon 00448e80, whose body is
   outside the S003 canon set available to this lane) re-reads the
   chunk state before the condition is re-evaluated; the port's open
   path does not model that refresh, so a literal self-recursion would
   never terminate in the port's state model. The port therefore
   applies the re-open exactly once (open_file delegates to a private
   worker carrying a reopened flag; the tail elements — condition,
   0.85 assignment, re-open with force=false, return its result — are
   all present in canon's order). Disclosed here and in the code
   comment at the tail. This supersedes TESCORE modelled point 3 in
   S2-W2-TESCORE-STATUS.md.

## Minor items

- **00449580 load_header flag byte-3 — FIXED.** Was: replace the file
  flags' top byte with the record flag byte 3. Now: `file_flags |=
  byte3 << 24` and the source byte is consumed
  (`current_record.flags &= 0x00ff_ffff`), matching canon
  (`flags |= flag3 << 24; flag3 = 0`). Header doc comment updated.
- **00459100 texture add empty name — FIXED.** add_texture no longer
  rejects an empty name; only the zero-texture guard remains, matching
  canon (rejects a null name pointer and a zero value only). The null
  case is unrepresentable in the port (name is a string slice), noted
  in the doc comment. Consequence: the 00459510 texture-swap copy now
  carries empty-name entries with a nonzero texture, as canon does.
- **build_file_list membership search scope — LEFT UNCHANGED
  (ambiguous against canon).** The verifier's summary says canon tests
  membership over the whole list, but the PRIMARY canon (byte-identical
  f3_decomp body of 00442330) walks the membership test AND the removal
  from the current node onward — which is exactly what the port's
  `files[index..]` search does; canon also stays on the node (and so
  re-evaluates the inserted master) when a move occurs, as the port
  does. The only residual difference is identity: canon tests the
  resolved master pointer, the port searches by master name from the
  current index (observable only with duplicate file names). Changing
  the port to a whole-list search would deviate from the decomp body,
  so per the fix-only-if-unambiguous rule this lane left it and
  records the conflict for the verifier's re-arbitration.
- **00447d60 read_chunk_data First()/Second() diagnostics — NOT
  TOUCHED, blocked.** Canon emits "MASTERFILE: First()/Second() in
  GetChunkData failed with error:…" messages; emitting them needs the
  port-wide diagnostics sink decision, which this lane must not invent.
- **0044ab80 destructible resolve unknown-owner message variant — NOT
  TOUCHED, blocked.** Same reason: the "…stage %i(%08X) on unknown
  owner." variant depends on the port-wide diagnostics sink decision.

## Scope / naming

- Nothing else changed (diff reviewed hunk-by-hunk: 3 hunks in
  form_components.rs, 3 in form_runtime.rs, all listed above).
- No decompiler identifiers in added lines (grep FUN_/DAT_/Cls_ over
  the diff = zero).
- S2-V-TESCORE re-run ready: re-audit scoped to rows 004510d0,
  004511e0, 00456390, 00449210, 00449580, 00459100 (+00459510 copy
  consequence) plus the scoped build/test suite.
