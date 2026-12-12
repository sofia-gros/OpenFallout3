# S2-GEN-S001-SL1-IMPL — STATUS

Lane: S2-GEN-S001-SL1-IMPL (PC-side via ssh-pc.sh, windowless)
Started: 2026-12-05 16:55 JST
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27
HEAD verified before starting: **d4b9d74bc7a62b799da742ecbf34515bf8fdfc62** (GEN-S001-STRICT-CTOR cap), `git status --porcelain` empty (clean tree). Target: crates/fo3_gamebryo_core/src/extra_data.rs. Private target dir A:\tmp\s2t-w27.
EXE: VM copy playercam-work/Fallout3.exe, MD5 re-verified this lane: cca1519163124089e768cfe336c416a5 ✓.
Spec: S2-GEN-S001-PAIRS-ANALYSIS-STATUS.md §2/§3 SL-1 (24 rows, extra-list getters).

## Stage 0 — candidate list (BEFORE coding)

All 24 SL-1 rows: CURRENT ledger verdict (audit/chunks/ledger-S001.tsv) = **関数がない未実装** for every row. Tree grep basis: w27 @ d4b9d74 extra_data.rs full fn census (`pub fn` list) — landed getter seams are `field_for_type_<t>_at_dword_<n>` (u32, absent→0), `field_ref_for_type_<t>_at_dword_0` (&mut form), `entry_for_type_<t>`, `get_extra_data`. None of the 24 rows' (type, offset, default-kind) combinations exists in the tree (per-row "absent" below). STRICT-CTOR dedupe: its 27 rows (commit d4b9d74) are all ctor VAs 0x00409530/0x00409e60/0x0041cf10…0x0041f380 — **zero overlap** with the SL-1 getter VAs (all 0x0040a…–0x0040e…); no SL-1 row is excluded on that ground. No other exclusions.

Payload offsets below are raw entry offsets (payload base = entry+0xC = payload dword 0 in the BsExtraData model). Displacements re-pinned from the binary by this lane (Stage 1) — see skeleton section.

| # | VA | ledger line | type | read | absent default | tree grep |
|---|---|---|---|---|---|---|
| R6-1 | 0x0040ac20 | L287 | 0x25 (37) | f32 @+0xC | shared pointee f32 = **-1.0** (bits 0xBF800000, read from exe data this lane) | absent |
| R6-2 | 0x0040aca0 | L292 | 0x28 (40) | f32 @+0xC | shared pointee -1.0 | absent |
| R6-3 | 0x0040bb50 | L348 | 0x56 (86) | f32 @+0xC | shared pointee -1.0 | absent |
| R6-4 | 0x0040cc20 | L412 | 0x54 (84) | f32 @+0x14 | shared pointee -1.0 | absent |
| R42-1 | 0x0040ad20 | L296 | 0x30 (48) | f32 @+0xC | 1.0 (fld1) | absent |
| R42-2 | 0x0040bb30 | L347 | 0x7A (122) | f32 @+0xC | 1.0 (fld1) | absent |
| R21-1 | 0x0040d5b0 | L446 | 0x43 (67) | f32 @+0xC | 0.0 (fldz) | absent |
| R21-2 | 0x0040dc00 | L459 | 0x5C (92) | f32 @+0xC | 0.0 (fldz) | absent |
| R21-3 | 0x0040dca0 | L461 | 0x5D (93) | f32 @+0xC | 0.0 (fldz) | absent |
| R7-1 | 0x0040ac40 | L288 | 0x26 (38) | u8 @+0xC | 0 | absent |
| R7-2 | 0x0040be30 | L366 | 0x19 (25) | u8 @+0x18 | 0 | absent |
| R7-3 | 0x0040be70 | L368 | 0x19 (25) | u8 @+0x19 | 0 | absent |
| R7-4 | 0x0040be90 | L369 | 0x19 (25) | u8 @+0x1A | 0 | absent |
| R41-1 | 0x0040ac00 | L286 | 0x23 (35) | i32 @+0xC | -1 | absent |
| R41-2 | 0x0040c2a0 | L378 | 0x2F (47) | i32 @+0xC | -1 | absent |
| R20-1 | 0x0040c5d0 | L391 | 0x39 (57) | u32 @+0xC | 0 | absent |
| R20-2 | 0x0040e6b0 | L502 | 0x75 (117) | u32 @+0x10 | 0 | absent |
| R20-3 | 0x0040e6d0 | L503 | 0x75 (117) | u32 @+0xC | 0 | absent |
| R43-1 | 0x0040af10 | L306 | 0x31 (49) | u8 @+0xC | 0xFF | absent |
| R43-2 | 0x0040bc20 | L354 | 0x50 (80) | u8 @+0xD | 0xFF | absent |
| R44-1 | 0x0040af30 | L307 | 0x18 (24) | payload addr @+0xC | null | absent (only &mut form landed) |
| R44-2 | 0x0040e710 | L506 | 0x7E (126) | payload addr @+0xC | null | absent (only &mut form landed) |
| R49-1 | 0x0040c550 | L387 | 0x37 (55) | bit 1 of u8 @+0x10 | 0 | absent |
| R49-2 | 0x0040c570 | L388 | 0x37 (55) | bit 2 of u8 @+0x10 | 0 | absent |

**Implementable: 24 / 24. Exclusions: none.**

## Stage 1 — exe re-pin (this lane, capstone, boundary = ret)

