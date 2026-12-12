# S2-RA-TJ — Independent re-audit of THUNK-JMP (253 rows) — STATUS
Lane: S2-RA-TJ | Subject commit e1aef79d74ff01d435b80bf250a9b8db90b3f4dd on port/s2-w119, base 6a0fa42
Auditor did NOT write the implementation. Audit standard: RULES.md 100% element-level match vs canon binary.
Started: 2026-12-06 07:41 JST | Completed: 2026-12-06

## VERDICT: 249 PASS / 4 FAIL (of 253)
The 4 FAILs share one failing element: the member-load SOURCE OPERAND. In the
binary these 4 bodies are `mov ecx, dword ptr [esp + 4]; jmp target` — they load
the first STACK argument — but the port models them as Member rows loading
`word_at(receiver + 4)`. Shape label, displacement value (4) and target are
right; the loaded word's source is a different location entirely, so the
computation trace diverges for any input where [esp+4] != [ecx_in+4].

### FAIL rows (element: member load base register — binary ESP, port ECX)
| VA | ledger | binary body (own extraction) | port model |
|---|---|---|---|
| 0x0096ce70 | ledger-G091.tsv L12 | `8b4c2404 e947fcffff` mov ecx,[esp+4]; jmp 0x0096cac0 | Member imm=4 → 0x0096cac0 |
| 0x009b4a70 | ledger-G349.tsv L232 | `8b4c2404 e9c7ffffff` mov ecx,[esp+4]; jmp 0x009b4a40 | Member imm=4 → 0x009b4a40 |
| 0x009d62f0 | ledger-G349.tsv L235 | `8b4c2404 e9a7e20000` mov ecx,[esp+4]; jmp 0x009e45a0 | Member imm=4 → 0x009e45a0 |
| 0x009f7b80 | ledger-G349.tsv L376 | `8b4c2404 e92746f1ff` mov ecx,[esp+4]; jmp 0x0090c1b0 | Member imm=4 → 0x0090c1b0 |
Root cause (upstream of the impl): the prep lane's extractor accepted any
`mov ecx, MEM` with a nonzero base register as "member", never checking
base==ECX, so the SPEC/TSV misclassified these 4 as [ecx+4] member rows and
the impl faithfully implemented the TSV. The impl's claimed "own extraction
matched SPEC 253/253" evidently used the same loose check. Fix shape for a
repair lane: these rows need a fourth shape (stack-argument load: receiver_out
= word at entry [esp+4], i.e. the caller's first stack argument) — the seam's
current signature (receiver + optional MemberObject) cannot express it; a
stack-arg input must be added, or the rows held out of TJ-4.
All 4 are TJ-4, verdict_now 関数がない未実装 (not among the 2 中身が違う rows).

## Method / evidence
- Canon exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓
  (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).
- Own extraction (scratch: step2-scratch-ra-tj/extract_mine.py + my_rows.json):
  population VAs taken from the TSV VA column only; shape/imm/target read
  solely from binary bytes (trap T1). Result: 152 plain / 58 adjustor /
  43 mov-load; every body is exactly 1 insn (plain: 5-byte E9 rel32 jmp) or
  2 insns (add/mov + E9 jmp) — no extra instructions in any of the 253.
  The ONLY anomalies in the full pass are the 4 ESP-base rows above; all other
  39 member rows are [ecx+disp] with index=0, scale=1; all 58 adjustors add
  to ECX.
- Mechanical port comparison (compare.py): port table (253 entries), the 253
  macro per-row functions, and the 253-entry THUNK_FORWARDER_FUNCTIONS array
  were all parsed and compared element-by-element (shape, immediate as u32,
  target, slice) against my binary extraction: 249 exact, 4 FAIL (above),
  0 extra/missing rows. Slice counts match (TJ-1 79 / TJ-2 73 / TJ-3 58 /
  TJ-4 43); shape counts match (152/58/43); 243 distinct targets ✓.
- Hand-verification (15 bodies, raw bytes + disasm vs port entry): plain
  0x00401850, 0x00865c00, 0x00865d90, 0x00c2b4d0; adjustor 0x00408b40 (+0x24),
  0x00550320 (0xffffff30), 0x0076ca60 (+0x7b0=1968), 0x009ecf40 (+0x20);
  member 0x00568700 ([ecx+0]), 0x006f8b80 ([ecx+0x184]), 0x00777d30
  ([ecx+0x1f4]), 0x0096ce70 ([esp+4] — the FAIL specimen); chain hops
  0x0085ff20, 0x00840210, 0x0085bfd0. 14/15 match the port exactly.

## Special-attention findings
- Row 0x00550320: PASS. Binary bytes `81c130ffffff e9b5efefff` =
  `add ecx,0xffffff30; jmp 0x0044f2e0`. Port table imm=0xffffff30, wrapping_add
  model, and TWO dedicated tests pin it (adjustor_negative_offset_row_wraps_
  downward: 0x1000 → 0x1000+0xffffff30 wrapping, target 0x0044f2e0; plus
  adjustor_offset_0xffffff30_applied_exactly). SPEC prose (all-positive range)
  was wrong, binary-first handling was correct.
- The 2 中身が違う rows (ledger-G072 L24 = 0x00865c00 → jmp 0x0083c540;
  L27 = 0x00865d90 → jmp 0x008f8830): both in the population, both plain,
  hand-verified from bytes (`e93b69fdff`, `e99b2a0900`), port entries exact.
  PASS.
- Distinct-value recount (mine, from binary): adjustor immediates = 21
  {4,8,12,24,28,32,36,40,44,64,72,136,140,148,168,184,212,244,380,1968,
  0xffffff30} ✓ impl claim; member displacements = 10 {0,4,8,28,124,156,188,
  224,388,500} ✓ impl claim (with the caveat that value 4 in the binary
  population conflates the 4 ESP rows with genuine [ecx+4] rows).

## Blast radius (seam / generic path)
- Per-row functions are macro-generated one-liners delegating to forward_one
  with the row's address literal; census tests assert fn output == forward_one
  output == table for every row, and my parse confirms all 253 fn addresses
  align with table rows in order. The generic path cannot diverge from the
  per-row path by construction + test.
- forward_one records (thunk VA, receiver_in, receiver_out, target VA)
  faithfully per shape: plain = identity; adjustor = wrapping_add(imm)
  (verified incl. u32-boundary wrap test and the negative row); member =
  loaded slot value (for genuine [ecx+disp] rows).
- Chains: all 13 chain rows re-derived from the binary; every chain
  terminates (no cycles); longest chain verified by hand from bytes:
  0x0085ff20 -jmp-> 0x00840210 -jmp-> 0x0085bfd0 -jmp-> 0x0083a2f0 (all plain,
  receiver identity through all 3 hops; 0x0083a2f0 is not a population row, so
  the chain stops there). The port's chain test for 0x0085ff20 asserts exactly
  these 3 hop records. 13 hardcoded chain tests cover all 13 chain rows.
- Caveat (modelling, not a row FAIL): forward_chain passes the SAME
  MemberObject to every hop, so a member hop after a receiver-changing hop
  loads its slot from the original modelled object rather than from the new
  receiver's memory (visible in the 0x00798b00 chain test). Within the
  opaque-slot seam design (SEAM-TJ-MEMBER) the per-hop trace elements
  (offset, target, order) are exact; the composed VALUE across a member chain
  is only as meaningful as the caller's slot model. Flagged for the seam's
  future consumers, not counted against any row.

## Test adequacy
- Reproduced on PC (private CARGO_TARGET_DIR A:\tmp\ra-tj-target, removed
  after): cargo test -p fo3_ui = 277 lib + 1 + 2 + 0 = **280 passed / 0
  failed** ✓ impl claim; --lib thunk_forwarding filter = **57 passed**,
  220 filtered out ✓ (+57 over the 220 baseline).
- 57 tests = 13 general + 21 per-immediate adjustor + 10 per-offset member +
  13 chain. The per-immediate/per-offset tests use HARDCODED row VAs,
  immediates and targets and cover every distinct binary value (21/21 and
  10/10 by my recount) — those rows are pinned against transcription error.
- GAP: the 4 census tests are self-referential — expected_out() is computed
  FROM the table entry under test, so the census pins fn↔table↔seam
  consistency for all 253 rows but would NOT fail if a non-representative
  row's table target/immediate were transcribed wrong (e.g. two same-shape
  rows' targets swapped). Rows pinned by hardcoded expectations: the 31
  per-value representatives + 24 distinct rows appearing in chain tests +
  the negative row ≈ 54 rows; the remaining ~199 rows rely on the census's
  internal consistency plus family counts (152/58/43, 243 distinct targets).
  This audit's mechanical binary comparison supplies the missing check for
  the current table (249 exact), but the test suite alone does not meet the
  "any single wrong row must fail" bar. This is also exactly how the 4 ESP
  rows passed all 57 tests: no test distinguishes [esp+4] from [ecx+4], and
  the member_offset_4 test uses a genuine [ecx+4] row (0x006153b0).
- Unknown-address behaviour: forward_one/forward_chain return None and record
  nothing (test unknown_address_records_nothing). Canon has no such case —
  the seam is only ever invoked at family addresses — so this is a
  **test-harness artefact, not a trace divergence**. Same judgement for
  member-with-None-object / unset-slot reading as 0: an artefact of the
  opaque-slot seam model (canon would load real memory); acceptable at seam
  level, but it means member receiver_out values are model-relative, and it
  is precisely the gap that hides the ESP-row divergence.

## Hygiene
- thunk_forwarding.rs: NO decompiler identifiers (grep for FUN_/Ghidra/f3m_/
  DAT_/param_ etc. = 0 hits in the new module; the hits in lib.rs are
  pre-existing header comments, untouched by this commit).
- lib.rs diff at e1aef79 = exactly one added line `pub mod thunk_forwarding;`
  (git show verified). Commit touches only the 2 claimed files
  (lib.rs +1, thunk_forwarding.rs +1605).
- Impl claim "own extraction matched SPEC table 253/253" is true only under
  the loose member definition; against the binary's actual operand semantics
  it is 249/253. The claim "fo3_ui full suite 280/0" reproduces exactly.

## Per-row verdict summary
- PASS (249): every plain row (152/152), every adjustor row (58/58, incl.
  0x00550320), and 39 member rows — all except the 4 below. Full
  machine-readable per-row results: step2-scratch-ra-tj/my_rows.json (binary
  truth) + compare.py (249 PASS / 4 FAIL comparison).
- FAIL (4): 0x0096ce70, 0x009b4a70, 0x009d62f0, 0x009f7b80 — failing element:
  member load base register / loaded-word source (binary [esp+4] stack
  argument vs port [receiver+4]).
- Recommendation: do NOT flip these 4 ledger rows (G091 L12, G349 L232/L235/
  L376) on the basis of this commit; the other 249 rows are flip-ready from
  this audit's evidence. Repair = add a stack-argument-load shape to the seam
  (receiver_out = first stack argument) for these 4, plus a census that pins
  table values against exe-derived constants rather than the table itself.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-tj/ (extract_mine.py,
my_rows.json, compare.py, thunk_forwarding.rs + lib.rs copies from the PC
worktree at e1aef79). No implementation, ledger or STEP2-STATUS edits made.
