# Phase 11a — Dialogue & Voice (.lip lip-sync, VTYP/TACT completion, dialogue runtime)

Branch: `port/p11a-dialogue-voice` from port/main @ fa42bbd, clone `A:\Project\openfo3-p11a`. Local commits only, NO push.

## Setup
- 2026-12-04: clone created via `git clone --local` from A:\Project\OpenFallout3, origin re-pointed at GitHub, identity set, branch created at fa42bbd. ✓
- NOTE: runtime execution-risk flags attached twice to this lane's own tool results (the git-clone output of the project's own repo, and a read of the project's own ssh-pc.sh helper). Work continues under the owner's standing pre-authorization for git/build/test on this project's worktrees (per lane brief, same handling as the Phase 1/2 finishers); noted here as instructed. No new tooling patterns introduced — all PC access stays through the brief-specified ssh-pc.sh.

## Baseline (from COMPARISON.md / PHASE9-STATUS.md, to be re-measured on this branch)
- DIAL 8,542 typed; INFO 28,607 typed (baseline survey).
- VTYP 131 typed in Phase 9 (0 drops / 0 errors over 6 ESMs at that time).
- TACT 85 — ABSENT at baseline (✕ in COMPARISON §2).
- .lip: 58,750 files in BSAs — NEVER parsed; dialogue mouths are a hardcoded pose override (sequence.rs).

## BEFORE census (diff-harness-p11a, esm mode, all 6 ESMs, this branch @ fa42bbd)
- DIAL: 8,542 recs, 0 errors, **0 dropped** ✓ already complete.
- VTYP: 131 recs, 0 errors, **0 dropped** ✓ already complete (Phase 9 holds).
- INFO: 28,607 recs, 0 errors, **167,635 dropped subrecord occurrences**: QSTI 28,607 / SCHR 55,863 / NAM3 37,030 / NEXT 27,257 / SCRO 11,107 / TCLF 5,939 / KNAM 619 / SNAM 976 / LNAM 67 / TPIC 162 / SNDD 1 / SLSD 3 / SCVR 3 / SCRV 1. (SCDA/SCTX are tag-matched by the current parser but the script-block structure — and the entire second script block — is lost.)
- TACT: 85 recs, **0 typed** (no parser exists).

## .lip format — PINNED from the binary (Ghidra, project fallout3)
Loader chain: Say path FUN_004f5b60 → FUN_0048c2d0 (path→.lip) → FUN_0048c280 → **FUN_0048c130** (reads 12-byte header) → **FUN_0048c070** (RLE decode) / FUN_0048be50 (raw read) → **FUN_0048be80** (payload parse).
- Header (12B): u32 flags/version (=1 in all samples; bit0 → RLE payload), u32 payload_size_plus_16, u32 variant (=1; loader requires ==1).
- Payload encoding: byte != 0 → literal; byte == 0 → u16 LE count of zero bytes to emit.
- Decoded payload: u32 frame_count N, i32 start_offset_frames (negative = track starts before audio), then N frames × 132 bytes: **16 f32 phoneme weights + 17 f32 generic weights**. Verified on 6 samples: decoded_len == header[1] − 16 and 8 + 132·N == decoded_len exactly, every time.
- Frames are full pose snapshots (smooth crossfade curves, values in [0,1] on phoneme channels). Timing: (N + start_offset) / 30 s ≈ paired .ogg duration within ~0.06 s on all 6 samples (30 fps; knockover line: phoneme activity at frames 16..65 maps to audio 0..1.4 s with offset −23 — the discriminating case).
- Loader scales generic[14..16] by three runtime-initialized constants (exe VAs 0x0106eac8/ead4/eae0, in .data BSS — no static bytes, no .text writers; only the reads in FUN_0048be80 reference them). Port stores raw values; the scale is a named seam.
- Generic[11] == generic[14] identically in samples (paired channels).

