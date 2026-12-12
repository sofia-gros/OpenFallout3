# S2-V-NICONTROLSEQ status — verification of S2-W2-NICONTROLSEQ @ 5790555 (w19, port/s2-w19)

Verdict: **NOT flipped** (re-audit: divergent rows PASS, 1 named spot-check divergence; scoped build FAIL).

## Overnight telemetry (batch start, before build, 2026-12-05 ~00:40 JST)
- Physical memory used: 27 %. Commit charge: 12,772,802,560 / 35,352,170,496 bytes (~36 %).
- GPU (nvidia-smi): temp 38 °C, power draw [N/A], utilization 0 %.
- Disk free: A: 108.52 GB / C: 32.65 GB (both ≥ 30 GB floor; build proceeded).
- No instability signs observed. No ANOMALY.

## Scope (per lane status file, governing)
- Canon: src/gamebryo2.2/corelibs/nianimation/nicontrollersequence.cpp, ledger G061 — 51 rows (5 divergent, 46 missing).
- Port: crates/fo3_render/src/controller_sequence.rs (+ lib.rs registration), crate fo3_render.
- Commit verified on PC: 5790555 on 2413b32, tree clean, 2 files +2670.

## Independent re-audit
### Divergent rows (5/5 PASS, element-exact vs ledger-G061 traces)
- 008aa930 ComputeScaledTime: stateful accumulation restored exactly — lastTime == −FLT_MAX sentinel → accumulated=0, delta=time; else delta=time−lastTime; accumulated += frequency×delta; LOOP (cycle 0): scaled−=begin, scaled==duration → end, else fmod(scaled,duration)+begin with +duration correction when < begin; duration==0 → begin; final clamp only (no Reverse triangle wave). Matches canon trace term-for-term.
- 008abf70 GetMorphedTime: partner scaled time (update=false), morph-key scan (first/prev/next/last), all three ratio branches incl. wrap formulas (partner end−begin+first, begin−end+last) and bHasKeyPair set only in the no-next branch; own-key match scan with early break; match==match handling with ±duration; final lerp + begin/end wrap correction. Exact, incl. the trace tail.
- 008ad910 InterpArrayItem LoadFromStream: two link reads with assign-ref semantics; version < 0x0A01006F → third read + 2-byte discard; stream Count()>0 → 1-byte priority read. Port exact.
- 008ada10 IDTag ReadFromStream: three version branches (< 0x0A010071 fixed strings ×5; < 0x14010001 palette link + 5 offsets held for LoadFromPalette; else string-table entries ×5). Port exact.
- 008ae930 Update: state machine cases 2/5/3/6/4/1 vs canon switch — ease/transition formulas, state-5 destFrame handling, state-3/4 Target(0,…) → deactivate(0,…), state-6 partner GetMorphedTime → /frequency → partner offset, SetState(4); update tail (destFrame local time, partner re-update guard, FUN_00a32290 modelled as update_controlled_blocks with weight×transition), note dispatch loop (noteIndex reset on scaled-time wrap, dispatch while note time < localTime). Exact (collaborator calls modelled as hooks, as disclosed).

### Binary-arbitrated constants — verifier re-read from Fallout3.exe (A:\Project\openfo3-re\bin\Fallout3.exe) independently
- Morph prefix: global ptr at 0x00F781D0 = 0x00E2CFB4 → bytes "m:\0" — lane claim exact; port MORPH_TEXT_KEY_PREFIX = "m:".
- DAT_01015F5C (destFrame reset in Update case 5 / Deactivate) = 0.0f (bits 0x00000000) — port's 0.0 assignment correct.
- "BSTreadTransfController" and "Bip01" strings present in the binary (file offsets 0xa2b9d4 / 0x9bd348).
- Sentinel globals DAT_010231B0/DAT_010241B0 are runtime-initialized in the file image (consistent with the −FLT_MAX sentinel the port uses as a literal).

### Spot-checks of remaining (missing) rows — 8/9 PASS
PASS: ResetStrings 008aa5f0 (5 names cleared in order); GetEntryText 008aa770 (format "%s\nPROP\n%s" shape, empty when no interpolator — collaborator fields modelled); StartSequence 008aecd0 (state/partner/weight/ease branches, startOver, lastTime sentinel); Deactivate/SetEaseOut 008aede0 (offset = accumulated/frequency − lastTime + offset, state-5 partner callback, destFrame = 0.0, partner cut, detach — exact); transition helper 008aee80 (lastTime = 0.0, destination frames = scaled/frequency and timeout/target-frequency — exact; default-duration constant DAT_010141CC runtime-initialized, disclosed unproven by lane, port uses 0.0 and says so in a comment); ConvertOldSequence 008af1e0 (first-controller cycle clamp/frequency/key range, AddFromOld per pair, text keys carried); FindOrAdd 008ac980 (find, grow ×2-or-1, append — exact); ClearInterpolatorRefs 008ae390 (per-index extract+release, array releases; base FUN_00a33570 hook disclosed); AssignControllers chain 008ad110 (flags = word+word | (node flags & 0xFFF9), value assign, & 0xFFEF, recursion — exact).
- **1 divergence — 008aef80 CrossFadeTo:** canon sets the destination's m_fWeightAdjustedLastTime = NEG_FLT_MAX; the port has no such field and instead sets the destination's accumulated_time = NEGATIVE_FLT_MAX (controller_sequence.rs:1264). accumulated_time is canon's distinct accumulated38 field consumed by ComputeScaledTime, so the assignment writes the wrong field (behaviour differs when the destination's last_time is not the sentinel). All other CrossFadeTo elements exact (Deactivate(0,true), self re-activation with dest as sync partner, dest weight/partner/priority/state-5-or-1/start/offset assignments, self SetState(6)).

### Unproven/modelled items — disclosed, not claimed (per lane status)
Viewer-string format literals, transition default duration (DAT_010141CC, see above), attach-function RTTI identities + collaborator node/controller types, FUN_00a33570 / FUN_00a32290 / AddFromOld bodies in other canon files (modelled as hooks), invalid-index constant (u16::MAX used after garbage readback). All present in the lane status and/or code comments as unproven; none claimed as verified.

### Naming
git grep over the commit diff: zero FUN_/DAT_/Cls_/GlobalObjectO2 tokens, zero hex-address identifiers in code or comments (Japanese descriptive comments). PASS.

## Scoped build+test (PC, windowless; CARGO_TARGET_DIR=A:\tmp\s2t-w19, CARGO_BUILD_JOBS=6)
- cargo check -p fo3_render: **exit 101** — 2 errors in the new file: E0038 `ItemStreamSource` is not dyn compatible (controller_sequence.rs:826, load_from_stream takes &mut dyn ItemStreamSource; the trait's generic read_object_as at :851) + E0277 (Self size, :87 area).
- cargo test -p fo3_render: **exit 101**, 0 tests ran (compile failure).

## Verdict
NOT flipped. Rows stay 関数があるが中身が違う (5) / 関数がない未実装 (46) pending a fix lane: (1) make ItemStreamSource dyn-compatible (2 compile errors); (2) CrossFadeTo 008aef80 — add a distinct weight-adjusted-last-time field and assign the sentinel there instead of accumulated_time. Then S2-V-NICONTROLSEQ re-run (re-audit scoped to the changed items + full scoped build/test).
S2-V-NICONTROLSEQ done; slot released.
