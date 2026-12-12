# S2-RA-51 STATUS — independent re-audit of src/gamebryo2.2/corelibs/nimain/nicolor.cpp (ledger G067, 3 rows)

Lane: RA-51 (independent re-audit, step 2 / 手順⑦の②). I did NOT write this code; judged cold.
Date: 2026-12-07 (JST)
Target: VV-37 commit **2aba4af**, module `crates/fo3_gamebryo_core/src/ni_color.rs` (clone of vv-37 lineage at that commit).
Canon read directly: `f3_decomp/src/gamebryo2.2/corelibs/nimain/nicolor.cpp` (all 3 bodies). Ledger traces: `audit/chunks/ledger-G067.tsv` rows 0083f960 / 0083f9c0 / 0083fb40 — ledger traces match the canon bodies verbatim (no ledger defect).

## Verdict summary
- 0083f960 NiColor::GetFormattedString — **MISMATCH**
- 0083f9c0 RgbaColor::ToString — **MISMATCH**
- 0083fb40 RgbaColor stream save — **PASS**
- File is **1/3 flip-ready** (only 0083fb40). It does NOT enter the merge queue as 3/3.

## Row 1 — 0083f960 NiColor::GetFormattedString — MISMATCH
Elements that match:
- Order: strlen(prefix) → alloc → sprintf → return. Port: format and return the String.
- Format string verbatim: canon `"%s = (%5.3f,%5.3f,%5.3f)"` = port `"{} = ({:5.3},{:5.3},{:5.3})"` — literal text ` = (`, commas with no spaces, closing `)` all identical.
- Argument order r, g, b identical.
- f32→f64 promotion claim VERIFIED: C passes the f32 fields through varargs, where they are promoted to double for `%5.3f`; port casts each field `as f64` before formatting. Correct.
- Rust `{:5.3}` on f64 reproduces `%5.3f` width-5 minimum, 3 decimals, space padding for the finite values exercised (tests below, incl. the pad/overflow-width case 12.3456 → `12.346`).

Element that does NOT match — the buffer-size claim is wrong as stated:
- Canon uses `uiLen + 34` TWICE: as the `_NiMalloc` size AND as the second argument (destination size) to `NiSprintf(pString, uiLen + 34, ...)`. VV-37's claim "the +34 is allocator internals (modernization layer)" covers only the first use. The same constant enters the formatting call itself, so it is part of this row's computation trace, not just allocation.
- Capacity arithmetic (from the canon format string): buffer holds at most `uiLen + 33` content chars, i.e. at most **33 chars beyond the prefix**. The literal skeleton ` = (` + 2 commas + `)` is 7 chars; three minimum-width components are 15; total minimum 22 — but components wider than the minimum eat the 11 spare chars, and beyond that the bounded destination cannot contain the full string.
- Concrete divergence, measured on the port (probe test in my own clone, reverted after): r=g=b=12345.678, prefix "" → port returns `" = (12345.678,12345.678,12345.678)"`, **34 chars beyond the prefix**, one more than the canon destination capacity of 33. On the bounded reading of NiSprintf (its signature is `(char*, unsigned int size, const char*, ...)`; the size argument has no role other than destination capacity) canon's returned string is truncated and differs from the port's. On the alternative reading (NiSprintf ignores size and writes unbounded) canon overflows its own heap buffer — undefined behaviour, which the owner's rule places outside the 100% target, but then the excess-length case is precisely the case where identity cannot be certified either. Note: NiSprintf's own body (47 bytes at 0x007ff7e0, nisystem unit per build/units.json) is not reconstructed in the f3_decomp text I could read, so its exact truncation/termination behaviour could not be confirmed from canon in this audit — that uncertainty is itself enough to block a PASS, because the port implements NO bound at all and the claim that nothing game-visible hides in the size was asserted, not proven. The returned string is this function's entire output; a bound on it is game-visible by definition.
- For ordinary color values (components of modest magnitude, e.g. 0–1) the output fits and port == canon exactly. That is a conditional match, and CONDITIONAL PASS IS NOT PASS.

## Row 2 — 0083f9c0 RgbaColor::ToString — MISMATCH
Same structure, same defect:
- Matches: order strlen → alloc → sprintf → return; format verbatim `"%s = (%5.3f,%5.3f,%5.3f,%5.3f)"` = port's 4-component format; argument order r, g, b, a; f32→f64 promotion per component verified as in row 1.
- Does not match: `uiLen + 0x24` (36) is likewise passed both to `_NiMalloc` and as NiSprintf's destination size. Capacity beyond the prefix is **35 chars**; skeleton is 8 chars (` = (` + 3 commas + `)`), minimum total 28, only 7 spare.
- Concrete divergence, measured on the port: r=g=b=a=123.456, prefix "" → port returns `" = (123.456,123.456,123.456,123.456)"`, **36 chars beyond the prefix**, exceeding the canon capacity of 35. Same fork as row 1: truncated (defined, different string) if NiSprintf is bounded; heap overflow (UB, uncertifiable) if it is not. Port implements no bound. MISMATCH.