## INFO structure findings (raw dumps + probe5, Fallout3.esm)
- Responses are a LIST: (TRDT + NAM1 + NAM2 + NAM3) repeats per response (38,023 responses / 28,598 INFOs). Current parser keeps only the LAST response — a real fidelity bug (multi-line speeches lose lines; voice files are per-response `_{id}_{n}.ogg`).
- **TRDT offsets in the current parser are WRONG**: it reads response_number @8 and idle @12..16; real layout (24B): emotion u32 @0, value u32 @4, unused @8, response_number u8 @12, unused @13..15 (0xCDCDCD fill in data), idle FormID @16..19, unused @20..23. It currently fabricates idle IDs like 0xCDCDCD01.
- NAM3: 37,030 occ, content in exactly **1** record — vestigial string slot, preserved as-is.
- QSTI (every INFO): owning quest FormID — dropped today.
- NEXT: 0-byte marker between the two script blocks (27,257 INFOs).
- INFO carries **two** embedded script blocks (SCHR…): block 1 before NEXT, block 2 after; block 2 has code in 4,358/22,327 Fallout3.esm INFOs — roles TBD by probe6.
- TCLF: all resolved targets are **DIAL** (4,948) → a second topic-choice list (role vs TCLT TBD).
- KNAM targets: **AVIF (468) / PERK (76)** → skill/perk-check reference (details TBD).
- SNAM targets: **IDLE (715)**; LNAM targets: **IDLE (61)** → speaker/listener idle animations (names fit S/L).
- INFO DATA (4B): byte0 = flags (bits 0..2 combos dominate), byte1 ∈ {0,1} (199), byte2 varied, byte3 ∈ {0,1,2} — semantics TBD by correlation probe.
- DIAL DATA: type ∈ {0,1,2,3,4,5,6,7} (7 = radio, 127 recs); parser stores raw u8 ✓.

## TACT shape (49 in Fallout3.esm, 85 total)
ACTI-like: EDID, OBND (12B), FULL, MODL/MODT, SCRI, VNAM (voice: VTYP FormID or small int — TBD), SNAM (11), DEST/DSTD/DSTF/DMDL destructible block (repo has destructible.rs).

## Probe6/7 findings (script blocks, correlations, challenge topics)
- INFO script blocks: block1 (before NEXT) coded in 953 INFOs, block2 (after NEXT) in 4,089, both in 178 — both are real result scripts (SetStage/StartQuest appear in block2-only samples). Modelled as begin/end scripts by position.
- KNAM targets: AVSpeech (263) + other AVIFs + PERKs (ChildAtHeart, BlackWidow, MasterTrader…) → the checked skill/perk of a challenge/gated line. DNAM+KNAM together in 264 INFOs; DNAM alone 1,124; KNAM alone 280 (perk-gated lines).
- Challenge topics confirmed in data: e.g. `LLMacCreadyComeInSpeechChallenge` INFOs carry DNAM=4 + KNAM=AVSpeech(0x4BB) on the SUCCESS lines; failure lines elsewhere carry DNAM=1/0. TCLF on a failure line points back to the greeting topic (`TenpennyGREETINGGuardPenthouseSpeech`); TCLF → `ANY` also occurs. TCLF modelled as the failure/forced link list.
- TACT VNAM: always a VTYP FormID (45/46 are VTYP 0x2D/0x2E — tiny FormIDs, not small ints).
- TPIC: DIAL reference (topic learned when the INFO is spoken); BrokenSteel values include tiny DIAL FormIDs (200/210/212).
- Speech GMSTs actually defined in Fallout3.esm: iSpeechChallengeDifficulty{VeryEasy=10, Easy=40, Average=55, Hard=70, VeryHard=80}, fSpeechChallengeFailureBase=5.0, fSpeechChallengeFailureMultiplier=20.0, fSpeechChallengeDispositionBase=30.0, fSpeechChallengeDispositionMultiplier=1.0, fSpeechAutoSuccessThreshold=0.9, iXPRewardSpeechChallengeVeryEasy=5. **fSpeechChallengeSpeechBase / SpeechMultiplier / sSpeechChallenge{Success,Failure} exist only as strings in the exe — NOT as GMST records in the data** → the exact success-chance formula depends on engine-internal defaults; NAMED SEAM (needs the dialogue-menu decompile). Runtime implements the roll mechanics with a documented placeholder formula.
- INFO DATA bytes 1–3: byte1=1 in exactly 199 INFOs (uncorrelated); byte2 ≥128 occurs mostly in DNAM INFOs; byte3 ∈{0,1,2}. Preserved raw (`data_raw`), semantics unpinned — seam.

