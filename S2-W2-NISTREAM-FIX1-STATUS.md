# S2-W2-NISTREAM-FIX1 STATUS

Lane: S2-W2-NISTREAM-FIX1 (fix lane, value only — no logic changes).
Worktree: A:\Project\openfo3-s2-w13 (branch port/s2-w13), stacked on f95e88b.
Spec: S2-W2-NISTREAM-RDATA-STATUS.md (binary-resolved bound values).

State: **COMPLETE — committed locally, no push, no builds/tests**
(per brief: the stacked HEAD verifies as one batch).

## Change

Commit: **fc147f6** — "STEP2 nistream.cpp fix: MIN_NIF_VERSION
0x03010000 -> 0x04020100 (binary-proven minimum bound),
MIN_USER_VERSION 0 provenance confirmed" (2 files, 5 insertions,
5 deletions).

Locations changed:

1. `crates/fo3_nif/src/stream.rs`
   - `pub const MIN_NIF_VERSION: u32 = 0x0301_0000;` →
     `pub const MIN_NIF_VERSION: u32 = 0x0402_0100;`
   - Its doc comment updated from "(3.1.0.0)" to "(4.2.1.0)" plus a
     provenance sentence (binary header-check bound stored in the
     executable's data section; adjacent maximum 0x14020007).
   - `MIN_USER_VERSION` value unchanged (0, confirmed correct); its
     doc comment gained a provenance sentence (zero-initialised bound,
     never written at runtime, check inert for unsigned values). No
     "assumed/unproven" wording existed in the file; none remains.
2. `crates/fo3_nif/src/header.rs` — this file did not use the constant;
   it carried the same assumed bound as a hardcoded literal in its
   own header reader, so the same value fix was applied there:
   - `if version < 0x0301_0000 {` → `if version < 0x0402_0100 {`
   - Version comment updated 0x03010000 → 0x04020100.

Provenance comments use no decompiler identifiers. Nothing else was
changed (verified by git diff before commit: only the 5 lines above).

## Notes

- Effect: NIF versions below 4.2.1.0 are now rejected with error 3 /
  "NIF version is too old." in both header readers, matching canon;
  the assumed bound would have wrongly accepted 3.1.0.0–4.2.0.x files.
- Editing method: ASCII-only PowerShell script staged at
  A:\Project\openfo3-re\staging\fix-nistream.ps1 (exact-match,
  count-checked replacements); scratch copy kept in
  ~/workspace/openfallout3/step2-scratch-nistream-fix1/.
- STEP2-STATUS.md per-file state section updated with one line.
