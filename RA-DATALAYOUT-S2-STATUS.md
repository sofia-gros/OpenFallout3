# RA-DATALAYOUT-S2 — STATUS (independent re-audit, READ-ONLY, VM only, PC untouched)

Lane: RA-DATALAYOUT-S2. Target: S2-DATALAYOUT-S2-DRAFT commit `a2e10e7`, branch `datalayout-s2-draft`,
worktree `~/workspace/openfallout3/step2-scratch-datalayout-s2-draft/work` (git status clean before and after audit; nothing modified).
Governing spec: `step2-scratch-datalayout-prep/SPEC.md` §2.3 / §3 / §4.
Method: my own extractor (`~/workspace/openfallout3/ra-datalayout-s2/my_extract.py`, separate code from the draft's)
read the canon exe `~/workspace/openfallout3/p12-3-scratch/Fallout3.exe`, MD5 `cca1519163124089e768cfe336c416a5` ✓ (asserted in-script),
parsed the PE section table itself, and element-diffed binary bytes against the committed port literals
(parsed out of the `.rs` files) and against the VA lists in the ledger traces themselves.

## Headline verdict

**50/50 rows PASS (0 FAIL).** 37 rows fully transcribed and independently reproduced byte-for-byte;
7 rows PASS-as-partial (every transcribed element reproduced; every held sub-element verified genuinely
unlandable, claim 2); 6 rows PASS-as-held-named (no byte source exists, claim 3).
Claims 4, 5, 6 all confirmed (details below, with two minor wording nuances noted, neither a value error).

## Per-row table (50 rows)

Evidence key: `bits` = my binary read of the f32/f64 bit pattern at the VA; manifest rows = every (row, VA)
8-byte entry re-read by me from the exe and diffed against the port table in `havok_file_scope_data.rs`.

| Row | Verdict | Independent evidence |
|---|---|---|
| G008:410 | PASS | My capstone disasm @0x00B27590: `cmp [0x116efb0],2; setl al; sub eax,1; and eax,0x34; add eax,0x1a` → level<2: 0+26=26; level≥2: 0x34+0x1a=78. Port constants 26 / 52 and formula match exactly. |
| G035:245 | PASS | Ledger VAs DAT_00db3698/36a0. My bits: 0x3ff0014620000000, 0x3feeb0ab20000000 = port `SHARED_*_DOUBLE_BITS`. |
| G035:246 | PASS | Adds DAT_00db36a8: my bits 0xbfe0000000000000 (-0.5) = port. |
| G046:13 | PASS | String at 0x00E0905C (.rdata) read by me: `UIPipBoyStatic` = port `RENDERED_MENU_BURST_SOUND`. |
| G046:14 | PASS | String at 0x00DBE3E4 (.rdata) read by me: `Meshes` = port `MESHES_FOLDER_NAME`. |
| G061:450 | PASS (partial) | Canon `f3_decomp/.../nifloatkey.cpp:159-167` enum NOINTERP,LINKEY,BEZKEY,TCBKEY,EULERKEY,STEPKEY = 0..5 and `:149 g_aucA26E20KeySize[0] = 8` — port `ANIMATION_KEY_TYPE_VALUES` + size 8 match. Held key-size tables verified unlandable (claim 2). |
| G062:208 | PASS (partial) | Marker bits 0xff7fffff = -FLT_MAX transcribed; `is_invalid` semantics match canon `niquattransform.inl:19-22` (scale ∧ rotate.y ∧ translate.x all == marker). Held default transform verified unlandable (claim 2). |
| G077:3 | PASS | My read @0x00DE7340 (.rdata): f64 bits 0xc7effffdc0000000 = -3.402820018375656e+38 = port `ANIMATION_WRAP_SENTINEL_DOUBLE_BITS`. (Draft found this VA by byte scan; I confirmed the bytes at that VA directly.) |
| G313:17 | PASS | Manifest 2 entries re-read & matched (0x0126efba .reloc, 0x0116d0a0 .data). |
| G313:18 | PASS | Manifest 4 entries re-read & matched. |
| G313:19 | PASS | Manifest 3 entries re-read & matched (incl. 0x01011590 → ptr to "maxSimultaneousTransitions"). |
| G313:20 | PASS | Manifest 8 entries re-read & matched. |
| G313:21 | PASS | Manifest 6 entries re-read & matched, incl. 0x01269cbc genuinely in no section (my section walk: falls between .rsrc end and .reloc start) → port `UNMAPPED_FILE_SCOPE_ADDRESSES`. |
| G313:22 | PASS | Manifest 2 entries re-read & matched (unaligned VAs 0x0126efbb taken as-is from trace). |
| G314:4 | PASS | Manifest 2 entries re-read & matched. |
| G315:3 | PASS | Manifest 1 entry re-read & matched. |
| G316:4 | PASS (partial) | Manifest 3 entries (DAT_0101e2bc/01013ea4/010d0994) re-read & matched. Symbol-only `g_tlsIdx` carries no VA in the ledger trace (verified in ledger-G316.tsv:4) — no byte source. |
| G316:5 | PASS | Manifest 11 entries re-read & matched. |
| G317:4 | PASS | Manifest 1 entry re-read & matched. |
| G317:5 | PASS (held-named) | Claim 3: ledger-G317.tsv:5 trace reads "(none named)" — verified directly. No VA, no byte source. |
| G318:6 | PASS | Manifest 12 entries re-read & matched. |
| G319:3 | PASS | Manifest 2 entries re-read & matched. |
| G320:6 | PASS | Manifest 4 entries re-read & matched. VA 0x01269168 comes from the trace's `g_unk01269168` name (ledger-G320.tsv:6, verified) — same VA the draft used; bytes at that VA (.rsrc) match port. |
| G320:7 | PASS | Manifest 6 entries re-read & matched (incl. `g_unk01269168` as above). |
| G321:11 | PASS (partial) | Manifest 13 entries re-read & matched. Symbol-only `g_tlsMemContext` carries no VA in ledger-G321.tsv:11 — no byte source. |
| G322:9 | PASS | Manifest 2 entries re-read & matched. |
| G322:10 | PASS | Manifest 1 entry re-read & matched. |
| G323:8 | PASS | Manifest 1 entry (0x0126d658, .reloc) re-read & matched; VA from trace's `g_unk0126d658` (ledger-G323.tsv:8, verified). |
| G324:10 | PASS (partial) | Manifest 3 entries re-read & matched. Symbol-only `g_hkQuadXYZMask` carries no VA in ledger-G324.tsv:10 — no byte source. |
| G325:4 | PASS | Manifest 3 entries re-read & matched. |
| G325:5 | PASS | Manifest 3 entries re-read & matched. |
| G326:9 | PASS (held-named) | Claim 3: ledger-G326.tsv:9 trace "(none named)" — verified directly. |
| G326:10 | PASS | Manifest 8 entries re-read & matched. |
| G326:11 | PASS | Manifest 3 entries re-read & matched. |
| G326:12 | PASS (held-named) | Claim 3: ledger-G326.tsv:12 trace "(none named)" — verified directly. |
| G327:10 | PASS (held-named) | Claim 3: ledger-G327.tsv:10 trace "(none named)" — verified directly. |
| G328:6 | PASS (held-named) | Claim 3: ledger-G328.tsv:6 trace "(none named)" — verified directly. |
| G329:20 | PASS (partial) | Manifest 10 entries re-read & matched. Symbol-only `g_owner, g_value, g_sink, g_S00ceccf0_fp` carry no VA in ledger-G329.tsv:20 — no byte source. |
| G329:21 | PASS | Manifest 8 entries re-read & matched. |
| G329:22 | PASS | Manifest 8 entries re-read & matched. |
| G330:17 | PASS (held-named) | Claim 3: ledger-G330.tsv:17 trace "(none named)" — verified directly. |
| G330:18 | PASS (partial) | Manifest 4 entries re-read & matched. Symbol-only `g_DCD6A0GetAgentId` carries no VA in ledger-G330.tsv:18 — no byte source. |
| S010:427 | PASS | DAT_00dc2d08: my f64 bits 0x3f70101020000000 = port `COLOUR_BYTE_SCALE_DOUBLE_BITS`. |
| S010:428 | PASS | DAT_00dcf7dc: my f32 bits 0x42480000 (50.0) = port. |
| S018:656 | PASS | DAT_00db38b8: my f32 bits 0xbf800000 (-1.0) = port. |
| S018:657 | PASS | DAT_00dc27f8: my f32 bits 0x461c4000 (10000.0) = port. |
| S018:658 | PASS | DAT_00e09584: my f32 bits 0x3f060a92 = port `THIRTY_DEGREES_F32_BITS`. Spot claim confirmed: my own parse of the trace decimal 0.5235988 to f32 yields exactly 0x3f060a92. |
| S023:609 | PASS | My section arithmetic: VA 0x0108ec68, .data offset 0x148c68 ≥ raw size 0x126800 → zero-fill; port `EVENT_TRIPLE_DEFAULT = [0,0,0]` / 12 zero bytes correct. |
| S035:502 | PASS | Same twins VAs as G035:245; bits match port. |
| S036:502 | PASS | Same twins VAs as G035:246; bits match port. |

Manifest totals (my recount): 134 (row, VA) entries across 28 rows (23 fully-transcribed + 5 partial above);
133 mapped entries in the port, all byte-identical to my binary reads, plus 1 unmapped VA correctly separated.
Section attribution in the port comments also matched my section walk for every entry.

## Claim 2 — the 7 partial rows' held sub-elements: CONFIRMED genuinely unlandable

- **G061 key-size tables**: VAs 0x011F3758 / 0x011F375E / 0x011F3764 all lie inside .rsrc
  (VA range 0x0117e000–0x01269b2c by my section walk). My reads there: [172,12,171,198,26,176],
  [86,172,3,187,137,245], [99,207,177,119,4,18] — resource bytes, not plausible key sizes. No credible byte source in this build.
- **G062 default globals**: 0x011A8400 and 0x011F3704 lie in .rsrc (my reads: garbage floats, e.g. rotate w bits 0xbc86fc82);
  0x01096B8C is .data zero-fill (offset 0x136b8c ≥ raw 0x126800) → scale would read 0.0, contradicting the marker semantics.
  Additionally, my scan found **zero .text references** to any of the three VAs in this exe — the decomp addressing does not map onto this build.
  Candidate ctors land mid-function: at 0x00494260 my disasm shows the tail of a stub that begins at 0x00494258
  (`pop ebx; pop edi; xor eax,eax; pop esi; ret 4` spanning 0x494258–0x494266, int3 padding after) — no prologue, no field stores;
  at 0x00A3FA30 the first byte pair decodes as `add [eax],al` continuing an instruction stream whose preceding bytes
  (`...c7 44 24 3c 40 00 00 00`) are a mid-function stack-store sequence — not a function entry.
  Nuance (not a defect): the canon source `niquattransform.cpp:584` reconstructs the name DAT_01096b8c as a
  `static const float = -3.402823466e+38f` in one translation unit, i.e. the *value* -FLT_MAX is source-stated for the
  scale datum — but there is no byte source at that VA in this exe, and translate/rotate have no source anywhere,
  so holding the composite default (rather than changing `NiQuatTransform::default()`) remains the correct call.
- **5 symbol-only globals** (g_tlsIdx; g_tlsMemContext; g_hkQuadXYZMask; g_owner/g_value/g_sink/g_S00ceccf0_fp;
  g_DCD6A0GetAgentId): each verified in its ledger trace as a bare name with no VA — no byte source exists to extract.

## Claim 3 — 6 held-named rows: CONFIRMED

Ledger traces for G317:5, G326:9, G326:12, G327:10, G328:6, G330:17 each read, verbatim in field 6,
"DATA file-scope globals referenced in …: (none named)" — read directly from
`audit/chunks/ledger-G317.tsv:5`, `ledger-G326.tsv:9`, `ledger-G326.tsv:12`, `ledger-G327.tsv:10`,
`ledger-G328.tsv:6`, `ledger-G330.tsv:17`. No DAT_ VA, no .text region, no datum exists. Held-named per SPEC §4 is correct.

## Claim 4 — KeyType NoInterp = 0 fix: CONFIRMED

Canon source `f3_decomp/src/gamebryo2.2/corelibs/nianimation/nifloatkey.cpp:159-167`: `enum KeyType { NOINTERP, LINKEY,
BEZKEY, TCBKEY, EULERKEY, STEPKEY }` — NOINTERP is the first enumerator = 0.
Base commit da77641 `crates/fo3_nif/src/types.rs`: `from_u32` matched 1..=5 only, so 0 fell to `Unknown(0)` — mis-map confirmed.
Commit a2e10e7: `NoInterp = 0` discriminant added and `0 => KeyType::NoInterp` arm present (types.rs:250, 262). Fix correct.

## Claim 5 — Reproducibility: CONFIRMED byte-identical

- Extractor re-run by me (`extract_consts.py <exe> <out> f3_decomp/.../nifloatkey.cpp`):
  output `~/workspace/openfallout3/ra-datalayout-s2/extract_rerun.txt` is **byte-identical** (`cmp`) to committed `extract_out.txt`.
- Generator re-run by me into a scratch root (`~/workspace/openfallout3/ra-datalayout-s2/genroot/`):
  all 5 generated modules **byte-identical** (`cmp` each) to the committed files.
- Draft worktree `git status` clean after all audit activity — nothing was modified.

## Claim 6 — Element census recount: CONFIRMED

My independent recount: scalar/string/formula elements = twins 3 + staging 5 + AF triple 1 + strings 2 +
pool formula 2 + KeyType values 6 + float-key size[0] 1 + kNegOne 1 + invalid marker 1 = **22**;
Havok manifest = **134** entries; total **156** ✓ matches the draft's census.
Differing among transcribed elements: **0** — every one of the 156 was reproduced by my own binary/canon-source
reads and matched the port literal. (Held elements are outside the transcribed census, as the draft states:
18 key-size bytes, 8 default-transform components, 8 symbol-only globals, 6 whole held-named rows.)

## Minor wording notes (not value errors, no row affected)

1. Draft STATUS says "85 unique VAs" for the manifest: my count is 86 distinct VAs including the unmapped
   0x01269cbc; 85 is the count of distinct *mapped* VAs. The entries themselves are all correct.
2. The draft's own test-suite claim (1,859 passed) was not re-run by this audit — verification here is an
   independent binary-vs-port-literal diff, which is the stronger evidence for the transcribed values;
   the cargo test result itself is taken as reported.

## Overall

**AUDIT PASS — 50/50 rows, 156/156 transcribed elements independently reproduced from the canon binary, 0 differing.**
All held/partial classifications are grounded in the binary's actual section layout and disassembly, not in trace naming.
