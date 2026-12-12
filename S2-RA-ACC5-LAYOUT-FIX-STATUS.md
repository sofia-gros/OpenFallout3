# S2-RA-ACC5-LAYOUT-FIX — independent re-audit of ai_process.rs union fix @ 698bda0

## VERDICT: PASS

The fix commit 698bda05f081f979e1b9be76ebcc085ddc597251 is exactly the union of the two lineages, for every struct in the file, with no other content change. No code changes made, no flips.

## 1. Blob identity (all three versions + base, verified two ways)
Fetched via ssh-pc.sh from A:\Project\openfo3-s2-w31 and A:\Project\openfo3-int6, transferred by direct scp (SHA-256 a.rs = 72822e05…cec13b, matching the fix lane's recorded transfer hash), LF-normalized git blob SHA-1 computed locally == `git rev-parse <commit>:crates/fo3_combat/src/ai_process.rs` on the PC for every version:
- (a) fix @ 698bda0: blob 0c3f9b30ca803095070c3ab37933db9e4ed8d765 ✓ (also == `git hash-object` of the PC-side extraction)
- (b) pre-fix w31 @ e78ad89: blob bcdac61c4ef32cbfcecf5095f03e78811d879830 ✓
- (c) int6 @ 23d1ba9: blob 12f44f22df1a45a7e7270fac9122b7dbc41d3aa1 ✓
- base @ 2062aec: blob 5772c2dc754bc3501cdb5fa67723b3c65716d741 ✓
- PC `git diff --stat e78ad89 698bda0` = 1 file, 150 insertions / 8 deletions, matching the brief.

## 2. Mechanical union check (script: ~/workspace/openfallout3/ra-acc5-layout/check.py)
Programmatic extraction of every field (name, type, computed sequential offset) for ALL 8 structs in (a)/(b)/(c). Checks per struct: every named field of (b) or (c) present in (a) at the same offset with the same type; no shared-field type/offset disagreement between (b) and (c); no extra named fields in (a); (a)'s pads exactly tile the complement of its named fields and every pad's name encodes its computed offset; (a) size == max((b),(c)) size. **Zero issues in all 8 structs.** Independent cross-check: across all three versions, 473 field/pad entries — every name-encoded offset equals its computed offset, 0 mismatches.

| Struct | named b / c / a | size b | size c | size a | result |
|---|---|---|---|---|---|
| LowProcessState | 3 / 3 / 3 | 0xb0 | 0xb0 | 0xb0 | identical in all three |
| MiddleHighProcessState | 41 / 45 / 52 | 0x23c | 0x254 | **0x254** | exact union (= max) |
| HighProcessState | 4 / 49 / 49 | 0x3ac | 0x44c | **0x44c** | (a) body == (c) body verbatim |
| CharacterState | 3 / 3 / 3 | 0x1b0 | 0x1b0 | 0x1b0 | identical |
| CreatureState | 1 / 1 / 1 | 0x1a1 | 0x1a1 | 0x1a1 | identical |
| ActorState | 6 / 1 / 6 | 0x1a0 | 0x140 | **0x1a0** | (a) body == (b) body verbatim |
| MiddleLowProcessState | 2 / 2 / 2 | 0xb8 | 0xb8 | 0xb8 | identical |
| PlayerCharacterState | 8 / 8 / 8 | 0x91c | 0x91c | 0x91c | identical |

Note on HighProcessState size: raw field-sum is 0x44a in both (a) and (c); size_of = 0x44c by repr(C) 4-byte alignment rounding — identical on both sides, and the fix lane's PC test run (42 passed) confirms the 0x44c assert. No struct required a size larger than max(b,c).

MiddleHigh sub-regions (fix lane's claim, each verified field-by-field):
- R1 0x129–0x158: (a) carries b's 0x134 u8 / 0x135 u8 / 0x148 i32 AND c's 0x138 i32 / 0x144 u8, shared 0x13c i8 once; pads 11/2/7/3/12 exactly fill the gaps. ✓
- R2 0x1a0/0x1a4: (a) keeps (b)'s decomposition (fields 0x1a0 i32, 0x1a4 i32 inside what was c's pad) — unchanged from (b), not in the (b)→(a) diff, correct since (c) has no named fields there. ✓
- R3 0x1da–0x228: (a) carries b's 0x1da u8 AND c's 0x218/0x21c/0x220 i32, shared 0x224 i32 / 0x228 u8 once each; pad_0x1db shrunk 73→61. ✓
- R4 0x229–0x254: (a) carries b's 0x234 f32 (inside c's former pad) and c's tail 0x23c f32 / 0x240 / 0x244 / 0x248 i32 / 0x24c u32 / 0x250 i32; size = c's 0x254. ✓
- HighProcessState in (a) == int6 (c) body verbatim (whitespace-normalized body comparison: True); (b) == base for High. ActorState in (a) == (b) verbatim (True); (c) == base for ActorState (True).

