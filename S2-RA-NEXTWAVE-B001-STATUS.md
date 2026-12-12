# S2-RA-NEXTWAVE-B001 — STATUS: COMPLETE (independent re-audit, VM-only, read-only)

- Lane: S2-RA-NEXTWAVE-B001 (STEP 2 independent re-audit of draft lane B001).
- Draft audited: branch `nextwave-b001-draft`, commits 93129f2 / 35a3f54 / e198acd,
  worktree ~/workspace/openfallout3/step2-scratch-nextwave-b001/work (NOT modified).
- Method: every implemented row compared element-by-element against its ledger
  trace in step2-scratch-nextwave-b001/traces.txt (computation-trace standard).
  Serializer tags additionally machine-checked: every CASE tag hex in the trace
  little-endian-decoded and compared with the code's tag() literals.
- Scoped tests re-run by this lane (flock -w 1800 ~/workspace/.cargo-build.lock,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in step2-scratch-ra-b001/):
  **1077 passed / 0 failed** = baseline 1013 + 64 new B001 tests, as expected.
  Tests passing does NOT cure the divergences below — several sit exactly in
  areas the new tests never assert (see per-row notes).

## Totals (80 queue rows)
- Implemented rows audited: 68 → **PASS 51 / FAIL 17**
- Partial rows: 4 — seams confirmed mostly honest, NOT flip-eligible (notes below)
- Named holds: 8 — all honestly stated, NOT flip-eligible
- **Flip-eligible: 51 rows** (exact list at the bottom)

## FAIL rows — named divergent elements (17)

| row | defect |
|---|---|
| ledger-G006.tsv:5 (tile set_arrays) | Canon `ASN m_usVertices = usVertices` has no counterpart: `set_arrays` takes no vertex-count parameter and executes `self.vertex_count = 0`. The draft test calls the separate `set_vertex_count(12)` helper and never asserts `vertex_count` after `set_arrays`, so the defect is untested. |
| ledger-G007.tsv:17 (RingAccumulator::add_value) | Canon uses TWO distinct constants: threshold `DAT_0101ffa0` and replacement `DAT_0101e2bc` in `scaled = ((double)v > DAT_0101ffa0) ? DAT_0101e2bc : v`. Code takes a single `upper_limit` parameter for both roles, silently assuming they are equal — unproven (values are address-only in the trace; this is exactly the pattern other rows were held for). The one test passes 10.0 for both roles. |
| ledger-G007.tsv:18 (cube camera) | Canon face switch has cases 1,0,3,2,4 only — **face 5 receives NO image-space pass call**. Code emits `ImageSpacePass(cube_face_rotation(face))` for every face, with face 4 and face 5 both mapped to `None`, conflating "pass without rotation" (face 4) with "no pass at all" (face 5). |
| ledger-G007.tsv:383 (blur setup) | Canon element `*((unsigned char*)second + 0x56) = 0` (second param byte clear) is mentioned in the code's doc comment but implemented nowhere — no event, no state. |
| ledger-G007.tsv:388 (HDR setup) | Slot 11: canon clears ONLY `m_bTextureFlags[2]`. Code's loop gives slot 11 `flag_index = Some(1)` plus an extra clear of [2], emitting `ClearTextureFlag(11, 1)` that canon does not perform. (All other slots verified: 7→[1], 5→[1], 12→none, 6→[1], 10→[1], 9→[1][2], 8/2/3/4→none; slot order 7,5,12,11,6,10,9,8,2,3,4 and the 64/256 copy branch are correct.) |
| ledger-G007.tsv:389 (scanline distortion) | (a) Canon builds BOTH constant blocks first, then Assign(0), Assign(1), SetEntryRanges(0), SetEntryRanges(1), then the two binds. Code interleaves: Assign(0)+SetEntryRanges(0) before block 1 is even created — event order diverges. (b) Canon releases the Pipboy texture only `IF(g_spPipboyTexture != 0)`; code pushes `ReleasePipboyTexture` unconditionally (no presence input exists). |
| ledger-G007.tsv:408 (VATS scan) | Canon `ASN pShaderParam->m_eClearFlags = 1` has no event/state in code. Slot 3's `SetSelectedMagicItem(3)` call is likewise unmodelled (mentioned in doc only). |
| ledger-G007.tsv:415 (water FFT) | Canon flag clears `param->bFlag55 = false` (param 0) and `param->bFlag56 = false` (params 2 and 3) are all missing from the event stream. (1/w, 1/h reference vector and pass wiring are correct.) |
| ledger-G011.tsv:7 (extra-data save serializer) | **8 record tags are wrong** (trace hex LE-decoded vs code): kind 14 canon "XACT" (0x54434158) vs code "XCAT"; kind 44 "XMRK" vs "XRKP"; kind 68 "XTRG" vs "XRTG"; kind 99 "XMBR" vs "XMRB"; kind 107 "XPRM" vs "XRMP"; kind 110 "XAMT"/"XAMC" vs "XMAT"/"XMAC"; kind 111 "XPRD" vs "XRDX"; kind 118 "XORD" vs "XROD". The draft STATUS claim "tag bytes were derived from the trace's hex tag constants (little-endian ASCII)" is false for these kinds — they were read in the wrong byte order. The serializer tests exercise kinds 33/37/128/59/123/114 only, none of them wrong-tag kinds. Additionally kind 49: canon writes the byte of a SEPARATELY looked-up type-49 node, or 255 if none exists; code writes `node.field_16` of the current node and implements neither the lookup nor the 255 default. |
| ledger-G012.tsv:325 (owner_check) | Branch structure scrambled vs canon. Canon: when the child-cell helper value EQUALS self value, types 0x42/0x43 return the self predicate, but types 0x3a..0x40 go through the TESObjectREFR sub-check (result = self_pred && other exists && !other_pred). Code returns `self_predicate` directly for ALL in-set types on a match (wrong for 0x3a..0x40), and instead applies a predicate combination on the NON-match branch, where canon falls back to `Matches(helperValue)`. `reference_value` is taken as a parameter and discarded. |
| ledger-G012.tsv:339 (condition_state_score) | The `double* result` out-parameter is a primary output: canon writes *result = 0 unconditionally at entry and accumulates the fallthrough score (+4/+3/+2/+1) regardless of the print flag. Code computes the score but only exposes it via `printed`, which is set solely on the print path — on the non-print path the score is silently dropped. Test only exercises the print path. |
| ledger-G012.tsv:340 (condition_actor_state_score) | Same defect as G012:339 (separate entry, own fallthrough table 5→+4 … 1→+1; table itself is correct). |
| ledger-G012.tsv:341 (condition_process_mode) | Same defect as G012:339 (mode table 0/5/6→0, 3/4→1 is correct; score dropped on non-print path). |
| ledger-G012.tsv:388 (scan_animation_weights) | Canon trace places the dispatch call `FUN_00597740(2, i, …)` INSIDE the `IF(!ctx->loaded)` block (both ENDIFs follow it): only the FIRST weight in (0,1] is ever dispatched, and the load happens in the same step. Code loads once but dispatches for EVERY qualifying weight. The draft test `anim_weight_scan` encodes the code's interpretation (3 dispatches), not the trace's. |
| ledger-G014.tsv:363 (nav variant 1) | Shared-core defect (see below). |
| ledger-G014.tsv:365 (nav variant 2) | Shared-core defect (see below). |
| ledger-G014.tsv:367 (nav variant 3) | Shared-core defect (see below). |

