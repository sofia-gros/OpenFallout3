# S2-W2-BHKRIGID-RDATA STATUS

Lane: S2-W2-BHKRIGID-RDATA (VM-side, read-only). Resolves the 7 canon float
constants left as `= 0.0 // TODO(verify)` in
`crates/fo3_physics/src/bhk_rigid.rs` (commit 5133124, lane S2-W2-BHKRIGID).

State: **COMPLETE — all 7 resolved with binary evidence (2026-12-05).**
No port code edited; a fix lane applies the values.

## Evidence source

- Binary: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
  (md5 `cca1519163124089e768cfe336c416a5`, PE32, image base 0x400000;
  .rdata VA 0x00d9b000 / file off 0x999a00; .data VA 0x00f46000 / file off
  0xb44200). Identical copy confirmed in `p12-3-scratch/` (same md5).
- Canon sites: `BodyBuild::ConfigureBody` @ VA 0x008feed0 and
  `Target::FUN_00c8f080` (shape-swap) @ VA 0x00900bb0, per f3_decomp
  `src/unmapped/bhkrigidbody.cpp` (@f3 tags) and ledger G353 traces
  (`audit/chunks/ledger-G353.tsv`).
- Method: objdump disassembly of both functions; each constant's load
  instruction gives the absolute address and width (`flds` = f32,
  `fcompl` against a loaded f32 promoted = f64), then the bytes at that
  address were decoded from the file image.
- Disassembly excerpts kept in
  `~/workspace/openfallout3/step2-scratch-bhkrigid-rdata/disasm-ConfigureBody.txt`
  and `disasm-ShapeSwap.txt`.

## Resolved constants

| # | Constant (bhk_rigid.rs) | Canon DAT | Code site VA (instruction) | Data VA | Width | Raw bytes | Value |
|---|---|---|---|---|---|---|---|
| 1 | `BUILD_FIELD_D0_MAX` | DAT_00dba5c8 | 0x008fef29 `fcompl 0xdba5c8` (after `flds 0xcc(%esi)`) in ConfigureBody @0x008feed0 | 0x00dba5c8 (.rdata) | f64 | `00 00 00 a0 99 99 c9 3f` | **0.20000000298023224** (= (f64)0.2f) |
| 2 | `BUILD_FIELD_D0_CLAMP` | DAT_00e00f1c | 0x008fef36 `flds 0xe00f1c` → `fstps 0xcc(%esi)` | 0x00e00f1c (.rdata) | f32 | `9a 99 19 3e` | **0.15f** (0.15000000596046448) |
| 3 | `BUILD_FIELD_C4_LIMIT` | DAT_00dccdd8 | 0x008fef67 `fcompl 0xdccdd8` (after `flds 0xc0(%esi)`) | 0x00dccdd8 (.rdata) | f64 | `00 00 00 40 0a d7 ff 3f` | **1.9900000095367432** (= (f64)1.99f) |
| 4 | `BUILD_FIELD_C4_CLAMP` | DAT_00e34814 | 0x008fef74 `flds 0xe34814` → `fstps 0xc0(%esi)` | 0x00e34814 (.rdata) | f32 | `a4 70 fd 3f` | **1.98f** (1.9800000190734863) |
| 5 | `BUILD_AABB_EXTENT_LIMIT` | DAT_010f2a7c | 0x008ff10a `flds 0x10f2a7c` in ConfigureBody (see BSS note) | 0x010f2a7c (.data BSS slot) ← init source 0x00f49340 (.data) | f32 | `00 00 00 40` (at source 0xf49340, file off 0xb47540) | **2.0f** |
| 6 | `BUILD_SCALE_THRESHOLD` | DAT_010f2a80 | 0x008ff119 `flds 0x10f2a80` in ConfigureBody (see BSS note) | 0x010f2a80 (.data BSS slot) ← init source 0x00f4934c (.data) | f32 | `00 00 c8 41` (at source 0xf4934c, file off 0xb4754c) | **25.0f** |
| 7 | `SHAPE_SWAP_AMOUNT` | DAT_00db8b4c | 0x00900c77 `flds 0xdb8b4c` → `fstps 0x14(%esp)` in FUN_00c8f080 @0x00900bb0 | 0x00db8b4c (.rdata) | f32 | `9a 99 99 3e` | **0.3f** (0.30000001192092896) |

### BSS note for #5/#6 (evidence chain, not a guess)

DAT_010f2a7c / DAT_010f2a80 lie in the .data virtual range beyond its raw
file size (uninitialized BSS in the file image), so they carry no file
bytes. A full-binary xref scan found exactly two writes to each, both in
the initializer function @0x00438510 (ledger S002: "installs the built-in
function-pointer tables" ctor):

- 0x004385e8: `flds 0xf49340` → 0x004385f3: `fstps 0x10f2a7c`
- 0x004385d5: `flds 0xf4934c` → 0x004385db: `fstps 0x10f2a80`

The only reads are the two ConfigureBody loads above. So the runtime
values are exactly the f32s stored at the .data source addresses:
2.0 and 25.0 respectively.

## Cross-checks / plausibility

- The decomp extern declarations agree with the instruction widths:
  `extern const double DAT_00dba5c8, DAT_00dccdd8;`
  `extern const float DAT_00e00f1c, DAT_00e34814;`
  `extern float DAT_010f2a7c, DAT_010f2a80;`
  `extern float DAT_00db8b4c;`
- The 1000.0 clamp is a *separate* pair, correctly hardcoded in the port
  and NOT one of the 7: ConfigureBody @0x008fef42 loads the field at
  0xc4(%esi) (decomp `fC8`), compares `fcompl 0xdb8c48` = f64 1000.0
  (bytes `00 00 00 00 00 40 8f 40`), and stores `flds 0xdb4cd4` = f32
  1000.0 (bytes `00 00 7a 44`). The fC4 pair (#3/#4: limit 1.99, clamp
  1.98) is distinct, as the assignment warned.
- The epsilon in the first comparison also checks out: @0x008fef0b
  `flds 0xde6e70` = f32 bytes `00 00 00 34` = 1.1920928955078125e-07,
  matching the port's hardcoded epsilon.
- Magnitudes are sane: D0 range (eps, 0.2] else 0.15; C4 ceiling 1.99 →
  1.98; AABB extent limit 2.0; scale threshold 25.0; shape-swap amount
  0.3 (vs the default amount 1.0 from `fld1` @0x00900c38).
- Field-offset note for the fix lane: in the binary, the D0/C8/C4 fields
  sit at settings offsets 0xcc/0xc4/0xc0 respectively (decomp names them
  fD0/fC8/fC4); the port's named constants map by decomp name, exactly as
  in the table — no remapping needed.

## For the fix lane

Replace the seven `0.0` placeholders in bhk_rigid.rs with:
`BUILD_FIELD_D0_MAX: f64 = 0.20000000298023224` (or `(0.2f32 as f64)`),
`BUILD_FIELD_D0_CLAMP: f32 = 0.15`,
`BUILD_FIELD_C4_LIMIT: f64 = 1.9900000095367432` (or `(1.99f32 as f64)`),
`BUILD_FIELD_C4_CLAMP: f32 = 1.98`,
`BUILD_AABB_EXTENT_LIMIT: f32 = 2.0`,
`BUILD_SCALE_THRESHOLD: f32 = 25.0`,
`SHAPE_SWAP_AMOUNT: f32 = 0.3`.
