# S2-RA-S003-NEXT22 — independent element re-audit of commit 54f6e93 (NEXT22, 10 rows)

Method: own objdump (GNU objdump 2.42, intel syntax) of all 10 bodies from VM Fallout3.exe
(MD5 cca1519163124089e768cfe336c416a5 — matches brief), function slices bounded by the next
known body; file-image constants read from the exe bytes via PE section mapping; port read from
the lane's VM copy of animation_dispatch.rs, verified content-identical (modulo CRLF) to the
committed verify2 tree extracted from the commit archive (tar SHA-256 466d7ee4…). Ledger traces
in ledger-S003.tsv used only as a cross-check; the binary arbitrated every element.
No ledger edits, no code edits, no PC work.

## Per-row verdicts

- 0045cc40 — **FAIL** (one element). Verified from binary: result=true initially; gates
  player [0x107a104] non-null → node(0) call (0x76ff40) non-null → global [0x106deb0] non-null,
  else false. Node-match branch returns the input query call 0x61ac60(0x40c, 0) result directly.
  Else: flag word [0x1079858]+0x244 >>1 &1 → false; thread-local read (fs:0x2c array indexed by
  [0x1179af4], field +0x24c) vs own field +4 → false (trace's named global is indeed a TLS read —
  correction CONFIRMED); view query 0x619160 true → false; final = NOT manager query
  ([0x107a0d8]→0x432e10) — correction CONFIRMED. Port matches all of this EXCEPT the node-1
  comparison: binary compares own node [esi+8] against the raw node(1) result, so own-node==0
  with node(1)==null is a MATCH (enters the input-query branch). Port compares
  `Some(self.node) == (env.player_node)(1)`, so node token 0 vs None is NOT a match and falls
  into the else branch — a different result in that corner. Fix is one line (compare against
  `player_node(1).unwrap_or(0)` or make the seam return the raw token). All other elements PASS.
- 0045cda0 — **PASS**. Guards header+8 / node+0xc / updated byte bit0. Fade via node vcall
  +0x1d0 then +0x10, field +0xb4. Threshold constant read from exe bytes at 0xdbe0e0 =
  9.999999747378752e-06 (bits 0x3727c5ac) = Rust f32 1e-5 exactly; fcomp/test ah,0x41 semantics
  give (false,4) iff fade < threshold, (true,4) otherwise incl. NaN — port's `<` matches.
  Flag calls (true,1) always; manager (0xad5a50) non-null AND its test 0xae6f40 keyed by the
  reference's field +0xc with arg false → (false,2) else (true,2); corrections CONFIRMED.
  Old/new child z via node+0xa0 array → first child → +0x60, read before/after the header
  update call (time [this+0xd0], old z); z store at this+0x18 = new−old (f32); updated bit set.
  Port order and values match (fade folded into the fade_value seam — NON-BLOCKING, see seams).
- 0045ce90 — **PASS**. Both objects (+8/+0xc) required. Gate verbatim: counter [0x106cd30]
  signed > 1, blocked byte [0x107ba58] clear, own byte bit 0x2 clear, global flag
  ([0x1079858]+0x244 >>1 &1) clear → set own bit 0x2 and return. Port gate matches (counter as
  i32 > 1). Main path: params = float [this+0xd0] + bytes [true,false,false,false,false];
  inners (object+0xc) interlocked-incremented first-then-second; clear calls (arg 0) on both
  objects in order; apply vcall +0xa4 on the FIRST object only with (params, 0); restore calls
  with the inners in order; releases second-then-first, destroy via vcall +4 when the decrement
  reaches zero. Port matches element-for-element (interlocked ops modelled as plain counts —
  NON-BLOCKING single-threaded modelling, same precedent as prior slices).