## AFTER census (diff-harness-p11a, this branch, all 6 ESMs / all 16 BSAs)
- INFO: 28,607 recs, 0 errors, **0 dropped** (was 167,635).
- TACT: 85 recs, **85 typed ok**, 0 errors, **0 dropped** (was 0 typed).
- DIAL: 8,542 recs, 0 errors, 0 dropped (unchanged). VTYP: 131, 0/0 (unchanged).
- **.lip: 58,750 files, 58,750 parse ok, 0 errors** (parser enforces variant==1, payload length == stored−16, and exact frame consumption 8+132·N).
- Differential: independent Python decoder vs Rust parser on 6 files — frames/offset/phoneme-sum identical to 4 decimals (107.2331 / 66.3327 / 77.8876 / 116.2392 / 58.6927 / 39.7613).

## Implementation summary
- `fo3_esm::records::dial`: INFO rewritten — responses as Vec<InfoResponse> (TRDT offsets FIXED: response_number @12, idle @16; the old parser fabricated idle IDs like 0xCDCDCD01), QSTI quest link, two embedded script blocks (begin/end split at NEXT) as DialogueScript (SCHR/SCDA/SCTX/SCRO/SLSD/SCVR/SCRV), TCLT+TCLF choice lists, KNAM check ref, TPIC added topic, SNAM/LNAM idle refs, SNDD, DATA raw preserved. Legacy views kept (response_text/response_data = first response; result_script_* = end→begin).
- `fo3_esm::records::tact` (new): TactRecord + REC_TACT + reader `read_talking_activator_map` + master `talking_activator_map` (merged, counted).
- `fo3_render::lip` (new): LipSync/LipFrame — header+RLE+frames per the binary-derived spec, `sample(t)` with start-offset timing at 30 fps, unit tests (raw/RLE roundtrip, timing, rejection).
- Runtime (viewer): query.rs find_npc_dialogue — 0x0046→0x0048 bug fixed, topic INFOs no longer speaker-pre-filtered, greeting returned as candidate list; interact.rs — greeting INFOs now condition-evaluated, Random-flag pool selection, RNAM prompt override, speech-challenge chance from GMST thresholds + KNAM skill, TCLT/TCLF choices pre-built recursively (depth 3) from the master context (all ESMs, not just Fallout3.esm); dialog/state.rs — challenge roll at selection (failure consumes the choice, shows failure line, adds TCLF choices), TCLT choices appended on success, SayOnce choices removed after use; audio.rs — multi-response INFOs play ALL responses sequentially with per-response voice files (_1, _2, … by TRDT number), begin script runs at line start, end script + SayToDone on the final response, matching .lip loaded per line and exposed via SoundEngine::current_lip_frame.

## Seams (named, not hidden)
1. **Exact speech-challenge success formula**: GMSTs fSpeechChallengeSpeechBase/SpeechMultiplier and the sSpeechChallenge* strings exist only in the exe string table, not in game data — the formula's core terms use engine-internal defaults. Runtime uses a documented threshold-based approximation (chance = clamp(50 + skill − threshold, 5, 95); auto-success at skill ≥ threshold/0.9 per fSpeechAutoSuccessThreshold). Pinning the exact formula needs a decompile of the dialogue-menu code (function not yet identified).
2. **Failure-line selection**: which INFO the original plays on challenge failure is not fully pinned (failure lines carrying DNAM/TCLF were observed in greeting-adjacent topics). Runtime uses the first TCLF topic's line as the failure response and adds TCLF topics as choices.
3. **KNAM perk gating**: INFOs whose KNAM is a PERK (ChildAtHeart etc.) should be hidden unless the player has the perk — the VM has no player-perk store yet, so perk-KNAM lines are currently offered unconditionally. KNAM AVIF challenges are wired.
4. **Player AV store**: speech skill reads vm.actor_values_by_index[Player]; the viewer's chargen path doesn't populate that store yet, so the chance calc falls back to a neutral 50.
5. **.lip generic[14..16] load-time scale constants** (exe VA 0x0106eac8/ead4/eae0) are runtime-initialized BSS — values not pinnable statically; parser stores raw values.
6. **Face-morph application of lip frames**: no production consumer yet (Phase 10c facegen is data-side); SoundEngine exposes current_lip_frame() — applying phoneme weights to face morphs is Phase 12 in-game work.
7. **INFO DATA bytes 1–3** semantics unpinned (preserved raw in `data_raw`); byte2 ≥0x80 correlates with DNAM presence.
8. Cross-conversation SayOnce persistence for the *player* dialogue path (the Say path via SoundEngine has spoken_infos; the player path only tracks within one conversation).
9. TCLF's exact engine distinction (failure-return vs forced continuation) — modelled as the failure/forced link list with the observed evidence; parser is exact either way.

