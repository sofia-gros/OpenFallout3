# S2-W2-BSEXTRADATA-RDATA STATUS

Lane: S2-W2-BSEXTRADATA-RDATA (VM-side, read-only). Resolves the data debt
flagged by lane S2-W2-BSEXTRADATA (commit e941952, worktree w15) in
`crates/fo3_gamebryo_core/src/extra_data.rs`: the shared global float
`SHARED_FLOAT_DEFAULT` (placeholder 1.0) and the 5 lock-category thresholds
taken as a parameter by `lock_level_category`.

State: **COMPLETE — all 6 values resolved with binary evidence (2026-12-05).**
No port code edited; a fix lane applies the values.

## Evidence source

- Binary: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
  (md5 `cca1519163124089e768cfe336c416a5`, PE32, image base 0x400000;
  .rdata VA 0x00d9b000 / file off 0x999a00, size 0x1aa67c;
  .data VA 0x00f46000 / file off 0xb44200, raw size 0x126800 — the lock
  table below is file-backed initialized .data, not BSS).
- Canon sites: f3_decomp `src/f3staging/f3blk_00400000_o2.cpp` +
  ledger-S001 traces (`audit/chunks/ledger-S001.tsv` rows 0x0040ac20,
  0x0040bb50, 0x0040cc20, 0x0041cda0).
- Method: objdump disassembly of each canon site; the load/compare
  instruction gives the absolute data address and width; bytes decoded
  from the file image at that address.
- Disassembly excerpts kept in
  `~/workspace/openfallout3/step2-scratch-bsextradata-rdata/`
  (`disasm-0040ac20.txt`, `disasm-0040bb50.txt`, `disasm-0040cc20.txt`,
  `disasm-0041cda0.txt`, decoded values in `values.txt`).

## Resolved values

| # | Item (extra_data.rs) | Canon site VA (instruction) | Data VA | Width | Raw bytes | Value |
|---|---|---|---|---|---|---|
| 1 | `SHARED_FLOAT_DEFAULT` | 0x0040ac2f `flds 0xdb38b8` (type 0x25 getter FUN_0040ac20); 0x0040bb5f `flds 0xdb38b8` (type 0x56 getter FUN_0040bb50); 0x0040cc2f `flds 0xdb38b8` (type 0x54 getter FUN_0040cc20) | 0x00db38b8 (.rdata) | f32 | `00 00 80 bf` | **−1.0f** (bits 0xbf800000) |
| 2 | lock threshold [0] (category 0) | 0x0041cda4 `cmp 0xf47d18,%eax` in FUN_0041cda0 | 0x00f47d18 (.data) | i32 | `00 00 00 00` | **0** |
| 3 | lock threshold [1] (category 1) | 0x0041cdaf `cmp 0xf47d24,%eax` | 0x00f47d24 (.data) | i32 | `19 00 00 00` | **25** |
| 4 | lock threshold [2] (category 2) | 0x0041cdbd `cmp 0xf47d30,%eax` | 0x00f47d30 (.data) | i32 | `32 00 00 00` | **50** |
| 5 | lock threshold [3] (category 3) | 0x0041cdcb `cmp 0xf47d3c,%eax` | 0x00f47d3c (.data) | i32 | `4b 00 00 00` | **75** |
| 6 | lock threshold [4] (category 4; above → 5) | 0x0041cddb `cmp 0xf47d48,%eax` | 0x00f47d48 (.data) | i32 | `64 00 00 00` | **100** |

## Evidence details

### Shared float — same address confirmed for all three getters

- Ledger-S001 traces for all three getters end `RET DAT_00db38b8`;
  f3_decomp declares it `extern const float DAT_00db38b8`.
- Binary disassembly is identical in shape at all three sites: the getter
  calls get-by-type (0x40a4c0) with its type byte (0x25 / 0x56 / 0x54),
  returns the entry's float field when present (`flds 0xc(%eax)`, for
  0x54 `flds 0x14(%eax)`), and on the absent branch executes
  `flds 0xdb38b8` — the **same absolute address 0x00db38b8** in all three.
  `flds` proves f32 width.
- Value at 0x00db38b8 (file off 0x9b22b8): bytes `00 00 80 bf` = **−1.0f**.
  The port's placeholder was +1.0 — the canon default is **−1.0**.
- Bonus observation (not part of the debt): the type-0x28 getter
  FUN_0040aca0 (ledger-S001 row 0x0040aca0) also falls back to the same
  DAT_00db38b8 (`flds 0xdb38b8` at 0x0040acb1), so the shared default is
  used by at least one more getter than the three the lane flagged.

### Lock thresholds — a 5-entry Level table in .data

- Canon body FUN_0041cda0 @0x0041cda0 compares the input against five
  i32s at 0x00f47d18 / +0x0c / +0x18 / +0x24 / +0x30, returning 0..4 on
  `value <= threshold[i]`, else 5. The decomp's structured form
  (f3blk_00400000_o2.cpp, namespace f3m_0041ce80) shows why the stride
  is 12: the table is `Level DAT_00f47d18[5]` with
  `struct Level { int limit; int unk04; int unk08; }`, and only `.limit`
  (offset 0) is compared.
- The other two fields confirm the reading: `unk04` holds pointers into
  .rdata at the GMST name strings `iLockLevelMaxVeryEasy` (0x00db742c),
  `iLockLevelMaxEasy` (0x00db7444), `iLockLevelMaxAverage` (0x00db7458),
  `iLockLevelMaxHard` (0x00db7470), `iLockLevelMaxVeryHard` (0x00db7484)
  — matching categories 0..4 in order — and `unk08` is the shared pointer
  0x00db3a94 in all five entries. The limits 0 / 25 / 50 / 75 / 100 are
  the sane lock-level bands.
- The table's file values are the runtime values: a full-.text xref
  scan for all five limit addresses finds only reads — in FUN_0041cda0
  itself, in the index→limit getter FUN_0041cdf0 (`mov 0xf47d18,%eax`
  etc. at 0x0041ce02..0x0041ce1f), and in the stdcall variant at
  0x0041ece0 (0x0041ceea..) — and **no writes anywhere**, so nothing
  overwrites the limits at runtime.

## For the fix lane

- `SHARED_FLOAT_DEFAULT: f32 = -1.0` (replace the 1.0 placeholder).
- `lock_level_category` thresholds: `[0, 25, 50, 75, 100]` — the fix
  lane can bake these in as the canon table (the port currently takes
  them as a caller-supplied parameter).