## 3. (b)→(a) diff classification (10 hunks, 150+/8−, exactly the git stat)
- 7 hunks inside struct definitions only: MiddleHigh R1 (2 pad resplits), R3 (1 pad resplit), R4 tail additions, HighProcessState body replacement (3 hunks).
- 3 hunks are the size asserts: MiddleHighProcessState 0x23c→0x254 at two sites (main layout test + acc5 test) and HighProcessState 0x3ac→0x44c at one site, each adding the same one-line "Union layout size" comment.
- **No accessor method, no other test, and no other content changed.** All 8 deleted lines are 5 pad lines + 3 old assert lines inside the above.

## 4. ActorState disposition — CONCUR with the fix lane
(c) == base exactly (body-verbatim verified; only field_0x13c i32, size 0x140), while (b) extends it one-sidedly with the RA-verified ACC-5 fields (0x138 u8, 0x139 u8, 0x194/0x198/0x19c i32, size 0x1a0). The union of a one-sided extension is the extended side: (a) == (b) at 0x1a0 = max(0x140, 0x1a0), the exact mirror of HighProcessState (where the union is int6's side). Shrinking (a) to 0x140 would delete proven fields. In the INT-19 merge the int6 side is unchanged from base for this struct, so git auto-takes w31's version — the correct union arrives without a conflict. Leaving ActorState untouched in the fix commit is right.

## 5. Size-assert moves / offset_of! audit (INT-13B precedent)
- The only size asserts moved are the 3 in §3, to the union sizes 0x254 / 0x44c; ActorState asserts stay 0x1a0 at both sites. Consistent with the INT-13B precedent (asserts moved to union sizes, offsets untouched).
- All 32 offset_of! asserts in (a) are byte-identical to (b)'s (proven by the §3 diff: no offset_of line appears in it). Every one asserts the value equal to the offset encoded in its field name, and §2's parser independently computed that same offset from (a)'s layout for every field — so all offset asserts in (a) still assert the canon offsets (ACC-5's asserted offsets 0x134/0x148/0x1a0/0x1a4/0x1da/0x234 and ActorState 0x138/0x194/0x19c are present in the S2-RA-GEN-ACC-5 record; the shared/ACC-2-era asserts at MiddleHigh 0xe0/0x13c/0x16c/0x1c0/0x238 and High 0x2e4/0x2e8/0x3a4/0x3a8 are unchanged from both lineages' common base content).
- The int6-side MiddleHigh/High fields that have no offset_of! assert in (a) (e.g. 0x138, 0x144, 0x218–0x220, High's 45 fields) get their asserts/accessors from the int6 side at INT-19 merge time, as the fix lane noted; their offsets in (a) are nevertheless mechanically verified in §2.

## Bottom line
PASS — 698bda0 is the exact, mechanically verified union; INT-19 can be re-run against it. Audit artifacts: ~/workspace/openfallout3/ra-acc5-layout/{a,b,c,base}.rs, check.py, ba.diff.
