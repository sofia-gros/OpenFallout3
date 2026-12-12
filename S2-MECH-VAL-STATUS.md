# S2-MECH-VAL-STATUS — validation lane MECH-VAL (mechcheck at scale)

- Run: 2026-12-07 18:40–19:05 JST / VM only, light Python (no cargo, no build lock)
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:39). No execution-risk stop occurred.
- Tool under test: `step2-verify-coord/mechcheck/mechcheck.py` (MECH-01). The tool never decides pass/fail; this lane flipped nothing and modified no port code.
- Scratch/outputs: `~/workspace/openfallout3/mech-val/` (build_index.py, run_check.py, index.json, results.tsv, repl/, handcheck_vas.txt)

## 0. Headline findings

1. **The binding constraint is not flag accuracy — it is port-function resolution.**
   mechcheck needs a per-file VA→port-fn map. Hand maps exist only for MECH-01's
   10 files (109 rows). An automatic resolver (ledger port_location, else
   mangled/`Class::Name` → snake_case → corpus index over 9,914 deduped .rs files /
   50,416 fn names from all VM clones + verify-coord payloads) located both bodies for
   only **396 / 7,571 Set A rows (5.2%)** and **83 / 577 Set B rows (14.4%)**;
   canon bodies were located for 92.2% (A) / 99.3% (B). Of the auto-located rows,
   51% (A) / 47% (B) resolved to a fn name with >1 distinct body in the corpus
   (ambiguous pairing). Headline rates below therefore use the **unique-body subset**
   (A n=195, B n=44) plus a **map-based replication** on MECH-01's own files.
   Any fast-lane wave must budget map production per file first; without a map the
   tool emits MISSING for every row and measures nothing.
2. **At scale the STRONG false-flag rate is worse than MECH-01's small set.**
   Map-based replication, post-fix (all-matched) port files, MECH-01's 99 mapped rows:
   STRONG false-flag **40/99 = 40.4%**, any-flag 87/99 = 87.9% (MECH-01 pre-fix matched
   subset: 28.1% STRONG). Auto-map unique-body subset: STRONG false-flag **108/195 = 55.4%**,
   any-flag 93.3%. (009a re-run with b078_agents_fixed.rs first: STRONG 15/52, same picture.
   G206 secondary, MECH-01-judged-matched 10 rows: STRONG 7/10.)
3. **Set B catch holds up where the tool has signal.** Unique-body subset (n=44):
   STRONG catch **35/44 = 79.5%**, any-flag **44/44 = 100%** — consistent with MECH-01
   (80.5% / 97.6%). All-located B (n=83, ambiguous pairings included): STRONG 78.3%, any 100%.
4. **One suspected real divergence found in the Set A hand-check sample** — see §3,
   row 00b111f0. Reported here for coordinator routing through normal re-audit; this
   lane does not re-judge it for the record.

## 1. Ground-truth sets (as actually constructed)

