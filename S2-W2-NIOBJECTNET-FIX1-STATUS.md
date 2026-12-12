# S2-W2-NIOBJECTNET-FIX1 status — fix lane for the 2 S2-V-NIOBJECTNET mismatches

- Lane: S2-W2-NIOBJECTNET-FIX1 (code fixes only; NO builds/tests — the
  S2-V-NIOBJECTNET re-run verifies the changed rows).
- Worktree: A:\Project\openfo3-s2-w17 (branch port/s2-w17), stacked on
  b109fdc (verified HEAD + clean tree before edits).
- Commit: **a9b429e** (local only, no push) — 2 files changed,
  20 insertions / 6 deletions; tree clean after commit. SHA-256 of both
  edited files verified identical between the staged VM copies and the
  PC worktree before commit; full `git diff` reviewed — exactly the 3
  intended changes, nothing else.
- Canon verification FIRST (f3_decomp PRIMARY + ledgers G068/G069 as
  check), before any edit:
  - LoadBinary 00824d10: f3_decomp niobjectnet.cpp
    NiObjectNET::LoadBinary (@fnv 0x00a5c080) — name gate
    <0x14010001 fixed-string / else table entry; version <0x0500000B:
    ResetStreamState twice, no count read; ELSE: ReadUnsignedInteger
    THEN ResetStreamState. Ledger-G068 row 00824d10 trace identical,
    and its difference note explicitly lists the port's
    `num_extra > 4096` error return as a port addition canon does not
    have.
  - NiSwitchStringExtraData SaveBinary 0085f7b0: f3_decomp
    niswitchstringextradata.cpp body @fnv 0x00a939d0 — base save call,
    then the entry-count field, then one per-entry stream call, then
    the trailing field. The per-entry callee was verified in
    f3_decomp nistream.cpp (@fnv 0x00a64160): it writes the string
    length (0 for null) followed by the string bytes when non-zero —
    i.e. the stream-string write, matching the port's existing
    serialize pattern (length + bytes, 0 for a null entry). The
    trailing field is the class's +0x14 field (the switch index in
    the port model, read back by switch_load_binary). Ledger-G069 row
    0085f7b0 trace matches the same element order.

## Per-item disposition

1. **LoadBinary 00824d10 (a) — DONE.** Runtime
   `NiObjectNet::load_binary` (crates/fo3_gamebryo_core/src/
   extra_data.rs): added the missing trailing
   `stream.reset_stream_state()` on the >= 0x0500000b path, after the
   count read (`stream.link_id_count = stream.read_u32();`). The
   <0x0500000b path (two resets, no count read) and the name gate were
   already correct and are untouched.
2. **LoadBinary 00824d10 (b) — DONE.** fo3_nif
   `NiObjectNET::read_with_version` (crates/fo3_nif/src/blocks/
   node.rs): removed the port-only `num_extra > 4096` error return
   (6 lines). The other 4096 guards in that file (num_properties /
   num_effects, different functions) are untouched, per assignment.
3. **NiSwitchStringExtraData SaveBinary 0085f7b0 — DONE.** New
   `ExtraData::switch_save_binary` in
   crates/fo3_gamebryo_core/src/extra_data.rs, placed directly after
   `switch_load_binary` and following the file's existing save
   patterns (cf. text_list_save_binary): base save
   (`self.save_binary(stream)`), then the entry-count field
   (`write_u32(count)`), then one stream-string write per entry
   (Some -> serialize_string, None -> write_u32(0), the null encoding
   the canon per-entry writer uses), then the trailing field
   (`write_u32(index as u32)`). Element-for-element the canon order:
   base save + count + per-entry write + trailing field.

- Naming: no decompiler identifiers in any added line (grep clean).
- No builds/tests run in this lane (per assignment); S2-V-NIOBJECTNET
  re-run (re-audit scoped to rows 00824d10 and 0085f7b0) is next.
