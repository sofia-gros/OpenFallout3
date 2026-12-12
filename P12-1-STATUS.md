# OpenFallout3 — Phase 12-A Steps 4+5 (P12-1 lane) — STATUS

Lane started 2026-12-04 ~13:40 JST. Analysis only — no port code changes,
no git writes, no builds. Canon = original binary + real data; f3_decomp
(clone `~/workspace/openfallout3/f3_decomp/`, READ-ONLY text) is a
cross-check reference only. No self-interpretation: every classification
cites evidence (f3_decomp source read / call context / phase differential).

Inputs: PHASE12A-TRIAGE-PROTOCOL.md (W1–W7, T1–T4, exact-20,466),
PHASE12A-SWEEP-STATUS.md (steps 1–3: 2,747 resolved outright),
F3DECOMP-REFERENCE.md (VA-first bridge; 20,198/20,466 sweep VAs in-scope).

## Running reconciliation (target: exactly 20,466) — FINAL

| Verdict | Count | Meaning |
|---|---:|---|
| (i) VERIFIED-owned / closed by reference | 13,984 | surface differentially verified by the named phase |
| (ii) NOT-IN-PLAY / no observable surface | 6,478 | library/CRT/accessor/plumbing, proven per class |
| (iii) WORK, already filed | 4 | O3 (encounter zone), O24 (DOBJ), O5 ×2 (load screens) — owned by P12-15/P12-16 |
| (iv) needs-RE | 0 | all 10 decided by P12-1b (2026-12-04) — see P12-1b section at the end |
| **Total** | **20,466** ✓ | each function exactly once |

No NEW unfiled work items surfaced. Per-unit detail:
`phase12a/triage_table.tsv` (23 unit rows); per-function detail:
`phase12a/member_verdicts.tsv` (20,466 rows).

## Step-5 measured residue bound

Stratified sampling of the four evidence-poor strata (isolated
staging-code helpers): 263 functions read in f3 source (S5-A 60/1,136;
S5-B 83/219 — all ≥1,000 B members read; S5-C 60/973; S5-D 60/667),
plus 68 W7 group-validation reads and 40 (iv)-list reads.
**Observable-unowned found: 0.** Rule-of-three 95% upper bounds on the
unsampled remainder: A ≤57, B ≤7, C ≤49, D ≤34 → **≤147 functions
(0.72% of the 20,466) could still conceal observable-unowned behaviour
at 95% confidence; point estimate 0.** The 10 (iv) functions (341 B)
sit outside the sampling frame and are counted separately, explicitly.
Sampled individuals with a distinct owning surface (17) were pulled out
of their strata and verdicted individually (TileGrid D3D9, DialoguePackage
load, PhonemeAnimation, BSWin32GameSound, IMGS blends, EscortPackageData,
Worker thread, TESProduceForm, StartMenu option, BGSPerk predicate,
DirectShow filters, BSPSysSimpleColorModifier, CTDA helper 0052da70…).

## Work-unit outcomes