- 0045d6a0 — **PASS** (full recursion/jump-table re-derived). Entry: map at this+0xdc via
  0x45c6e0, hit && sequence call (−1) non-null → return code. High-bit block: recurse
  (code&0x7fff, true); low-byte xor equal → return result; else special helper 0x54bf80 true
  AND ((code−3) ^ result) low byte == 0 → return result. Player block: [this+4]==player global
  AND this == player anim-instance call (arg true) AND code&0x7000 != 0; kind table at
  0xf5aca8, stride 36 (index*9 dwords), kind = first dword, indexed by code&0xff; kind 4..=6 →
  recurse (code&0xfff, true) with the same xor/special checks. Special step: fallback=true
  (the fallback lives in the arg slot [esp+0x1c] — port's local matches), code += 0xfffd
  FULL-WIDTH −3 (correction CONFIRMED), restart. Index-helper (0x54b780) kind 5..=6 → 0.
  0xf00 block: section helper 0x54b760: 3 → lookup (code&0xf2ff)|0x200, return (code&0xf0ff)|0x200;
  2/4 → plain only; other → lookup (code&0xf4ff)|0x400 first, return (code&0xf0ff)|0x400; then
  plain lookup code&0xf0ff. Repeated high-bit block (xor check only, no special check — port
  matches). Alternate block gated on (code as u16) != 0: jump table at 0x45d9cc re-read —
  index 7→(code&0x7f00)|3, 8→|4, 9→|5, 10→|6; recurse(other, true); low-byte xor equal →
  return result. fallback → 0. 0x7000 block: recurse (code&0xfff, true), xor check. Low byte
  zero → 0. Else fallback=false, code &= 0x7f00, restart. Port matches every branch, mask and
  order. (The lane's two corrected tests were re-derived: variant-lookup masks
  (0x900 & 0xf4ff)|0x400 = 0x400 and return (0x900 & 0xf0ff)|0x400 = 0x400 — binary semantics
  CONFIRMED; the implementation was not changed to fit the tests, the tests were fixed to the
  binary — correct direction.)
- 0045dca0 — **PASS**. Object at this+0xc required (checked before any write). Own position
  this+0x1c = zero-point global [0x108ec68..]; object rotation at +0x34 = 9 dwords copied from
  file image 0xf72574 — read from exe bytes: (1,0,0, 0,1,0, 0,0,1) exactly = port
  IDENTITY_MATRIX; object position at +0x58 = zero point. Controller chain: first at object+0xc,
  next at +0x30; kind test is an RTTI parent-chain walk (vcall +8, walk +4 parents, compare
  0x1091f5c) modelled as is_reset_kind; matching controller's interpolator (vcall +0xc4, arg 0)
  gets its own RTTI walk (compare 0x1091f64) modelled as the interpolator's is_reset_kind; only
  then the ported reset 0x45c870 runs on it. Port matches (RTTI walks as kind flags —
  NON-BLOCKING: the walk's only observable outcome is the boolean, fully determined).
- 0045de40 — **PASS**. Stream (global 0x1079ca4) writes in order: dword +8, dword +0xc,
  dword +0x14 (size 4 each via 0x6db460), one has-target byte (size 1). With target: result
  byte starts 0xff; the context arg's map (context+0xdc) is looked up with the key produced by
  call 0x54bef0 on [base+0x10]+8; on a hit the check call (vcall +0x18) runs with
  this = THE LOOKED-UP ENTRY (the lookup writes its out-value over the context arg slot —
  verified from the stack layout) and arg = target; result byte written either way; target's
  save call 0x49cbb0 (time arg) runs unconditionally on this path. Port matches (key call
  folded into the supplied group_key value — NON-BLOCKING, the key is exactly that call's
  return; base deref on target path = port's expect, crash-equivalent).
- 0045e6c0 — **PASS** (with the explicit diagnostics-seam judgement below). Size starts 0;
  block call (0x6daa00 on the stream) true → 6; += 0x1a — both DWORD adds. Per slot (8): key
  word at +0x4c (stride 2) != 0xff && != 0xffff → += 0x11 DWORD; object at +0xe0 (stride 4)
  present → its size call 0x49cb90 added as a WORD add. Record: override at +0x11c else base
  at +0x118; record-size row 0x45df10 called with (actor_or_0, record), WORD add. Then += 1
  DWORD; stream version byte [stream+0x80] >= 0x40 → += 1 DWORD. Add widths in port are exact
  (dword vs word_add) — correction CONFIRMED. Actor nuance: binary does NOT stop on a failed
  actor test (vcall +0x100) — it proceeds with actor=0, calls the record row, and then faults
  reading [0+0x80] in the extra chain; the port panics before the record call. Both paths fault
  with no return value and no defined side effect in between (the record row is a pure size
  computation) — judged crash-equivalent, NON-BLOCKING. Extra chain (process call via
  [actor+0x80] vtable +0x34, model call with the global name [0x106e7dc], holder vcall +0xc,
  count word +0xa6 > 0, first entry [+0xa0][0], kind find 0x424d50 against the data blob at
  0x1091f04, map lookup 0xbea7b0 keyed from [0x106e7e0], out non-null, size call 0x49cb90)
  adds (size + 4) into the low word only when every gate passes — port's actor_extra_size seam
  returns exactly that found size with all gates inside the seam: NON-BLOCKING (every gate is
  a null/empty check whose only outcome is the Option).
  DIAGNOSTICS SEAM JUDGEMENT (explicit, as briefed): the tail fires only when the byte at
  [0x1079d20] is set AND the stream info [stream+0x88] is present; the format call 0xc24b70
  receives (format string at 0xdb4360 — read from exe: "GetSaveSize(): %-5i for form %08X %s
  with flags %08X ending at line %i in file %…", size = final low word, form id = [info],
  name = form-lookup 0x455190(id) then its vcall +0x130, flags = [info+0x5], line 0x155f,
  path string at 0xdbe1a0 — read from exe: "c:\_Fallout3\Platforms\Common\Code\Fallout
  Shared\Animation.cpp"). The port does not implement any sink: it emits one SizeDiagnostic
  {size, form_id, name, flags, line: 0x155f} to the environment's report seam under exactly
  those two gates, in the binary's position (after the extra add, before the return). The
  row's own behaviour — when the report fires and with what values — is fully determined by
  the caller row; the two omitted values (format, path) are fixed file-image constants of
  the call site, not behaviour. This is a caller-side call INTO the sink, not the sink body
  itself (the excluded diagnostics-sink rows are the sink's own bodies). Judged
  faithful-without-inventing-a-sink: NON-BLOCKING. The row may flip on this seam.
- 0045ed80 — **PASS**. Size = 0; reference (arg2) present && form's exclusion test (vcall
  +0x22c, arg 0) false → size = 0x45e6c0 (this slice's save_size; its stack arg is the form
  pointer — port passes the actor as a supplied value, consistent). Size written as 2 bytes
  to the stream. The SAME gate is then re-evaluated (exclusion test called a second time —
  correction CONFIRMED) → 0x45e890 save-state call. Port matches, both tests, both orders.
  0045e890 stands only as the save_state seam: this row's behaviour is fully determined
  (call-or-not, with the reference and form) without knowing 0x45e890's body — NON-BLOCKING.
- 0045fba0 — **PASS**. Five args (type, group, action, time, index), ret 0x14. Slot remap:
  type 0x14 → 1 (mov ebp,1), type 0x15 → 4 (lea ebp,[eax+4] with eax=0 after the subtract
  chain), else type itself; arrays: sequences at +0xe0 (dword stride), actions at +0x5c
  (dword stride), groups at +0x4c (word stride). Action −1: stop row 0x45db50 called FIRST
  with (original type, 0.0); group (word) != 0xff and map hit → sequence vcall +0x10 (index)
  called TWICE (null test, then fetch — correction CONFIRMED); fetched sequence stored at
  sequences[slot] and activated via 0x8aecd0 with (0, false, 1.0, 0.0, 0, false). Other
  action: NO HasGroup call exists in the binary (correction CONFIRMED) — the map is looked
  up twice; first hit gates everything; second hit's sequence (single fetch, no null test)
  goes to the blend row 0x45f400 with (sequence, group, original type); the action is stored
  at actions[slot] whenever the first lookup hit — INCLUDING when the second lookup misses
  (jump to the store at 0x45fc97) — port's nested if-let reproduces this exactly. Both paths
  end with groups[slot] = group (word) and [this+0xd0] = time. Port matches. (Port's
  expect on the second −1-path fetch vs the binary storing a null result: reachable only if
  the same pure fetch changes its answer between the two calls — outside the seam contract;
  NON-BLOCKING modelling note, same as the lane recorded.)
- 0045fcc0 — **PASS**. Index (word) == 0xff → 0; map (this+0xdc) miss → 0; item's test call
  (vcall +0xc) TRUE → 0; entry call 0x45ca00 (item, key, −1) null → 0; else blend row
  0x45f400 with (entry, index, −1), result returned. Port matches every gate and the blend
  seam's argument set. (Note: the first stack arg is the key and the second the index —
  the lookup overwrites the index arg slot, as in 0045d6a0; port's (key, index) signature
  is faithful.)

## Seam judgements (summary)
- NON-BLOCKING, with reasons stated per row above: KeyedMap/DirectKeyTraits (hit/miss and
  out-value identical for the same entry set; bucket choice is internal), 0045cc40's supplied
  globals/TLS value/query bools, 0045cda0's folded fade chain and child-z chain (read twice,
  as the binary reads it), 0045ce90's plain-count interlocked modelling, 0045d6a0's special /
  index / kind-table / section helpers (all are pure queries whose outputs the row consumes
  verbatim; the kind table stride and values were verified against the binary's addressing),
  0045dca0's RTTI kind flags and the ported 0x45c870 call, 0045de40's SaveSink + key/check
  seams, 0045e6c0's record-size seam (0x45df10 is a ported, passed row; the seam takes
  exactly its (actor, record) arguments), actor-chain extra seam, diagnostics report seam
  (explicit judgement above), 0045ed80's 0045e890 save-state seam, 0045fba0's stop seam
  (0x45db50, ported/passed) and blend seam (0x45f400), 0045fcc0's item test/entry seams and
  blend seam. No seam stands in for an unported body whose behaviour is not fully determined
  by its caller row — and 0045cc40's FAIL is a port-code element, not a seam.
- 0x45f400 (blend) remains a seam only in both callers; its own row is not in this slice
  and is not flipped by this audit.

## Naming grep
animation_dispatch.rs (and the lib.rs registration line) grepped for FUN_ / DAT_ / Cls_ /
GlobalObjectO2 / canon addresses (0045…, 0x45…, row addresses): ZERO matches. Data constants
present are the binary's own call arguments/data (0x40c query code, 1e-5 threshold, identity
matrix, 0x155f line) — not identifiers. CLEAN.

## Flip-ready list
- Flip-ready (9): 0045cda0, 0045ce90, 0045d6a0, 0045dca0, 0045de40, 0045e6c0, 0045ed80,
  0045fba0, 0045fcc0.
- NOT flip-ready (1): 0045cc40 — FAIL on the node-1 null-equality element above; a one-line
  port fix (raw-token comparison for the player_node(1) check) plus re-audit of that element
  would make it flip-ready. No other element of the row is in doubt.