### Navigation shared core (G014:363/365/367) — body-identity claim VERIFIED, algorithm FAIL
The three canon traces ARE element-identical except (a) the self-check callee
(FUN_0062e7a0 / FUN_0062f690 / FUN_006321b0) and (b) string-key references
(variant 1 uses literals "_scroll_delta" / "_enabled"; variants 2/3 use
str_00e03f9c / str_00e04758). The draft's "shared core + 3 thin entries" shape
is therefore justified, and the key difference is honestly absorbed by the
pre-resolved `enabled` seam. HOWEVER the shared algorithm diverges from all
three traces: when the tile found at `current` is disabled, canon increments
(resp. decrements) `current` and, if still in range, LOOPS BACK and searches
again at the new position (the `WHILE(true)` re-search); the scan-back via
GetAt only runs when the increment overshoots `last` (resp. undershoots 0).
Code performs the increment and then only handles the overshoot case — when
still in range it returns None without re-searching. One defect, three rows.

## PASS rows (51) — verified element-by-element
All elements (condition order, iteration, assignment/call order, side effects,
constants) match the trace, with external callees as declared seams:
G001:8, G002:2, G002:3, G003:2, G003:3, G006:2, G006:3, G007:55, G007:65,
G007:81, G007:155, G007:251, G007:286 (330–338 table verified exhaustively
against the nested trace, incl. skinned/FG/VC error branch and first=false
after every branch), G007:321, G007:382, G007:392, G007:394, G007:402,
G007:405 (TV load order distort→scanlines verified reversed vs interface),
G007:409, G008:34 (500000 defaults), G008:280, G011:6, G011:31, G011:33,
G011:35, G011:37, G011:41, G011:44, G012:323, G012:334, G012:338 (field order
0x0c/0x18/0x30/0x3c/0x48/0x24), G012:346, G012:361, G012:365, G012:370,
G012:383 (mood+5), G012:387 (limits 14/16/15/0), G012:391, G012:393, G012:394,
G012:396 ('Y' gate + ANAM empty-name rule), G012:398, G012:402, G012:404,
G012:407, G012:410, G012:411, G014:357, G014:358, G016:361.

