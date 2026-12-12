# S2-BATCH-26-NISTREAM-IMPL — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-26-NISTREAM-IMPL (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w13, branch port/s2-w13
- HEAD verified before build: da8c8fe2b5566fe603ea1114d19223ce4f0f04ff
  (git rev-parse HEAD matches required commit; git branch --show-current
  = port/s2-w13; git status --porcelain empty — clean tree). No abort condition.
- Crate: fo3_nif. CARGO_TARGET_DIR=A:\tmp\s2t-w13,
  CARGO_BUILD_JOBS=5, cargo = C:\Users\metal\.cargo\bin\cargo.exe,
  windowless via ssh-pc.sh. PowerShell ASCII-only scripts staged at
  A:\tmp\run-check.ps1 / A:\tmp\run-test.ps1 / A:\tmp\telemetry.ps1
  (outside project dirs; scp options inline and quoted).

## Telemetry (no ANOMALY)

- Before build: memory used 29.8%, commit value returned by CIM
  TotalVirtualMemorySize = 34,523,604 (KB units as returned),
  GPU temp 36.56 C / util 0% / 1065 MiB (nvidia-smi),
  disk A: 102.03 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 29.9%,
  commit 34,523,604, GPU temp 36.51 C / util 0% / 1065 MiB,
  disk A: 102.03 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.

## Commands and results

- `cargo check -p fo3_nif` — **exit 0** (1 pre-existing manifest warning:
  unused dependency `fo3_gamebryo_core` in crates/fo3_nif/Cargo.toml;
  Finished dev profile in 0.95s).
- `cargo test -p fo3_nif` — **exit 0**:
  - lib unittests: 3 passed / 0 failed / 0 ignored
    (test_half_to_f32, test_alpha_property_flags, test_nif_header_roundtrip)
  - doc-tests: 0 passed / 0 failed / 0 ignored
  - **Total: 3 passed / 0 failed / 0 ignored — full PASS.**

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
recorded, not claimed / residual risk / could not be isolated /
not isolated / risk named) over S2-RA-NISTREAM-IMPL-STATUS.md. Hits:
- Line 19: "**Implemented (3): PASS 3 / MISMATCH 0 / UNPROVEN 0.**" summary only.
- Line 101: "**Caveat (disclosed by the implementation lane, confirmed
  firsthand by this lane):**" — the ICF caveat for row 004031f0, stated
  in full in the record and judged in-record: the binary VA's RTTI owner
  is SettingT<GameSettingCollection> (an identical-code-folded sibling);
  the row's canon is the ledger trace, which the implementation follows
  exactly. Judged NON-BLOCKING by the RA lane; does not attach an
  unproven element to the row.
No other hits. The 005074c0 trace/binary divergence and ownership seam
are likewise stated in full in the record and judged NON-BLOCKING.
The CONFIRMED-STOPPED sections concern only the 5 out-of-scope rows.
No marker attaches an unproven element to any of the 3 in-scope rows.

## Verification records relied on

- S2-RA-NISTREAM-IMPL-STATUS.md: PASS 3 / MISMATCH 0 / UNPROVEN 0
  (0082c310, 004031f0, 005074c0), with the two caveats disclosed and
  judged NON-BLOCKING in-record (004031f0 ICF caveat; 005074c0
  trace/binary divergence + ownership seam). The 5 stopped rows
  (00402670, 00403060, 00c68050, 00c681b0, 00c681c0) are
  CONFIRMED-STOPPED in the same record.
- S2-CK-NISTREAM-IMPL-STATUS.md: CHECK-PASS (cargo check -p fo3_nif
  exit 0, 0 errors, 0 warnings at da8c8fe).

## Flip

- Exactly 3 rows flipped to verified-PASS in STEP2-STATUS.md:
  0082c310, 004031f0, 005074c0.
- NOT flipped (stay pending CONFIRMED-STOPPED): 00402670, 00403060,
  00c68050, 00c681b0, 00c681c0.
- Totals: live totals line read at flip time = 924 standing;
  924 + 3 = **927** standing; remaining = 29,907 - 927 = **28,980**.
- STEP2-STATUS.md updated: totals line (+3 clause citing this batch,
  the RA record, the CK record, and this batch's build/test result)
  + per-file entry for the NISTREAM-IMPL flip.
- No pushes, no GitHub writes. PC slot released.
