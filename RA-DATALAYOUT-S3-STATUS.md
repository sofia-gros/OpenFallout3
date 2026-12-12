# RA-DATALAYOUT-S3 — STATUS (independent re-audit, READ-ONLY, VM only, PC untouched)

Lane: RA-DATALAYOUT-S3. Target: S2-DATALAYOUT-S3-DRAFT commit `c505c77`, branch
`datalayout-s3-draft`, worktree `~/workspace/openfallout3/step2-scratch-datalayout-s3-draft/work`
(git status clean before and after audit; nothing modified).
Governing spec: `step2-scratch-datalayout-prep/SPEC.md` §2.2/§2.4/§2.5, §3, §4, §5.
Method: my own extractor/differ (`~/workspace/openfallout3/ra-datalayout-s3/my_audit.py`, separate
code from the draft's) read the canon exe `~/workspace/openfallout3/p12-3-scratch/Fallout3.exe`,
MD5 `cca1519163124089e768cfe336c416a5` ✓ (asserted in-script), parsed the PE section table
itself, and element-diffed binary bytes against the committed port literals parsed out of the
`.rs` files. Canon-file rows were re-parsed from `f3_decomp` by my own code.

## Headline verdict

**37/40 rows PASS, 3 FAIL** (G012:417, G018:195 — same physical table, one dropped field;
G300:10 — claimed transcription never landed). 23 rows fully transcribed and reproduced
element-for-element; 8 rows PASS-as-partial (every landed element reproduced, every held
sub-element verified genuinely unlandable); 6 rows PASS-as-held-named.
The draft's census claim "3,313 transcribed elements, 0 differing" does **not** hold:
4 of the counted elements (G300:10) do not exist in the port, 1 is an overcount
(S025:816: 20 list names, not 21), and the 182 AnimData records are each missing their
9th field (75 of those fields carry the value 1 in the binary).

## Per-row table (40 rows)

| Row | Verdict | Independent evidence |
|---|---|---|
| G011:439 | PASS | My read @0xf4b250: 336 f32 bit patterns == port `VERTEX_TABLE_112X3`, 0 diffs. |
| G011:440 | PASS | My own capstone-detail scan of the FixedString ctor region @0x476920 collected exactly 54 `.rdata` string operands in order == port `BONE_NAME_GLOBALS`. |
| G011:441 | PASS | u16[12] @0xf4c6d4 = month days, u16[12] @0xf4c6ec = cumulative, u16 @0xf4c704 = 365; all == port. My disasm of the consumer @0x4750c0 references both tables as `word ptr […*2 + 0xf4c6d4/0xf4c6ec]`. |
| G012:417 | **FAIL** | Base 0xf5aca8 confirmed (at 0xf5aca0 the layout does not parse: field0 = 14558364, name field empty; at 0xf5aca8 record 0 = [0,1,0,1,-1,0,0,ptr→"DynamicIdle",…]). Fields 0–6 + name string of all 182 records == port. **But the record's 9th i32 (offset +32) is 1 in 75 of 182 records** (distribution {0:107, 1:75}, my binary read; the draft's own committed `extract_out.txt` shows the same 75 ones) — the port `AnimGroupRecord` has no such field, and the draft STATUS's record shape "[…, namePtr, 0]" is false. 75 elements lost. |
| G012:418 | PASS | 16 f32 bits @0xf4ca28 == port. |
| G012:419 | PASS | 26 name strings via ptr table @0xf4ca80 == port, in order. |
| G018:194 | PASS | 12 i32 @0xf4eb6c == port. |
| G018:195 | **FAIL** | Same physical AnimData table as G012:417 (both ledger rows name DAT_00f5aca8); same dropped 9th field. |
| G018:196 | PASS (partial) | My section arithmetic: count VA 0x107a880 and array 0x107a888 are beyond `.data` raw size (offset ≥ 0x126800) → zero-fill; port slot count 256 matches. Runtime collection is code — held part genuine. |
| G024:234 | PASS | 32 material names via ptr table @0xf79fb0 == port. |
| G024:235 | PASS | 96 f32 bits @0xf7a030 == port `MATERIAL_COLOURS`. |
| G024:236 | PASS | 8+8 f32 bits @0xf79ae8/0xf79b08 == port. |
| G068:74 | PASS (held-named) | Canon `nimath.cpp`: `g_fSinTable/g_fCosTable` filled by `InitTrigTables` with sinf/cosf (runtime-computed); `g_fTwoPi`/`g_fAngleStep` are `extern` there and a tree-wide search finds no defining assignment anywhere in `f3_decomp/src`. No byte source — hold genuine. |
| G068:190 | PASS (partial) | My parse of `nimainsdm.cpp`: 76 `FUN_00a64900(&DAT_…, handler)` calls (78 grep hits minus declaration + comment); (VA, handler) pairs == port, FUN_* handlers → "" per the no-decompiler-identifiers rule. Held class names genuine: the name globals (DAT_0109df08…) sit in the `.data` BSS tail of this build (zero-fill, runtime-constructed FixedStrings) and the shutdown-side name globals land in `.rsrc` — no mechanical route to the (global → name) pairing in this build. |
| G068:254 | PASS (partial) | My parse of `nipixelformat.cpp`: Format 18, Representation 7, Component 21, TextureTileMode 3 values (49, +NUM_COMPS) == port enums; NUM_COMPS = 4 == port; `FNV_STATIC_ASSERT(sizeof(NiPixelFormat) == 0x44)` in canon == port size 0x44. Held part genuine: the 15 named constants (kBGR888…kBUMPLUMA32, canon lines 438–452) are `extern const` declarations only — no definitions in the file; layouts are built by init code. |
| G068:400 | PASS | My parse of `nishaderconstantmap.cpp`: 161 `ShaderConstantMapEntry` entries; split by file position at the `ms_uiConstantMapEntryCount = 25` assignment (line ~555) gives 136 + 25 == declared counts == port maps, 0 diffs. |
| G070:44 | PASS | All 8 names (TEST_ALWAYS…TEST_NEVER) present as strings in the image; port order == ledger trace order. |
| G111:71 | PASS (held-named) | My section walk: 0x11b6ab0/0x11b6ab4 land in `.rsrc`; bytes there are resource data (`70fb6ea4a5b5…`), not type records. Decomp addressing does not map onto this build — hold genuine. |
| G138:3 | PASS | 256 f32 bits @0xe35180 == port (also the G296:26 friction table — same VA). |
| G296:26 | PASS (partial) | Friction table = DAT_00e35180 (G138, PASS). Default scalar @0xde6e60: **binary bits 0x7f7fffee** (repr 3.402820018375656e+38) == port bits 0x7f7fffee ✓ — but the draft STATUS's claim "f32 bits 0x7f7fffff" is wrong wording (the generator also computed the port value from a decimal literal, not from the extracted bits; the value itself is correct). Held part genuine: `hkpToiResources` in canon is filled from a runtime `limits` object (`reinterpret_cast<const hkpToiResources&>(limits)`, hkpcontinuoussimulation.cpp:9509) — struct defaults in code, no data VA. |
| G300:10 | **FAIL** | My binary reads: slots @0x10ccf7c/0x10ccf8c/0x10ccfac = 0 (`.data` BSS), slot @0xe86ec8 = **0x00a649d0** (`.rdata`) — the draft STATUS's "all zero" is false. Worse, **nothing landed**: `gen_port.py` emits no data for this row and none of the four values/addresses appears in any generated `.rs`. The 4 census elements counted for this row do not exist in the port. (The held dtor-immediate part is moot — the row's transcribed part failed first.) |
| G346:397 | PASS | 256 u8 @0x1067d80 == port permutation table; sorted == 0..255 (true permutation). |
| G346:398 | PASS | Same physical table as G346:397 (one port table, both rows). |
| G347:391 | PASS (partial) | VA list re-derived by me from the ledger trace (42 DAT_ VAs); every (VA, initial u32, section) triple == port manifest, including `.rsrc`/`.reloc` entries recorded as raw bytes with no semantic claim (S2 precedent). |
| G347:392 | PASS (partial) | Same method, 55 entries == port manifest. |
| G348:360 | PASS (partial) | Initial images: 128 B @0x10f30f0, 344 B @0x10f2f98, 43 u32 @0x10f2ee8 — all zero-fill (`.data` BSS tail, my section arithmetic) == port. Runtime fill by the selection-mask initializer is code-side — held part genuine. |
| G348:361 | PASS | The ledger trace itself carries the correction: consumer `mov 0xf7a030(,%eax,4),%edx` after `lea (%eax,%eax,2),%eax` — real VA 0xf7a030, i.e. the same physical table as G024:235 (verified there). |
| G348:362 | PASS | 64 f32 bits @0xf79d30 (32 scale pairs) + 32 f32 bits @0xf7abf8 (speed) == port. |
| G348:363 | PASS | 44 slots @0xf79e60 + 32 slots @0xf79f10: null pattern (only slot 43 null in layers) and all name strings == port. |
| G299:12 | PASS (held-named) | Ledger VA field is `-`; the trace describes type codes (2/3 = phantom, 7 = motion type) as immediates inside unnamed pair-handler functions of hkpmultithreadedsimulation.cpp — no data table, no VA. Hold genuine. |
| G301:6 | PASS (held-named) | Ledger VA field is `-`; the byte grid `m_aucByteGrid` is a member of the runtime `hkpCollisionDispatcher` object — no file-scope VA exists to extract. Hold genuine. |
| G352:309 | PASS (held-named) | My section walk: all four globals (0x126fa94/98/9c/a0) land in `.reloc`; bytes there are relocation-entry data. Tables are runtime-filled function pointers with no image source — hold genuine. |
| G353:79 | PASS (held-named) | My section walk: 0x1269210 lands in `.rsrc` (bytes are resource data, not the SkyEntry array); entries are runtime-filled by UpdateSkyEntries regardless — hold genuine. |
| S006:459 | PASS | My disasm @0x4e6d80 (section-parsed read): `movzx ecx, byte ptr [eax+4]; sub ecx, 0x2a; je …; sub ecx, 1; jne …` — the two branches are exactly tag 0x2a and tag 0x2b == port enum. |
| S007:674 | PASS | Stride 0x28 proven independently: for all 204 + 568 records the name/short/help fields are `.rdata` string pointers (0 implausible of 772×3); counts match the trace bounds (opcodes 0x100..0x1cb → 204; 0x1000..0x1237 → 568). Every record (name, short, opcode word, help, remaining 6 words) == port, 0 diffs. |
| S012:537 | PASS | My disasm of both regions @0x5ad750/0x5adc80 shows the tag byte compared against 0, 1, 2 (`cmp byte ptr [edx], 0/1/2`, `sub eax, 1` chains) == port kind enums K0/K1/K2 = 0/1/2 for both. |
| S019:428 | PASS | 27 records @0xf6f168 (name, weight f32 bits, flag) == port. |
| S019:429 | PASS | 93 u32 @0xe1a008 == port (91 point into `.text`; [3] = 0 and [4] = 0xed6790 `.rdata` are the image's own values, reproduced as-is). |
| S024:441 | PASS | VA 0x11797c4 is in the `.data` BSS tail (offset 0x1357c4 ≥ raw size 0x126800) → 60 zero bytes == port `[false; 60]`; index mapping 1001..=1060 in port. |
| S025:816 | PASS (partial) | 37 descriptor names @0xf5a5d0 (stride 16) == port; 9 shared parameter lists @0xf5a57c == port (**20 names total, not 21** — draft census overcount by 1). Held part genuine: in all 37 image records `params_count` and `params_names_ptr` are both 0 → the descriptor→list assignment exists only after the runtime initializer runs. |

## Item 1 — Scope reconciliation: CONFIRMED

Arithmetic (all counts re-derived by me from `final_groups.json`, which I re-summed:
11 groups, **286 rows, zero duplicate memberships**):

- DL-S1 (INI) = DL-INI-ROW 17 + DL-INI-REGSET 2 = **19** ✓ (SPEC §5; RA-S1 audited 19)
- DL-S2 (CONST) = DL-CONST 48 + residual {G062:208, S023:609} = **50** ✓ (RA-S2 audited 50/50)
- DL-S3 (TABLES) = DL-TABLE-NUM 17 + DL-TABLE 17 + DL-STRING 1 + DL-ENUM 2 = 37
  + residual {G348:360, G299:12, G301:6} = **40** ✓ — exactly the draft's `rows40.tsv` list.
- Remaining: DL-S4 = DL-LAYOUT-NAMED 42 + residual {G295:7, G297:14} = **44**
  (SPEC §1 names both as that group's "2 field-set rows": hkStepInfo, hkpSimulation);
  DL-S5 = DL-HAVOK-FILEDATA **45**; DL-S6 = DL-FILESCOPE-GENERIC 87 + residual
  {G349:409} = **88** (SPEC §1 names G349:409 in the FILESCOPE description).
- Residual pool = 8 rows, distributed 2 + 3 + 2 + 1, disjoint; slice total
  19 + 50 + 40 + 44 + 45 + 88 = **286** ✓. No row is in two slices.
- G348:360 naming: SPEC §1's DL-TABLE description explicitly lists "collision-layer
  pair masks (G348:360)", but `final_groups.py` filed it DL-RESIDUAL because its
  ledger name "(data) collision-layer pair masks DAT_…" matches no group pattern
  (the DL-TABLE rule requires the word "table" in the name/summary) — the draft's
  account is accurate. SPEC §1's narrative group counts (TABLE 20, CONST 50,
  LAYOUT 44, FILESCOPE 88) already include exactly these residual assignments
  (20 = 17+3, 50 = 48+2, 44 = 42+2, 88 = 87+1), which corroborates the S3 +3.
  G299:12 and G301:6 are named in no other slice's SPEC text and are not
  FILE-DATA-named rows, so DL-S3 is their only consistent home.

## Item 2 — Headline claims

- AnimData base **0xf5aca8, not 0xf5aca0: TRUE** (parse evidence in the G012:417 row
  above); 182 records: TRUE. But the record is 9 i32 with a varying 9th field — see FAIL.
- Month tables u16[12]×2 + year 365: **TRUE**, consumer disasm confirms u16 indexing.
- Script-command stride **0x28: TRUE**, 204 + 568 records, all fields verified.
- 54 bone names from the ctor scan @0x476920: **TRUE**, independently reproduced
  with capstone operand-level parsing (the draft used op-string tokenising; both
  methods yield the identical 54 in order).
- G024:235 ≡ G348:361 same physical colour table @0xf7a030: **TRUE** (the G348:361
  trace's own instruction-level correction lands on 0xf7a030).
- Census "3,313 transcribed, 0 differing": **FALSE as stated** — see headline:
  −4 phantom (G300:10), −1 overcount (S025:816), and the AnimData 9th field
  (182 values, 75 nonzero) absent from the port. Verified-identical under the
  draft's own per-record counting: 3,308, with the AnimData caveat.

## Item 3 — The 7 partial rows (9 rows incl. the G347 pair and G348:360)

Held sub-elements verified genuine for G018:196, G068:190, G068:254, G296:26,
G347:391, G347:392, G348:360, S025:816 (evidence per row in the table).
**Exception: G300:10** — its "transcribed" part is not partial, it is absent (FAIL).

## Item 4 — The 6 held-named rows: ALL CONFIRMED

G068:74 (runtime-computed sinf/cosf fill; constants extern-only, no definition in the
whole canon tree), G111:71 + G353:79 (VAs land in this build's `.rsrc` — resource
bytes, not the decomp tables), G352:309 (VAs in `.reloc`), G299:12 (type codes are
code immediates; ledger VA field `-`), G301:6 (member of the runtime dispatcher
object; ledger VA field `-`). Each reason independently verified from the binary /
ledger / canon tree, per the table above.

## Item 5 — Reproducibility: CONFIRMED

In a copied tree (`ra-datalayout-s3/repro/`) I re-ran the committed copies of all
three extractors: all three outputs are **byte-identical** (cmp) to both the committed
`tools-datalayout-s3/*.txt` and the scratch-root copies. I then re-ran `gen_port.py`
(only repointing its `S` path constant at the copy — the script hardcodes the
original scratch path) and all five generated files are **byte-identical** to the
committed ones: `fo3_gamebryo_core/src/canon_data_tables.rs`,
`fo3_physics/src/canon_data_tables.rs`, `fo3_script/src/canon_data_tables.rs`,
`fo3_esm/src/canon_form_types.rs`, `fo3_ui/src/menu_visibility_table.rs`.
Caveat (provenance, not a value error): the generator's TOI scalar is computed from
a decimal literal inside `gen_port.py`, not parsed from the extractor's bits field;
the resulting value matches the binary (0x7f7fffee), but that one constant does not
meet SPEC §3's "parsed out of the extractor output" letter.

## Item 6 — Test independence: CONFIRMED, with coverage nuances

All 26 new tests (gamebryo 12, physics 7, script 5, esm 1, ui 1 — count confirmed)
take expectations from the committed extractor outputs (`include_str!` of
`extract_out.txt` / `extract2_out.txt` / `extract_canon_out.txt`) or from independent
literals; **none computes an expectation from the generated tables under test**.
Nuances the parent should know:
- The script test diffs only `opcode_word` + the 6 rest words against extractor HEX
  for all 772 records; name/short/help strings are pinned only for records
  A[0], B[0], B[1] (+ B[567] opcode). (My audit diffed all 772×3 strings: identical.)
- The pixel-enum test spot-checks 6 values; the full 49 were diffed by my audit.
- The AnimData test compares only `fields[..7]` of each extractor line — the 9th
  field sits in the very text it parses and is ignored, which is how the G012:417
  defect passed the draft's own suite.
- The TOI test asserts the port equals the same decimal literal the generator used;
  it is consistent with the binary, but it is not an independent bits check.
- (Test-suite re-run by this lane: see addendum below.)

## Recommendation

Do not flip G012:417, G018:195, G300:10. Fixes needed in a follow-up draft lane:
(1) add the AnimData record's 9th i32 field (name it from the canon consumer code)
and regenerate; (2) land G300:10's four slot initial values (0, 0, 0, 0x00a649d0) or
reclassify the row held-named with the dtor-immediate reason covering all of it —
and correct the STATUS's "all zero" claim; (3) correct the census (3,313 → recount)
and the G296:26 bits wording (0x7f7fffee, not 0x7f7fffff).
