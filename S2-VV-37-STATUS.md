# S2-VV-37 STATUS — src/gamebryo2.2/corelibs/nimain/nicolor.cpp (ledger G067, 3 rows)

Lane: VV-37 (verification, step 2 / 手順⑦の②)
Started: 2026-12-07 18:14 JST
Global state at dispatch (to verify): 合格 7,567 / 残り 22,340, 完了ファイル 56/1,267, GitHub main b727ba7.

## Target rows (ledger-G067.tsv lines 6–8)
- 0083f960 — NiColor::GetFormattedString(const char*) const
- 0083f9c0 — RgbaColor::ToString(const char*)
- 0083fb40 — four-field stream write (SaveBinary-shaped), stream at context+0x250

## Canon read (f3_decomp/src/gamebryo2.2/corelibs/nimain/nicolor.cpp) — DONE
- GetFormattedString: uiLen=strlen(pPrefix); pString=_NiMalloc(uiLen+34); NiSprintf(pString, uiLen+34, "%s = (%5.3f,%5.3f,%5.3f)", pPrefix, r, g, b); return pString. Ledger trace matches canon exactly.
- ToString: uiLen=strlen(pPrefix); pString=_NiMalloc(uiLen+0x24); NiSprintf(pString, uiLen+0x24, "%s = (%5.3f,%5.3f,%5.3f,%5.3f)", pPrefix, r, g, b, a); return pString. Ledger trace matches canon exactly.
- Stream write: size=4; four times: stream re-read from *(context+0x250); written=4 (fresh local each time); stream->bytesWritten += stream->write(stream, this+{0,4,8,12}, size, &written, 1). Ledger trace matches canon exactly.

## Draft location — RESOLVED: NO DRAFT EXISTS on the VM
- Full find over ~/workspace/openfallout3 for b012_color_text.rs: no hits.
- No vm-drafts clone contains commit d7cee15 or branch claude-pilot3-b012 (checked all clones' refs + rev-parse).
- The Claude pilot3 ran on the owner's PC and was never pushed (PILOT-RESULT3.md: "No push was made by any session"). Census "drafted" mark for these 3 rows is a false positive on this side.
- => All 3 rows implemented by this lane from canon (classification b), in clone ~/workspace/openfallout3/vv-37/clone (local clone of vm-drafts/BASE @ da77641, origin re-pointed, git identity set).

## Implementation
- New module crates/fo3_gamebryo_core/src/ni_color.rs (registered in lib.rs):
  - NiColor{r,g,b}::get_formatted_string(prefix) -> String, format "{} = ({:5.3},{:5.3},{:5.3})" with f32 promoted to f64 (C varargs promotion), matching canon order: strlen -> alloc(len+34) -> sprintf -> return. Allocator internals are modernization layer; the +34 constant is recorded in the doc comment.
  - RgbaColor{r,g,b,a}::to_string(prefix), format with 4 components, +36 buffer constant recorded.
  - RgbaColor::save_binary(context): size=4 bound once; stream re-read from context before each of the 4 writes; written counter re-initialized to 4 per write; write(stream, field bytes, size, &mut written, 1) called in field order r,g,b,a; each return value added to stream.bytes_written after the call.
- Element audit: signature, variable order, call order, constants (34 / 0x24=36 / size 4 / offsets 0,4,8,12 / counter seed 4 / count 1) all match the canon bodies I read directly; ledger traces also match canon verbatim (no ledger defect).

## Classification (provisional, judged by separate re-audit lane)
- a (drafted-match): 0
- b (implemented/fixed by this lane): 3 — 0083f960, 0083f9c0, 0083fb40
- c (hold): 0

## Tests
- `cargo test -p fo3_gamebryo_core ni_color` (flock-wrapped, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under vv-37/, deleted after): **4 passed, 0 failed** (1013 other tests filtered out). Tests: canon format for both string functions, printf width pad/overflow case, stream save byte order + bytes_written total 16 + per-call assertions (size 4, counter seed 4, count 1).
- Pre-existing warnings in other modules (13, e.g. stdcall_noops fn_addr_eq) are not from this module.

## Commit
- Local commit **2aba4af** in ~/workspace/openfallout3/vv-37/clone (no push). Base da77641.

## File's role (plain)
- This file turns the engine's red/green/blue(/alpha) color values into readable text for debug/viewer display and writes a four-component color into a saved stream.

## Ledger defects
- None. All 3 ledger traces match the canon bodies verbatim. Note for coordinator: the census "drafted" status for these rows traces to a PC-only Claude pilot that was never pushed — VM-side there was no draft.


