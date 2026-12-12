# f3_decomp — cross-reference for OpenFallout3 Phase 12

External project: **momusdigital/f3_decomp** (GitHub), CC0, released 2026-11-20.
Local clone: `~/workspace/openfallout3/f3_decomp/` @ commit **f5bac1b54fc8fde16294c1d6779f27407d0a117b**.

> **Handling constraint:** the clone was flagged by a runtime execution-risk check.
> Treat the clone as **read-only text**: read its files, grep them, parse its JSON
> metadata — never run its tools, never build it, no git operations inside it.

## 1. Their claim (as stated in their README)

- C++ source rebuilt function-by-function from Fallout3.exe **v1.7.0.3** (our exact canon binary),
  compiled with the original compiler (VC++ 2005 SP1, cl 14.00.50727.762).
- **63,681 of 63,682 in-scope functions match byte for byte**; 9,107,120 of 9,137,108 in-scope bytes.
  The one non-matching function is **not named anywhere in the repo** — before trusting a VA,
  confirm it is bound in `build/units.json` (see §5).
- "In scope" excludes: compiler/linker-generated code (runtime stubs, thunks, padding, EH unwind),
  the VC2005 runtime parts written in assembly (the build links the real runtime), identified
  runtime-library functions, and the Steam-downgrade patcher's own sites (`build/image_check.json`).
- The repo contains **no bytes of the game**: "Addresses, function sizes and a few SHA-256
  fingerprints are the only facts about the executable in this repository." Data (`.rdata`/`.data`
  contents) is bound **by address only** — this limits what the tree can arbitrate (§6).

## 2. How their functions bind to addresses (the bridge)

- `build/units.json` (24 MB) is the build recipe: 2,139 translation units. Each unit lists
  `functions[]` = {`address`, `symbol` (decorated/mangled name), `size`} it must reproduce at that
  exact address, plus a `symbols` map binding every data/import name it references to an address.
- `build/function_index.json`: all **83,066** function entries in the exe (address only; a
  function's extent runs to the next entry). This is their complete entry census.
- Source layout: named trees for identified code (`src/fallout/`, `src/fallout_shared/`,
  `src/gamebryo2.2/`, `src/havok/`, `src/bs*/`, …) and provisional staging files grouped by
  address block (`src/f3staging/f3blk_00400000_o2.cpp` covers 0x400000–0x40FFFF, etc.),
  plus `src/f3twins/`.
- Staging placeholder names use the **F3 address** (`FUN_0041cda0`) and bodies are usually
  preceded by a `// @f3 0x0041cda0 (community match, verified in this file)` marker — grep-able.
- **Naming trap:** some decorated symbols encode the *FNV* address of the twin the code was
  ported from (e.g. symbol `?FUN_00be0b90@…` bound at F3 address 0x004C0130). Never guess a
  name from an address — always resolve VA → units.json first (§5).
- A function address is defined in exactly **one** unit's `functions[]` (verified on all 12
  sampled VAs). Data symbols are `extern` in every unit that references them; data *definitions*
  (e.g. the ScriptFunction table array) are **not in the repo at all**.

## 3. Sample verification — our proven results vs their source

Our side = facts proven independently from the binary in Phases 3 / 6-verify / 11a / 11c
(Ghidra decompiles + data arbitration + golden differentials). Their side = the bound
definition in the unit that `units.json` assigns to the VA.