## Result
- **Commit `8002e43` on `port/p11a-dialogue-voice`** (base port/main @ fa42bbd, local only, no push). 14 files, +1357/−188. Tree clean.
- **cargo test --workspace: 703 passed / 0 failed / 1 ignored** (13 suites; includes 3 new lip unit tests and the updated dialog state tests).
- Verification harness: `A:\Project\openfo3-re\tools\diff-harness-p11a` (esm mode with TACT arm + updated consumed tables, new `lip` mode). Census logs: staging\p11a-after-{DIAL,INFO,TACT,VTYP,LIP}.log; before-logs alongside.
- Notes: two runtime flags attached to this lane's own project output during the run (a git-clone output and a read of the project's ssh-pc.sh) — work continued under the owner's standing pre-authorization for git/build/test on project worktrees, per the lane brief. The PowerShell ASCII re-encode of the harness main.rs corrupted Japanese comments once (merged the mode_particles doc comment into its fn line); detected via brace scan + diff against the pristine r4 copy, restored and re-patched UTF-8-safe via Python.

## Work log
- DONE: setup, surveys, probes, implementation, censuses, differential, workspace tests, commit.

## Correction (2026-12-04, Phase 12-F / P12-6, from f3_decomp arbitration F-1/F-2)

The .lip header labels above (line 23) are **swapped**, and line 59's parser description is stale:

- **Field 0 is the magic** (`!= 1` → the loader takes a headerless path that walks the RLE stream and synthesizes flag=1). It is NOT "flags/version", and its bit0 does NOT select RLE.
- **Field 2 is the flag word**: bit0 set → RLE decode (FUN_0048c070), clear → raw read. The loader never requires field2 == 1. In all 58,750 real files both fields are 1, which is why the swapped labels parsed identically.
- **F-2**: the payload parser (FUN_0048be80) bounds-checks per frame and **tolerates trailing bytes**; the port's former exact-consumption requirement was stricter than the original.

Fixed in the port (`crates/fo3_render/src/lip.rs`, branch port/p12-seams): field names/doc corrected, RLE decision moved to field2 bit0, magic != 1 rejected explicitly (headerless path = documented seam, unused by real data), trailing payload bytes tolerated, differential unit tests added (incl. a magic=1/flag=0 file that must parse RAW — the case the swapped labels got wrong).

## Correction (2026-12-04, Phase 12-F / P12-6, from a raw-byte GMST census of all 6 ESMs)

Line 52's statement that **fSpeechChallengeMultiplier** exists "only as strings in the exe — NOT as GMST records in the data" is **wrong**. A structural parse of the raw ESM bytes (VM-side, 2026-12-04) shows:

- **fSpeechChallengeMultiplier IS a GMST record in Fallout3.esm, DATA = f32 2.0.** No DLC overrides it (Anchorage/ThePitt/PointLookout/Zeta define no GMSTs; BrokenSteel defines 31, none speech-related).
- **fSpeechChallengeSpeechBase is indeed absent** from all 6 ESMs (Fallout3.esm carries 530 GMST records; the merged load-order map totals 561 keys, matching the port reader's count) — so the exe .data default (50.0, measured by P12-6) is the effective value for SpeechBase only.
- All other line-52 values were re-measured and stand: FailureBase 5.0, FailureMultiplier 20.0, DispositionBase 30.0, DispositionMultiplier 1.0, AutoSuccessThreshold 0.9, difficulties 10/40/55/70/80.

Consequence: the port's speech formula (FUN_00585330, proven by P12-6) resolves SpeechMult = 2.0 from data, not the exe default 1.0. The P12-6 test set and doc comments were corrected accordingly (branch port/p12-seams, unverified until the next build window).