- Ledger: `audit/chunks/ledger-*.tsv` (MG recount method). My recount: 合格 7,571 rows
  (coordinator/MG-24 figure 7,568; +3 delta is from chunk rows counted after MG-24's
  recount — not investigated further, flagged for the coordinator's ledger census).
  Strictly-all-合格 canon files in the ledger = 48 files / 935 rows; the coordinator's
  "57 completed files" is an integration-record count, so Set A was taken as **all
  合格 rows (7,571)**, the superset the task intends.
- Set A = 7,571 合格 rows. Set B = 577 rows currently classified 関数あるが中身が違う.
- Supplementary Set B source (RA/VV MISMATCH VAs): 142 VAs extracted from
  S2-RA-*/S2-VV-*-STATUS.md lines asserting MISMATCH. Of these, 105 are **now flipped
  合格** (fixed, then re-audit passed), 24 are now 関数がない未実装, 11 not in the ledger,
  2 現代化層 — i.e. they are no longer current ground truth for "differing" and were
  **not** pooled into Set B; only 19 of the 142 were auto-locatable anyway. Set B
  results rest on the 577 ledger rows.

## 2. Measured rates

### 2a. Map-based replication (trustworthy pairing; Set A, post-fix code, n=99)
| file | n | STRONG false-flag | any false-flag |
|---|---|---|---|
| 005c | 6 | 4 | 6 |
| 0078 | 8 | 4 | 8 |
| 0084 | 13 | 4 | 9 |
| 009a | 52 | 14–15 | 45 |
| 00a2 | 7 | 6 | 7 |
| 00a8 | 9 | 8 | 9 |
| main | 4 | 0 | 3 |
| **total** | **99** | **40 (40.4%)** | **87 (87.9%)** |

### 2b. Auto-map unique-body subset — flag rates by row type
Set A = false-flag rate (must-not-flag); Set B = catch rate (must-flag).

| row type | A n | A STRONG | A any | B n | B STRONG | B any |
|---|---|---|---|---|---|---|
| size S (<200 ch) | 37 | 41% | 86% | 1 | 100% | 100% |
| size M (200–800) | 101 | 50% | 92% | 16 | 62% | 100% |
| size L (800–2500) | 42 | 71% | 100% | 15 | 80% | 100% |
| size XL (>2500) | 15 | 80% | 100% | 12 | 100% | 100% |
| float literals present | 31 | 74% | 100% | 18 | 83% | 100% |
| no float literals | 164 | 52% | 92% | 26 | 77% | 100% |
| string literal in canon body | 7 | 86% | 100% | 4 | 100% | 100% |
| loops present | 88 | 61% | — | 27 | 85% | 100% |
| no loops | 107 | 50% | 88% | 17 | 71% | 100% |
| 0 calls | 37 | 27% | 73% | 1 | 0% | 100% |
| 1–3 calls | 83 | 61% | 98% | 13 | 54% | 100% |
| 4+ calls | 75 | 63% | 99% | 30 | 93% | 100% |
| 0 consts | 33 | 24% | 70% | 2 | 0% | 100% |
| 1–3 consts | 59 | 56% | 98% | 8 | 50% | 100% |
| 4+ consts | 103 | 65% | 98% | 34 | 91% | 100% |
| branches present | 150 | 60% | 96% | 40 | 88% | 100% |
| no branches | 45 | 40% | 84% | 4 | 0% | 100% |

Per-chunk (auto-map, all located, n≥20): A STRONG false-flag — G008 30/43, G061 22/35,
G067 29/49, G068 17/23, G069 47/69, G072 39/60, G145 10/20. No chunk is flag-clean;
the false-flag load is fleet-wide, not one bad file.

## 3. Set A hand-check sample (12 STRONG-flagged passed rows, checked against canon + ledger traces)

- **Suspected REAL divergence (1): `00b111f0` RaiseHighestBlurRadius**
  (src/bsshader/imagespacemanager.cpp, ledger-G008). The row's own ledger
  `difference` field states: canon keeps the MAXIMUM blur radius across modifiers
  (`if (afBlurRadius > *(this+0x25c)) *(this+0x25c) = afBlurRadius`); the port
  (port-main fo3_render/src/post.rs `ImageSpaceState::evaluate`) overwrites
  `fullscreen_blur` with each IMAD sample, "so a later smaller radius lowers the
  blur — max-accumulation is absent". Yet the row is flipped 合格.
  **This is a ledger-integrity item for the coordinator to route through the normal
  re-audit flow** (audit-era substitution pass; this lane makes no verdict).
- **Substitution passes — no counterpart body exists (4):** 00b21ba0, 00b5a5c0
  (shadowscenelight.cpp), 00ae2490 (shadowscenenode.cpp), 00b11b50
  (imagespacemanager.cpp). Ledger port_trace: "no counterpart function found",
  difference: canon subsystem "substituted by" the wgpu/GameBryo replacement.
  The checker's flag is meaningless here (my auto-map paired an unrelated fn);
  these passes stand on substitution grounds, the already-known audit-era class —
  not new missed divergences of an existing counterpart.
- **False flags, idiom-caused (7):** 005c6320 (FLT_MAX-class constant expressed
  via named const), 005d25a0 (0.9 float — f64-promotion shape, MECH-01 blind spot,
  persists post-fix), 00a93090 (+00a942b0/00a95770 pattern: three canon MOPP VM
  bodies merged into one port fn — documented blind spot #4), 00a32da0 (canon
  1e-10 vs port expression form), 008534e0 (canon 65535 mask vs port named expr),
  00a26440 (CALLS count 25 vs 15 — seam/inlining on a VV-verified matched row),
  005dbc20 (CALLS count — bucket-call shape difference on a VV-verified matched row).

Sample total: 12 → 1 suspected real (ledger-documented), 4 substitution/no-counterpart,
7 false flags. No other suspected real divergences in the sample.

## 4. Eligibility table (fast lane = tool element-diff + independent human judge; pass standard unchanged)

| row type | verdict | basis |
|---|---|---|
| Missing-function rows (port fn absent) | **ELIGIBLE** | MISSING is STRONG and reliable (MECH-01: 6/6 whole-function misses caught; at scale canon located 99.3% of B rows). The judge confirms absence vs thunk/decl-only patterns. |
| Bodies with ≥4 non-trivial constants AND ≥1 call, size M/L/XL | **ELIGIBLE** | B: STRONG catch 91% (consts≥4, n=34), any 100%. A: STRONG false-flag 65% — high, but the fast-lane judge reads the element diff, and this type's characteristic divergences (wrong/missing constant, missing call) are exactly the CONST/CALLS STRONG classes. Judge must expect field-offset-literal and named-constant idioms as the dominant false-flag cause. |
| Bodies with 4+ calls (any const count) | **ELIGIBLE** | B STRONG 93% (n=30), any 100%; A STRONG false-flag 63%. Characteristic divergence = missing/extra calls, which CALLS STRONG detects. |
| Loop+branch bodies with 1–3 calls | **ELIGIBLE, borderline** | B STRONG 54–85% depending on cut, any 100% (n=13–27 — small). Eligible only with the judge treating weak markers as part of the diff (branch/loop markers are weak-only by design). If wave pressure forces a split, move this type to conventional. |
| Float-literal bodies where the divergence risk is f32↔f64 precision with identical literals | **CONVENTIONAL ONLY** | Proven blind (MECH-01: 00a8fe00, 00a92560 not caught; hand-check 005d25a0 shows the same shape persisting). Float bodies whose risk is wrong/missing values are covered by the ≥4-consts row above; precision-only risk is not. |
| String/format-content rows | **CONVENTIONAL ONLY** | The checker strips string literals from both sides before comparing — by construction it cannot see differing string/format content. B string sample (n=4) is too small to override a by-construction blindness. |
| Small bodies (S <200 ch), incl. getters/thunks/wrappers | **CONVENTIONAL ONLY** | B sample too small to prove catch (unique-body n=1); A STRONG false-flag still 41%; this is where order-only, same-shape semantic and callee-side-effect divergences (all proven blind) concentrate. MECH-01's only total miss (005c8b90, callee side effect) is this type. |
| 0-call / 0-const bodies | **CONVENTIONAL ONLY** | B STRONG catch 0% (n=1–2, too small) and no STRONG class can fire except MISSING; nothing to triage with. |
| Order-sensitive rows (assignment/call/write-back order is the characteristic risk) | **CONVENTIONAL ONLY** | Proven blind: multisets are order-insensitive except the rarely-mapping call-sequence check (MECH-01: 008516a0, 00a26f20 not reliably flagged). |
| Rows whose behaviour lives in a callee (operator=, inline helpers, seam closures) | **CONVENTIONAL ONLY** | Proven blind (005c8b90 class); body shape contains no signal. |
| Adjustor-thunk / decl-only canon rows (00e00c00 class) | **CONVENTIONAL ONLY** | Checker reports MISSING canon — correct as a flag but the judge must recognise the thunk pattern; no diff to read. |

## 5. Throughput (VM, this lane, measured)

- Checker core (run_check.py, canon+port bodies located or attempted, incl. failures):
  **8,148 rows in 107 s ≈ 273,000 rows/hour**. The CLI per-file runs are seconds each.
  Compute is NOT the bottleneck.
- One-time corpus index build (auto-map experiment): ~4.5 min for 9,914 unique files.
- **Real bottleneck = map production + canon/port file assembly per canon file**
  (MECH-01 produced 109 mapped rows as part of a ~1 h lane including audits).
  Wave sizing should budget per-file map work, not checker runtime.

## 6. Bottom line for the coordinator

- Trust the checker, at scale, only as MECH-01 concluded — triage ordering — and now
  with measured per-type backing for the fast lane on: missing-function rows,
  constant/call-rich bodies (M/L/XL). Everywhere else the conventional lane stands.
- Budget maps before volume: without a VA→fn map per file the tool measures nothing
  (auto-mapping reached only 5–14% of rows, half of those ambiguously).
- Route 00b111f0 (and, as a class, the bsshader substitution passes sampled in §3)
  through re-audit per the ledger-integrity flow.
- Ledger recount delta: my raw recount gives 合格 7,571 vs the recorded 7,568 —
  reconcile in the coordinator's next census (do not guess-fill).