| # | VA | Our proven fact | Their source | Verdict |
|---|----|-----------------|--------------|---------|
| 1 | FUN_0041cda0 (lockpick band) | level ≤0→0 VE, ≤25→1 E, ≤50→2 A, ≤75→3 H, ≤100→4 VH, else 5; thresholds are the iLockLevelMax* GMSTs | `f3blk_00400000_o2.cpp`, namespace `Rank41cda0`: five `if(value<=DAT_00f47d18/24/30/3c/48) return 0..4; return 5;` — the five DAT_ slots are consecutive GMST statics (stride 0xC) at 0xF47D18… | **MATCH** |
| 2 | FUN_0065aef0 (lockpick pick-move + stop angle) | stop angle from \|pick−sweet\|, two-branch formula, constants 17.0/6.0/15.0/90.0; ≥90 opens | `f3blk_00640000_o2.cpp`, `Widget::FUN_0065aef0`: computes pick value, then `field8c` in exactly two branches — near: `(1.0-(best-DAT_00dd2760)/DAT_00dd27a0)*DAT_00dfd2e0`; far: `ratio*DAT_00dd2770` with `ratio=(width+distance-range)/(2*width-range)`. The four constants are the same `.rdata` doubles, bound by address (values live in the exe, not the source) | **MATCH** (structure + branch shape identical; constants address-bound by design) |
| 3 | FUN_005851e0 (Force Lock %) | LISTING-exact: `clamp(trunc(fLockSkillBase) + skill − required, 0, 100)`, fLockSkillBase=10 | `f3blk_00580000_o2.cpp`: `int FUN_005851e0(int add,int subtract){int value=(int)DAT_00f6225c-subtract+add; if(value>=100)return 100; if(value<=0)value=0; return value;}` with `extern float DAT_00f6225c` — (int) of the float GMST = trunc | **MATCH** (exact) |
| 4 | FUN_00642440 (HackingMenu open / word count) | count = min(20, minW + round_half_up((maxW−minW)·t)); maxW=min(iHackingMaxWords,20); minW=min(iHackingMinWords,maxW); t = (100−A==0)? 0.5 : 1 − max(science−A,0)/(100−A); A clamped [0,100]; science = AV 0x28 via FUN_005a28e0; word len = min(12, …) via FUN_004a8c50 | `f3blk_00640000_o2.cpp`: `high=min(DAT_00f63198,20)`, `low=DAT_00f6318c` clamped to high, `current=FUN_004a8c80()` clamped [0,100], `ratio = divisor!=0 ? 1−remaining/divisor : DAT_00db7de8`, `count = low + FUN_0047ca30((high−low)*ratio, 1.0)` (the round-half-up helper), `if(count>20)count=20`, then `FUN_00640d70(count)`; word length from `FUN_004a8c50` clamped ≤12; skill via `FUN_005a28e0(0x28)` | **MATCH** (every element, incl. the A==100 fallback branch) |
| 5 | FUN_0048c130 (.lip loader) | 12-byte header: u32, u32, u32; bit0 → RLE payload; payload = size field −16 accounting; parse by FUN_0048be80 | `f3blk_00480000_o2.cpp` (v2 body): reads 12-byte `Hdr130{magic,size,flag}`; `magic != 1` → headerless path (walks the RLE stream to compute decoded size, synthesizes flag=1); buffer = `hdr.size + 0x10`; `flag & 1` → FUN_0048c070 (RLE decode), else raw FUN_0048be50; then FUN_0048be80(buf, hdr.size) | **MATCH** on structure and on all behaviour over real data — but see finding F-1 (our field *labels* are swapped) |
| 6 | FUN_0048be80 (.lip payload parse) | u32 frame count N, i32 start offset, N frames × 132 B = 16 f32 phoneme + 17 f32 generic; generic[14..16] scaled by runtime constants at exe VAs 0x0106EAC8/EAD4/EAE0 | `f3blk_00480000_o2.cpp`: `count=data[0]`, `second=data[1]`, offset starts at 8; per frame reads 16 floats then 17 floats; then `Set(i,14, DAT_0106ead0.get() * v)`, `[15] ← DAT_0106eadc`, `[16] ← DAT_0106eac4` — objects based at EAC4/EAD0/EADC whose value fields sit at **EAC8/EAD4/EAE0**, exactly our pinned BSS addresses | **MATCH** (exact, incl. the three BSS scale addresses) |
| 7 | ScriptFunction table @ 0xF54B78 | static array, stride 0x28, name ptr +0x00, (index\|0x1000) +0x08; fn1=GetDistance, fn35=GetDisabled, fn47=GetItemCount, fn80=GetLevel (extracted from the binary, data-arbitrated) | Bound as data symbol `DAT_00f54b78` (`Command[]` / `FunctionDesc[]`) in 6+ units; one declares `extern Command DAT_00f54b78[0x238]` = **568 entries**; staging `Command519a` struct = 10×u32 = **40 B stride ✓**. The table's *contents* are exe `.rdata` — no initializer exists in the repo | **PARTIAL** — existence, address, stride and entry count corroborated; the index→name contents cannot be arbitrated from source text (by repo design). Our extraction stays binary-proven only |
| 8 | FUN_0044f3e0 (save-header karma-title producer) | FUN_0044f3e0(DAT_0107a104,0) yields header stringB = karma title ("Vault Martyr", "Defender", …) | `f3blk_00440000_o2.cpp`: `level = clamp(actor->GetLevel()−1, 0, 29)`; `rank = FUN_0044f380(actor->values.Get(0x17))` (AV 0x17 = Karma), remapped `rank>2 → rank==3?0:2`; returns `DAT_00f4a020[rank*30 + level]->text04`, fallback = empty-string global | **MATCH** — a level×karma title table, stride 30, with the rank-3 quirk |