All 24 bodies re-disassembled from the real exe; every row = `push <type>; call 0x0040a4c0 (GetByType)` then the per-group tail. Analysis pins confirmed on every row; no divergences found.

- **R6**: present → `fld dword [eax+disp]`; absent → `fld dword [0x00db38b8]`. This lane read the pointee from exe data: **-1.0f (0xBF800000)** — modelled as a named shared-default constant, not a per-row literal.
- **R42**: same shape, absent → `fld1`. **R21**: absent → `fldz`.
- **R7**: present → `mov al, byte [eax+disp]`; absent → `xor al,al` tail.
- **R41**: present → `mov eax, dword [eax+0xC]`; absent → `or eax,0xffffffff` (-1).
- **R20**: push esi / xor esi,esi prologue form; present → `mov eax, dword [eax+disp]`; absent → esi (0).
- **R43**: jne form; absent → `or al,0xff`; present → `mov al, byte [eax+disp]`.
- **R44**: absent → return eax unchanged (null); present → `add eax,0xc` (payload address).
- **R49**: present → `mov al, byte [eax+0x10]; shr al,<shift>; and al,1`; absent → `xor al,al`.

Model plan (BsExtraData model, established seams): reuse `get_extra_data` + `field_dword_or_zero` (R20). NEW helpers where the trace genuinely differs: `BsExtraData::payload_byte` (byte extraction from the containing payload dword — no landed byte read exists), float getter with per-group default (pointee -1.0 / 1.0 / 0.0), byte getter with default 0 vs 0xFF (distinct helpers so the default kind is in the trace), dword getter returning i32 with -1 default, shared-ref payload getter (`Option<&u32>`, the & form of the landed &mut `field_ref_or_none`), bit-of-byte getter.

## Implementation

One file changed: crates/fo3_gamebryo_core/src/extra_data.rs, **+384 lines, insertions only**. New seams (each named for the trace difference that forced it):

- `BsExtraData::payload_byte` (NEW primitive: byte extraction from the containing payload dword, little-endian — no landed byte read existed) and `BsExtraData::payload_dword_ref` (shared-ref payload access).
- `ExtraDataList::float_field_or` + `SHARED_FLOAT_DEFAULT` (= -1.0, exe-read): R6 rows (37/40/86 @dword 0, 84 @dword 2), R42 rows (48/122, default 1.0), R21 rows (67/92/93, default 0.0) — the three default kinds are distinct call-site arguments, so a wrong-kind default fails the tests.
- `byte_field_or`: R7 rows (38 @byte 0; 25 @bytes 12/13/14, default 0) and R43 rows (49 @byte 0, 80 @byte 1, default 0xFF — separate wrappers `byte_or_full_*` so the default kind is visible per row).
- `field_or_minus_one` (i32): R41 rows (35/47).
- R20 rows reuse the landed `field_dword_or_zero`: 57 @dword 0; 117 @dword 1 and @dword 0.
- `field_ref_shared_or_none` → `field_ref_shared_for_type_24_at_dword_0` / `_126_`: R44 rows (the shared-ref form of the landed &mut `field_ref_or_none`).
- `byte_bit_or_zero` → `flag_bit_1_for_type_55` / `flag_bit_2_for_type_55`: R49 rows (byte @+0x10, shifts 1/2).

Naming: descriptive only; no decompiler identifiers, no canon addresses in code or comments.

## Verify

- Telemetry before the run: RAM free 20.6 / 31.9 GB, A: free 96.6 GB, C: free 30.9 GB (nothing written to C:), GPU 37 C.
- PC process check immediately before the test run and before committing: no cargo/rustc processes running (both checks empty).
- `cargo check -p fo3_gamebryo_core` OK; `cargo test -p fo3_gamebryo_core` (CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-w27): **90 passed / 0 failed** (baseline at d4b9d74 was 81/0; +9 new tests, all passing): float_getter_table_covers_every_row, every_float_getter_returns_planted_field_value, every_float_getter_returns_its_default_kind_when_absent, byte_getters_read_the_addressed_byte, byte_getters_with_full_default_read_and_default, minus_one_getters_return_signed_value_or_minus_one, dword_getters_for_type_117_read_both_offsets, shared_ref_getters_return_payload_reference_or_none, flag_bit_getters_extract_the_addressed_bit. Only pre-existing warnings (unused deps slotmap/thiserror).

## Stage log
- [17:0x] Stage 0 complete: HEAD/clean verified, candidate list + verdicts + tree-grep recorded (this section), STRICT-CTOR overlap = none.
- [17:0x] Stage 1 complete: all 24 skeletons re-pinned from the exe; pointee default read = -1.0f.
- Implementation + verify complete (above).
- **COMMITTED (immediately recorded, Improvement #19): f2f96d5d3b8737c023177a9e2136ad3a24f4d009** on port/s2-w27, stacked on d4b9d74bc7a62b799da742ecbf34515bf8fdfc62, local only, no push. Tree clean after commit.
  Implemented rows (24): 0x0040ac20, 0x0040aca0, 0x0040bb50, 0x0040cc20, 0x0040ad20, 0x0040bb30, 0x0040d5b0, 0x0040dc00, 0x0040dca0, 0x0040ac40, 0x0040be30, 0x0040be70, 0x0040be90, 0x0040ac00, 0x0040c2a0, 0x0040c5d0, 0x0040e6b0, 0x0040e6d0, 0x0040af10, 0x0040bc20, 0x0040af30, 0x0040e710, 0x0040c550, 0x0040c570.
- No ledger edits, no flips (RA + CK + batch follow, per brief).