Minor notes on PASS rows (not blocking): G007:286's Add outcome does not log
the *abFirst argument value (input is caller-supplied; count/first-after are
modelled). G012:338's event encodes the field by ordinal, offsets carried in
the doc comment in trace order. G012:396's trace loop-nesting is garbled in
the ledger; the draft's per-chunk dispatch reading is the only sensible one
and matches every case body.

## Partials (4) — NOT flip-eligible; seam honesty
- G007:230 (shader manager): held remainder (texture registration sequence)
  honestly named. Caveats on the "implemented" part: face 3's vector
  assignment in code ((col-64, 64-row, -64)) contradicts the trace's literal
  v listing (-64, 64-row, col-64) and rests only on the trace's parenthetical
  "(x=col-64 written last)" — ambiguous, unproven; DEFAULT_TEXTURE_FILLS
  asserts alpha 0 for the normal/black textures where canon writes only
  3 bytes per pixel (alpha not in trace).
- G007:338 (debug shader): draw-loop seam honestly named. Caveat:
  `Second(1.0f, ratio)` is interpreted as max(1, ratio); if Second is min,
  `vertical` diverges for ratio > 1 — unproven either way from the trace.
- G007:369 (geometry decal): colours and power_of_ten verified. Caveat: the
  h[0] = 1-pw and h[1] = unk28 writes are part of the canon body but are
  neither implemented nor explicitly named in the draft's seam list.
- G014:266 (pathfinding): all 5 early exits (InlineLength distances) and
  path_total_distance verified against the trace; A*/funnel middle is an
  honestly named seam. Caveat: the pre-amble infos-collection loop is not
  modelled and not named in the draft STATUS.

## Holds (8) — all honestly stated, NOT flip-eligible
G012:15 (string-table contents absent from trace), G012:320 (6+ unmodelled
subsystem constructions), G012:355 (RemoveItem over unmodelled inventory;
trace nesting genuinely tangled), G012:357 (ScriptRunner — trace ENDIF
sequence is indeed unbalanced/ambiguous), G012:372 (5 cell values,
addresses only), G012:382 (HealRate — 5 float values, addresses only in the
trace), G012:389 (SpeedTree pipeline over unmodelled runtime), G012:412
(4 cell values, addresses only in the trace; the case-0/default returns are
in the trace but the row as a whole cannot pass without the values).

## Test quality
New tests use independent literals from the traces (tag bytes, codes, counts)
and never compute expectations from the implementation's own tables — with
the structural caveat that several FAIL areas are simply never asserted:
vertex_count after set_arrays (G006:5), wrong-tag serializer kinds (G011:7),
HDR slot-11 flags (G007:388), condition scores on the non-print path
(G012:339/340/341), nav re-search (G014:363/365/367), and the anim-weight
test actively encodes the non-trace interpretation (G012:388).

## Flip-eligible row list (51, ledger:line identity)
ledger-G001.tsv:8, ledger-G002.tsv:2, ledger-G002.tsv:3, ledger-G003.tsv:2,
ledger-G003.tsv:3, ledger-G006.tsv:2, ledger-G006.tsv:3, ledger-G007.tsv:55,
ledger-G007.tsv:65, ledger-G007.tsv:81, ledger-G007.tsv:155,
ledger-G007.tsv:251, ledger-G007.tsv:286, ledger-G007.tsv:321,
ledger-G007.tsv:382, ledger-G007.tsv:392, ledger-G007.tsv:394,
ledger-G007.tsv:402, ledger-G007.tsv:405, ledger-G007.tsv:409,
ledger-G008.tsv:34, ledger-G008.tsv:280, ledger-G011.tsv:6,
ledger-G011.tsv:31, ledger-G011.tsv:33, ledger-G011.tsv:35,
ledger-G011.tsv:37, ledger-G011.tsv:41, ledger-G011.tsv:44,
ledger-G012.tsv:323, ledger-G012.tsv:334, ledger-G012.tsv:338,
ledger-G012.tsv:346, ledger-G012.tsv:361, ledger-G012.tsv:365,
ledger-G012.tsv:370, ledger-G012.tsv:383, ledger-G012.tsv:387,
ledger-G012.tsv:391, ledger-G012.tsv:393, ledger-G012.tsv:394,
ledger-G012.tsv:396, ledger-G012.tsv:398, ledger-G012.tsv:402,
ledger-G012.tsv:404, ledger-G012.tsv:407, ledger-G012.tsv:410,
ledger-G012.tsv:411, ledger-G014.tsv:357, ledger-G014.tsv:358,
ledger-G016.tsv:361