**Result: 7 MATCH, 1 PARTIAL, 0 mismatches of their claim.** The samples were not cherry-picked
for ease: they include two LISTING-exact formulas (rows 3–4), an obscure BSS-address triple
(row 6), and a data table (row 7) where the honest answer is "cannot check from source".

## 4. Findings (both are on OUR side — their claim survives intact)

- **F-1 — Phase 11a .lip header field labels are swapped.** Our record (PHASE11A-STATUS) says
  field0 = "flags/version (bit0 → RLE)", field2 = "variant (loader requires ==1)". The byte-exact
  source shows the reverse assignment: **field0 is the magic** (≠1 selects the headerless path)
  and **field2 is the flag word** (bit0 → RLE); no ==1 check on field2 exists anywhere in the
  loader chain (FUN_0048c2d0 → c280 → c130). On all 58,750 real files both fields are 1, so
  behaviour is identical and every 11a result stands — but the FORMAT.md labels should be
  corrected when Phase 12 next touches them.
- **F-2 — Our .lip parser is stricter than the original.** Their FUN_0048be80 bounds-checks
  reads but tolerates trailing bytes and caps count at 1,000,000; our parser enforces exact
  consumption (8 + 132·N == decoded length). Inert on shipped data (all files are exact), but
  strictly speaking the original accepts malformed files we reject. Phase 12 material, cosmetic.

## 5. Count reconciliation — 63,682 (theirs) vs 49,356 (ours)

The two numbers do not measure the same set. Measured VA intersections (this lane, from
`exports/functions.tsv`, `phase12a/func_clusters_overlay.tsv`, `units.json`, `function_index.json`):

| Quantity | Count |
|---|---|
| Their function entries (`function_index.json`) | 83,066 |
| Their in-scope functions (units.json bound) | 63,681 (+1 unmatched = 63,682) |
| Our Ghidra census (`exports/functions.tsv`) | 49,356 |
| Our census ∩ their index | 49,124 (232 of ours are not entries in their census at all) |
| Our census ∩ their in-scope | 36,212 |
| Their in-scope that our census **never created** | **27,469** |
| 12-A sweep set (uncategorized) | 20,466 → **20,198 in-scope in their tree (98.7%)**; 187 more are index entries but out of scope; 81 are not entries in their census |

Why the gap:
1. **Different census ground.** Their index is grounded in the executable's own entry structure
   (every function entry; extent = next entry), covering *all* linked code — game, Gamebryo,
   Havok, SpeedTree, FaceGen, zlib, CRT. Our Ghidra count is one analyzer's discovery result:
   it only creates functions its disassembly reaches, and it both over-counts (≈12,472 EH-stub
   "functions" → 36,884 substantive) and under-counts (27,469 real in-scope functions it never
   created — small accessors, vtable-only targets, library code).