Fix direction for both rows (for the implementing lane, not done here): reproduce the bound — format, then truncate the result to the canon capacity (`prefix_len + 33` / `prefix_len + 35` content chars) the way the bounded write would, once NiSprintf's exact truncation/termination semantics are confirmed from its body at 0x007ff7e0; or obtain a coordinator ruling with NiSprintf's body as evidence.

## Row 3 — 0083fb40 RgbaColor stream save — PASS
Element-by-element against the canon body (FUN_00a698a0):
- `size = 4` bound ONCE before all writes — port: `let size: i32 = 4;` once. Match.
- Stream re-read from the context (+0x250 slot) before EACH of the 4 writes — port: each of the 4 blocks freshly borrows `&mut context.stream` from the context rather than holding one borrow across writes; the re-read element is structurally reproduced. (The write callback receives only the stream, never the context, so no traced path lets a callback swap the slot mid-save; the indirection itself is representation.)
- Counter re-seeded per write: canon declares a fresh `written = 4` in each block — port: `let mut written: i32 = 4;` in each block. Match.
- Call shape: `write(stream, field_ptr, size, &written, 1)` — port passes stream, the field's 4 little-endian bytes (fields are f32; byte content identical to the in-object bytes at offsets 0/4/8/12), size, &mut written, count 1. Match.
- Field order: offsets 0, 4, 8, 12 = r, g, b, a — port writes r, g, b, a in that order. Match.
- Accumulation: canon `stream->bytesWritten += stream->write(...)` per write, on the freshly re-read stream — port computes the return value then adds it to that same stream's `bytes_written`, per write. Match.
- Return value: void both sides. Match.
No element differs. PASS.

## My own test leg (independent clone)
- Clone: `git clone --local` from ~/workspace/openfallout3/vv-37/clone into ~/workspace/openfallout3/ra-51/clone, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set, checkout 2aba4af verified (`git log` head = 2aba4af, tree clean after probe revert).
- Command: `cargo test -p fo3_gamebryo_core ni_color` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under ra-51/, deleted after the run).
- Result: **4 passed, 0 failed** (1013 filtered out): ni_color_formatted_string_matches_canon_format, ni_color_formatted_string_pads_and_overflows_width_like_printf, rgba_color_to_string_matches_canon_format, rgba_color_save_binary_writes_each_component_in_order. The 13 warnings are the pre-existing ones in other modules (e.g. stdcall_noops fn_addr_eq), not from ni_color.
- Additional probe (temporary test in my clone only, reverted, tree clean): the two overflow inputs above, confirming the port returns the full untruncated strings (34 / 36 chars beyond prefix). The shipped test suite does not cover the capacity-bound case — its "overflow" test only exercises printf field-width overflow, which fits the buffer.
- Test leg is green, but a green test leg does not cure the row-1/2 element mismatch: the tests never probe the bound.

## Addendum (2026-12-07 18:56) — 「バグ修正済み」 rule considered, NOT applicable
Coordinator notice (owner rule 2026-12-07 18:54, widened 18:55) creates a special classification for rows whose only divergence is a canon bug. I considered it for rows 0083f960 / 0083f9c0 and do NOT propose either as a candidate, on two independent grounds:
1. The notice explicitly excludes NiSprintf-class rows ("NiSprintf-class rows are NOT eligible (the abort() model is reproducible)"). Both rows' sole divergence is the NiSprintf destination-size bound — squarely the excluded class.
2. Condition (1) also fails on my evidence: canon-origin of the truncation behaviour is not proven, because NiSprintf's body (0x007ff7e0) is not reconstructed in the f3_decomp text I could read. An unproven canon-origin cannot qualify; per the rule it is treated as a normal mismatch.
Row 0083fb40 is a plain PASS and needs no special classification. Verdicts unchanged: 1 PASS, 2 MISMATCH.

## Bottom line
1 of 3 rows PASS (0083fb40). Rows 0083f960 and 0083f9c0 are MISMATCH on the buffer-size element: the +34/+36 constants are not pure allocator internals — canon also passes them as NiSprintf's destination size, the port reproduces no bound, and measured port output exceeds the canon capacity for large-magnitude components. The file is therefore **not 3/3 flip-ready and does not enter the merge queue**; only row 0083fb40 is flip-ready. I flipped nothing.
