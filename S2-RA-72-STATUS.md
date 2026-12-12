# S2-RA-72-STATUS — independent re-audit of VV-65's 3 seam-fold fixes (RA-65 MISMATCH rows)

- Run: 2026-12-07 19:53– JST / VM only. Owner pre-authorization noted (standing 2026-11-26; reaffirmed 2026-12-07). No push, no ledger flip. This lane is NOT the implementer.
- Canon read in full: f3iso_008fb4e0_o2.cpp:45–55; hkmotionstate.cpp:86–105; hkpworldlinearcaster.cpp:29–36,63–81. VV-65 record: S2-VV-65-STATUS.md. Clone vv-65/clone @ edcd26b verified via git log/show.

## Trace findings (pre-test)
- 008fb4e0 (cparent rest.rs:147–153): seam now `info: Option<i32>` — the handle itself crosses; return 5-tuple `(first, second, resource_id, info, final_arg)`, handle at position 4. resource_id==0 → no lookup log, None; info None → None. Matches canon guards/order.
- 0090de70 (nb6_d.rs motion_state_construct): base(a) → tmp(b) → swept(b+0x30, tmp) → real store word at this+0x18 ← this+0xa0 (LE i32) into object storage, after swept init. Canon order preserved.
- 0098aaa0 (nb6_d.rs invoke_slot_handler): entries_base = m20+0x9ac in-port; pfn = word at entries_base + code*0x14 (offset 0, stride 0x14); handler called (pfn, m14, slot_addr, m20_addr, m0c, m10) = resolved pfn + canon's 5 args in canon order. Match seam still folds record-pointer arg — separate element (see final report).

## Tests (my own runs, counts read from my own log files)
- Clone: `cargo test -p fo3_physics` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=ra-72/target-clone, toolchain 1.99.1 bin on PATH) → exit 0: **232 + 1 + 2 passed, 0 failed**; `motion_state_final_store` ok, `slot_handler_dispatch` ok. Log: `~/workspace/openfallout3/ra-72/test-clone.log`. VV-65's claim confirmed exactly.
- Cparent: `cargo test` (same flock/jobs, CARGO_TARGET_DIR=ra-72/target-cparent) → exit 0: **60 passed, 0 failed**; `t_make_resource` ok. Log: `~/workspace/openfallout3/ra-72/test-cparent.log`. VV-65's claim confirmed exactly.
- Both private target dirs deleted after the runs. No FUN_/DAT_/Cls_ identifiers in the fixed port code (grep clean).

## Verdicts
- **008fb4e0: PASS — flip-ready.** Handle itself (Option<i32>) crosses the seam and lands as constructor arg 4 of 5 in canon position `(first, second, resourceId, info, finalArgument)`; null paths trace-identical: resourceId==0 → no lookup (log empty in test), returns None; info None → None, no construction. Guard order (resourceId first, then lookup/info) matches canon.
- **0090de70: PASS — flip-ready.** Final store actually performed as a real mutation: after base(a), tmp(b), swept(b+0x30, tmp) in canon order, word at this+0x18 ← this+0xa0 in the object's own storage; test reads it back at two different `this` values (0x10, 0x40), proving a computed store, not a constant pair. Caller/wiring caveats belong to other rows per brief; this row's body is complete.
- **0098aaa0: PASS — flip-ready (for the re-audited dispatch element).** Dispatch resolved in-port: entries_base = m20 + 0x9ac, stride 0x14, pfn at entry offset 0, indexed by the table code byte at index ((m18+0xd)<<5)+target_m0c; call carries exactly canon's 5 args in canon order (m14, iSlotAddr, &m_20 via m20_addr, (int)m_0c, m10) after the resolved pfn. Test pins pfn selection among 3 entries (code 2 → 0xbeef), the exact 5-tuple of args, result returned on both dispatch and gated-off paths. **Match-seam fold:** the match_test seam still receives only (m14, slot_addr) and folds canon Match's first argument (&pRecord). That is a *separate element* — a different call site (the m_08 Match vcall, upstream of and gating the dispatch) — it was RA-65's secondary note, explicitly out of VV-65's scope, and it does **not** affect this row's verdict on the dispatch defect that caused the MISMATCH. It remains an open fold the coordinator should keep tracked as its own element; it does not block flipping this row for the dispatch fix, but a whole-body ledger note should not claim the Match call itself is fully unfolded.

All 3 rows flip-ready. Ledger untouched, no push.