2. **Ghidra counts are not stable.** Phase 12-A already found a fresh default re-analysis of a
   project copy counts 52,808 functions vs the 49,356 of record (±3,452 by analyzer settings
   alone). Their count is fixed by the byte-match build recipe.
3. **"In scope" is a defined subset**, not a synonym for "all functions": 83,066 entries −
   stubs/thunks/padding/EH − asm CRT parts − identified runtime-library functions − patcher
   sites = 63,682.

**Consequence:** never map our work through our function list. Always go VA-first (§6) — the
bridge covers functions our project has never seen.

## 6. Usage protocol for Phase 12 lanes

### Mapping workflow (VA → readable source)
1. Take the VA from our records (e.g. `FUN_0065aef0` → 0x0065AEF0).
2. Look the address up in `build/units.json`: the unit whose `functions[]` contains it gives
   the source file, the decorated symbol, and the function's size. (A 20-line Python reader
   over the JSON is all this takes; addresses are `"0x0041cda0"`-style strings.)
3. In that source file, find the definition: staging files carry `// @f3 0x…` markers and
   `FUN_<VA>` names; named trees carry real names — search by the undecorated name from the
   symbol, or by the `@f3` marker. Beware FNV-address names in symbols (§2): search by the
   marker/address, not by a guessed name.
4. Cross-references: to find *callers* of a function or *users* of a data address, search all
   units' `symbols` maps for the decorated name / address — that is their xref index
   (e.g. `DAT_00f54b78` is referenced from 6+ units; `FUN_0041cda0` is bound as
   `ActivatePrompt`'s callee in `f3blk_00640000_o2.cpp`, which is exactly the S10 question).
5. If the VA is **not** in `units.json`: check `function_index.json`. In-index but unbound =
   out of scope (stub/thunk/library/patcher) — the binary is the only source. Not in the index
   at all = not a function entry by their census either; re-examine our own boundary call.

### What it can arbitrate
- **12-A step-4 triage:** 20,198 of our 20,466 uncategorized VAs (98.7%) have byte-exact
  readable bodies. The giant component's shared core (Interlocked*/Tls*/critical-section
  surface) and the 752 islands can be read directly instead of decompiled — triage becomes
  "read and classify", with Ghidra reserved for the 268 uncovered VAs and for data questions.
- **12-F seams:** the seam list is full of "function not yet decompiled" items whose bodies are
  already readable there — e.g. 11c S10 (which value the activate prompt feeds FUN_0041cda0:
  the caller shell `ActivatePrompt` in `f3blk_00640000_o2.cpp` binds it), S3 (FUN_006f4cd0 RNG
  body), S2 (FUN_00401eb0 pointee — read its callers), the speech-challenge formula (locate the
  dialogue-menu function via the units.json symbol xrefs on the speech GMST slots / response
  strings, then read it).
- **12-H threading:** loader/streaming/thread functions are ordinary in-scope functions —
  readable instead of reverse-engineered.
- **12-K camera:** camera code lives in the named trees; read the original's structure directly.
- Any future "what does FUN_xxxxxxxx do" question in any lane: read it there first.

### What it cannot arbitrate
- **Data contents.** GMST values, the ScriptFunction table's names/order, INI defaults,
  `.rdata` constants (e.g. the stop-angle doubles of row 2, the .lip scale constants' *values*)
  are bound by address only. For data, the binary and the game files remain the sole source —
  exactly as before.
- **The one unmatched function** (unnamed) and the 268 sweep VAs outside their scope.
- **Behavioural equivalence of the port.** Their source shows what the original computes; our
  differential harnesses still decide whether the *port* matches. It replaces decompilation,
  not verification.

### Standing rule (unchanged canon)
**The binary remains canon.** Their source is the most reliable *reading* of the binary we
have — it is byte-proven against it — so where our Ghidra reading and their source disagree
on what code does, treat our reading as the suspect one (finding F-1 is the worked example)
and re-derive from the binary before concluding. Where their source and the binary itself
were ever to disagree, the binary wins and the disagreement is a finding to report loudly —
that would break a 63,681/63,682 claim, and none was found in this sample.
