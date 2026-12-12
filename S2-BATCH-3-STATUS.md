# S2-BATCH-3 STATUS — PC build/test-only batch (slot 1)

Lane: S2-BATCH-3 (PC build/test only; NO code fixes). CARGO_BUILD_JOBS=5,
cargo = C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR
per worktree (A:\tmp\s2t-wNN). Script staged ASCII-only at
A:\Project\openfo3-re\staging\s2-batch3-run.ps1 (SHA-256 verified
85f40bfd…a6886e on PC = VM copy); main log
A:\Project\openfo3-re\staging\s2-batch3-log.txt; per-crate logs
s2-batch3-{check,test}-wNN-<crate>.log in the same staging folder.

## Telemetry (overnight safety mode)

- BEFORE first build: memory used 27.9%, commit charge
  12,556,208 KB / 34,523,604 KB, GPU temp 39.07 C / power [N/A as
  reported by nvidia-smi] / util 0% / 1061 MiB, disk A: 105.04 GB
  free / C: 32.63 GB free (floor 30 GB each — OK).
- MID-batch (after item 1): memory used 28.1%, commit charge
  12,609,996 KB / 34,523,604 KB, GPU temp 39.04 C / util 0% /
  1061 MiB, disk A: 105.04 GB / C: 32.63 GB.
- END: memory used 28.2%, commit 12,607,828 KB, GPU temp 39.07 C /
  util 0%, disk A: 104.90 GB / C: 32.63 GB.
- No ANOMALY (no WHEA / driver reset / job dying oddly observed).

## Item 1 — NIOBJECTNET (w17 @ a9b429e, crate fo3_gamebryo_core)

- HEAD verified: a9b429e84343d47716c9e8efb5f1389810c4dfec, tree clean.
- Records: re-audit PASS S2-RA-NIOBJECTNET-R; VM check PASS
  S2-CK-BATCH-E; first verification S2-V-NIOBJECTNET (PASS on all
  rows except the 2 FIX1 rows, since re-audited PASS).
- `cargo check -p fo3_gamebryo_core` exit 0.
- `cargo test -p fo3_gamebryo_core` exit 0 — 4 passed / 0 failed /
  0 ignored (+ 0 doc-tests).
- **FLIPPED to verified-PASS: 58 rows** (56 missing + 2 divergent:
  niobjectnet 17 miss + 1 div, niextradata 10 miss, nistringextradata
  6 miss + 1 div, nibinaryextradata 6 miss, niswitchstringextradata
  9 miss, nistringsextradata 8 miss; incl. fixed rows 00824d10 and
  0085f7b0). **Plus 2 rows flipped to modernization-confirmed**
  (007289e0 RTTI Check forwarding thunk; 00557f30 deleting-destructor
  shell — both spot-checked HOLD in S2-V-NIOBJECTNET; not counted in
  the PASS total, per the G145 precedent).

## Item 2 — NIGEOMETRYDATA (w28 @ 796eb30, crate fo3_gamebryo_core)

- HEAD verified: 796eb304558be4ea922f71b5a51bdd9cf43d201b, tree clean.
- Records: re-audit PASS S2-RA-NIGEOMETRYDATA-R (all 4 FIX1 items);
  first verification S2-V-NIGEOMETRYDATA (texturing 35/35 PASS,
  geometry 26/29 with the 3 divergences FIX1 fixed); VM check PASS
  S2-CK-BATCH-C.
- `cargo check -p fo3_gamebryo_core` exit 0.
- `cargo test -p fo3_gamebryo_core` exit 0 — 4 passed / 0 failed /
  0 ignored (+ 0 doc-tests).
- **FLIPPED to verified-PASS: 64 rows** (nigeometrydata 29 missing +
  nitexturingproperty 35 missing).

## Item 3 — NISKIN (w29 @ 7d2e099, crates fo3_gamebryo_core + fo3_nif)

- HEAD verified: 7d2e09983b5a91dc4ce944dee882cc7dbec1b711, tree clean.
- Records: re-audit PASS S2-RA-NISKIN (divergent 2/2 element-exact,
  54 missing existence-mapped, 17 deep spot-checks PASS; modelled
  items listed in that record do NOT block PASS); VM check PASS
  S2-CK-BATCH-B2 (both crates). The 3 modernization rows (2
  niskinpartition + 1 nigeometry) were NOT claimed by the re-audit
  and are NOT flipped.
- `cargo check -p fo3_gamebryo_core` exit 0; `cargo check -p fo3_nif`
  exit 0.
- `cargo test -p fo3_gamebryo_core` exit 0 — 4 passed / 0 failed;
  `cargo test -p fo3_nif` exit 0 — 3 passed / 0 failed / 0 ignored.
- **FLIPPED to verified-PASS: 56 rows** (niskinpartition 32 missing +
  1 divergent; nigeometry 22 missing + 1 divergent).

## Totals

- Batch flips: 178 PASS rows (58 + 64 + 56) + 2 modernization-confirmed.
- Step-2 PASS flips: 225 → **403** (the ledger stood at 225 when this
  batch flipped — a concurrent lane had re-flipped TESOBJREFR 38 after
  the 187 snapshot this lane started from). PC slot released.