- **W1 (giant, 10,821):** entry clusters F(S) computed for 22
  subsystems (1,498 distinct entry points; forward-reach union only
  2,254 — the giant welds via exits/indirect edges, so the residual
  8,567 was additionally classified by categorized-neighbour context
  (4,911), vendor-tree membership (623), twin-ported code (427),
  string evidence (248 read individually), and step-5 strata (2,606).
  Verdicts: the giant is the shared refcount/TLS/container core plus
  the game/library methods welded to it; every cluster's observable
  surface is owned by its subsystem's phase differential. All 1,207
  >200 B giant members carry structural notes (gt200_notes.tsv covers
  all 2,057 >200 B functions in the whole mass, protocol §4.3).
- **W2 (MASTERFILE anchors, 14):** (i) closed by reference — see
  14:05 entry below.
- **W3 (752 islands / 2,952 fns):** all decided. Top islands by source
  evidence: I0001 NiStream persistence, I0003/I0045/I0015… Havok agent
  registry/utilities, I0006 DirectShow pin negotiation (Phase 11b),
  I0035 navmesh adjacency assembly (NavBuilder body read; Phase 5/8),
  I0026 generic sorts (ii), I0637 libm (ii; callee scope `libm`),
  I3832 `_memcmp` (ii). Remainder by boundary-dominance / vendor-tree /
  Havok-symbol rules + step-5 stratum D.
- **W4 (threading, 19 islands / 24 fns): CONFIRMED covered by 12-H.**
  All 24 members verdict (i), owner Phase 12-H: the I0084 cluster is
  the original's job-thread system (JobThread/Queue/Manager); the 18
  singleton helpers carry step-2b's own-evidence threading labels
  (WorkerSet/Thread/QWaiter/AudioWorker…). The observable behaviour —
  background streaming loads — is what the threading lane replicated
  (commit b1c902e: worst frame 975.2 ms → 14.2 ms, identical final
  loaded state). The giant's sync skeleton is utility, not a separate
  subsystem (protocol §5 caution confirmed).
- **W5 (deferred, 1,611 in protocol count; 1,211 still pending after
  earlier passes claimed 400 by more specific evidence):** inheritance
  applied to fixpoint, 0 unresolved; every delegate/thunk carries its
  target's verdict (938 (i) / 270 (ii) / 3 (iv) via their targets).
- **W6 (zero-edge singletons, 1,598):** PC data-reference export run
  on the fidproj COPY (original project untouched; Xrefs-pattern
  script ExportDataRefs.java, headless, -noanalysis): 1,485/1,598
  have ≥1 DATA reference (1,320 predominantly from .rdata = vtable /
  function-pointer tables, as the protocol predicted), 76 have
  CALL-type refs Ghidra's edge export missed, 42 have no references
  in the manager (read individually: Havok solver/GJK/constraint
  internals reached via runtime-resolved pointers). Classified by
  vtable family (f3 symbol class) + tree: 555 (i) Phase 5/10c, 66 (ii),
  remainder via step-5 stratum C + iv-list reads (Havok hkSerialize
  packet writers → (i) Phase 5).
- **W7 (weak-vote singletons, 2,405):** bulk rule by top-vote group
  (22 groups; largest renderer_gamebryo 787, havok 522, ui_menus 214);
  validated by a 68-function stratified read across groups — 0
  contradictions with group verdicts.

## (iv) needs-RE list — ALL 10 DECIDED by P12-1b (2026-12-04, see final section)

00aa7b30 (15 B), 00aa7b3f (85 B), 00aa7ba0 (15 B), 00aa7baf (76 B),
00be57a0 (26 B), 00be57c0 (26 B), 00bff8f9 (2 B), 00bff913 (35 B),
00c07a25 (17 B), 00c1dec9 (46 B). All sit in the 0xAA func_refs
export-gap band or the CRT band; none is bound in f3 units.json.
Deciding step (exact): one targeted Ghidra decompile pass over these
10 VAs in the fallout3 project. Nothing else in the 20,466 waits on it.
**P12-1b executed that pass: all 10 → verdict (ii); needs-RE is now 0.**

## Disagreements with f3_decomp

None. Every f3 source read was consistent with our binary-side
evidence (anchors, NavBuilder, libm scope, zlib 1.2.1 internals
quoted in-source). Two f3-side quirks recorded as evidence limits,
not disagreements: staging symbols sometimes encode FNV addresses
(handled VA-first per F3DECOMP-REFERENCE §6), and 268 sweep VAs are
outside their in-scope set (187 index-only + 81 not entries) — those
were decided from binary-side evidence or remain in the (iv) list.

## Note on unit attribution

31 functions carry dual evidence (e.g. a step-1 label AND a W1 string
classification); member_verdicts.tsv records each under the more
specific unit, so unit subtotals differ from the steps 1–3 overlay by
≤31 while the total is exact.

## Lane complete

Steps 4+5 executed in full. Deliverables: this file,
`phase12a/triage_table.tsv`, `phase12a/member_verdicts.tsv`,
`phase12a/gt200_notes.tsv`, `phase12a/w6_datarefs.tsv`,
`phase12a/bridge.tsv`, `phase12a/sample_*.txt` + `sample_W7.txt`
(the step-5 reading record), scripts step4_*/step5_*.

## Progress log

- ~13:40 JST — lane start; protocol + sweep status + f3 reference read;
  exports inventory verified (no data-reference export exists → W6 needs
  the PC batch, Xrefs.java pattern available).
- ~13:47 JST — bridge built (`step4_prep.py`): 63,681 in-scope bindings;
  sweep coverage reproduced exactly: 20,198 in-scope / 187 index-only /
  81 nowhere (matches F3DECOMP-REFERENCE §5).
- ~13:52 JST — W1 entry clusters computed (`step4_w1.py`, w1_clusters.json):
  1,498 distinct entry points; union of forward-reach sets F(S) = only
  2,254 of 10,821 — **residual = 8,567 (79%)**, because most giant members
  connect via exits/indirect edges, not forward calls from categorized
  code. Protocol assigns the residual to step-5 sampling + >200 B rule;
  this lane additionally bulk-classifies it by f3 evidence (unit tree ×
  symbol kind × categorized neighbours) and validates by sampling.
  Residual profile (`step4_w1b.py`): 4,977/8,567 have a categorized
  neighbour; only 174 have strings; named symbols are Gamebryo-style
  methods (Clone/Update/DestroyIfFlagged…); fun+scope symbols are
  template-instantiation helpers (NiPointer-style Owner/Derived scopes).
- ~13:58 JST — >200 B structural notes generated for all 2,057 mass
  members (`gt200_notes.tsv`, protocol §4.3 satisfied mechanically).
- ~14:05 JST — **W2 DECIDED: verdict (i) closed by reference.** All 14
  anchors read in f3 source: per-form-type load/resolve methods (magic
  effect, TESReactionForm, image-space modifier, activator sound,
  impact data/set, form list, leveled list, quest, ability, idle array,
  quest target ref, AI package list, TES-file write) whose only
  MASTERFILE behaviour is reporting a failed FormID resolution during
  loading, via the shared resolver pair FUN_00454a40/FUN_00455190.
  Deciding evidence: Phase 1 census walked all 932,168 records of all
  6 ESMs with 0 unexplained (every load-time resolution exercised);
  Phase 4 record semantics + Phase 8 PACK differentials cover the
  anchor form types; Phase 2/3 differentials executed all 9,992 scripts
  / 65,688 conditions against real forms (runtime FormID lookup = same
  resolver pair). No anchor behaviour is unexercised on shipped data.
- ~14:20 JST — W6 data-reference export completed on the PC (fidproj
  copy, headless, DONE 1598): 1,485 with DATA refs (mostly .rdata),
  42 with none. W1/W3/W6/W7 classification passes 1–3: 19,255 of
  20,466 verdicted or in step-5 strata; 1,211 deferred ready for
  inheritance (all with explicit targets).
- ~14:45 JST — step-5 sampling executed: 263 stratum reads + 68 W7
  validation reads + 40 iv-list reads, 0 observable-unowned found;
  17 sampled individuals pulled out with distinct owners.
- ~14:55 JST — W5 inheritance to fixpoint (0 unresolved); finalize:
  **20,466 reconciled exactly** — (i) 13,984 / (ii) 6,468 /
  (iii)-filed 4 / (iv) 10. Lane complete; see FINAL sections above.

## P12-1b — the last 10 needs-RE functions DECIDED (2026-12-04, micro-lane)

Method: one targeted Ghidra decompile pass over the 10 VAs, run
headless (Decompile10.java: decompiled C + full disassembly + refs-to /
refs-from per VA) against the fidproj COPY
(`A:\Project\openfo3-re\staging\fidproj\`; original `fallout3` project
untouched). Output: `phase12a/p12_1b_decomp.txt` (466 lines). Verdicts
below rest on the decompiled bodies + call/data context only.
`member_verdicts.tsv` rows for the 10 updated in place (iv → ii, with
the deciding evidence in the evidence column).

**Premise correction (bridge gap):** the (iv) list above says "none is
bound in f3 units.json" — that is wrong for 3 of the 10. Direct
units.json lookup (this lane) shows 00aa7b30, 00aa7ba0 and 00bff8f9
ARE bound (f3blk_00aa0000_o2.cpp ×2, f3blk_00be0000_o2_3.cpp ×1); the
P12-1 bridge missed those bindings. The f3 decorated symbols were in
fact decisive evidence for two of the three groups below. Relatedly,
5 of the 10 (00aa7b3f, 00aa7baf, 00bff913, 00c07a25, 00c1dec9) are not
function entries in f3's census model at all — each is a mid-body
block of a larger function (Ghidra's census split them); their verdict
follows the containing function by identity.

### Per-function verdicts — all 10 → (ii) NOT-IN-PLAY

- **00aa7b30 (15 B) + 00aa7b3f (85 B) → (ii).** One function in f3's
  model (bound, 107 B; args named `Manager`/`Container`). Body: a
  sphere-vs-6-planes classification loop — 6 plane records of 16 B,
  pending-plane bitmask at +0x60; per set bit it calls FUN_004754d0
  (f3 symbol: `Sphere_4754d0` vs `Plane_4754d0` predicate, verdict
  (ii)); return 1 clears the plane's bit, return 2 aborts, and the
  function returns true iff all 6 planes clear. Sole caller:
  FUN_00aa7d80 (f3 symbol: `TreeEvaluator` method, verdict (ii)).
  Pure geometric predicate over caller-owned memory — writes only the
  caller's own mask word, no globals, no I/O, no other callees. No
  independent observable surface; its effect exists only inside the
  TreeEvaluator result its (ii) caller consumes.
- **00aa7ba0 (15 B) + 00aa7baf (76 B) → (ii).** The dual function
  (bound in f3, 98 B; args `Target`/`Set`): the any-plane-outside
  variant of the same loop (breaks on the first plane whose predicate
  ≠ 1, SETNZ result). Sole caller FUN_00aa7d80. Same basis as above;
  00aa7baf is its mid-body block (next f3 entry 00aa7c10).
- **00be57a0 (26 B) + 00be57c0 (26 B) → (ii).** MSVC/Dinkumware
  iostream `fpos` constructors (f3's reconstruction names the type
  `PosQ`: the stream-position value). Body (identical in both):
  field 0 = the int sentinel DAT_00eaaa68, fields +8/+0xc/+0x10 = 0 —
  exactly the invalid-position object the neighbouring filebuf seek
  methods return on failure (f3 byte-matched FUN_00be6800 /
  FUN_00be68e0: `return PosQ(DAT_00eaaa68)`, in
  src/f3staging/f3blk_00be0000_o2.cpp). The twins differ only in stack
  cleanup (RET 0x10 vs 0x20) — the two seek overloads' arities. No code
  callers; reachable only through DATA slots 0x00ea9280 / 0x00ea9284 in
  the streambuf/filebuf vtable region (W6 datarefs). Statically-linked
  CRT library plumbing with no surface of its own. (Deciding context
  for the table/sentinel was read from the f3 source after the PC
  tunnel dropped mid-lane; the Ghidra bodies + W6 refs already in hand
  are the primary evidence and are consistent with it.)
- **00bff8f9 (2 B) + 00bff913 (35 B) → (ii).** One function in f3's
  model (bound, 37 B) whose f3 class name is `Init_atexit`: it walks a
  10-slot CRT init/atexit table (flag words at 0x1179ac0, function
  pointers at 0x1179abc, progress counter DAT_0106aaec) and calls each
  registered initializer whose flag is set. Ghidra split it into a
  2-byte `JMP` thunk (00bff8f9) into its own loop head (00bff913, the
  mid-body "function"). Sole caller: FUN_00d9a5f3 (10 B stub). MSVC
  CRT static-initialization plumbing — process-start machinery, no
  in-play surface.
- **00c07a25 (17 B) → (ii).** Internal block of the MSVC CRT `flsall`
  (its only caller, FID-named, at 00c07983; f3's index span for flsall
  0xc07983..0xc07a5d contains this VA): pushes the stream-table entry
  `[0x0117a770 + ESI*4]` and the index, and calls the per-stream flush
  helper FUN_00c07c30 (verdict (ii); island I0005 is an all-(ii) CRT
  cluster). CRT stdio plumbing.
- **00c1dec9 (46 B) → (ii).** Cleanup-epilogue block of the MSVC CRT
  `__sopen_helper` (its only caller, FID-named, at 00c1de2b; f3's
  index span 0xc1de2b..0xc1def7 contains this VA): it reads
  caller-frame locals (decompiler `unaff_EBP` — it is not a standalone
  function), clears the handle-in-use flag bit in the CRT file-handle
  table (array at 0x117a660, 0x38-byte entries), and calls
  `__unlock_fhandle`. CRT stdio plumbing.

No (i) and no (iii) outcomes: none of the 10 has an observable surface
of its own — four are geometric-predicate plumbing inside an (ii)
caller, two are CRT stream-position constructors behind a vtable, two
are one CRT init-table walker, and two are internal blocks of named
CRT stdio functions. **No new work items surfaced.**

### Updated reconciliation (exact)

| Verdict | Count |
|---|---:|
| (i) VERIFIED-owned / closed by reference | 13,984 |
| (ii) NOT-IN-PLAY / no observable surface | **6,478** (6,468 + 10) |
| (iii) WORK, already filed | 4 |
| (iv) needs-RE | **0** |
| **Total** | **20,466** ✓ |

Verified mechanically against `member_verdicts.tsv` after the row
updates: i=13,984 / ii=6,478 / iii-filed=4 / iv=0 over 20,466 data rows
(pre-update backup: `member_verdicts.tsv.bak-p12-1b`). The step-5
residue bound is unchanged (the 10 sat outside its sampling frame and
are now removed from the undecided set entirely, so the ≤147-function
95% bound now covers the whole 20,466 with no separate carve-out).

**P12-1b complete.** Phase 12-A triage is now fully decided:
20,466 / 20,466 functions carry a verdict, needs-RE = 0.
