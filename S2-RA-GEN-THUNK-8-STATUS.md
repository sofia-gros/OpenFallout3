# S2-RA-GEN-THUNK-8 STATUS — RA G-B slice 8 (FINAL 39 G-B + 1 G-B′ = 40 rows)

Lane: S2-RA-GEN-THUNK-8 (VM, READ-ONLY re-audit)
Scope: GEN-THUNK slice 8 — ledger-S025 lines 712–750 (39 G-B, all ctor
0x005752c0, all 中身が違う) + ledger line 300 (G-B′, VA 0x00c8b9b0),
commit e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d, parent fa190db (GEN-THUNK-7).
Exe: playercam-work/Fallout3.exe MD5 re-verified this lane =
cca1519163124089e768cfe336c416a5 ✓ (exe arbitrates over ledger traces / lane prose)
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-8/
(audit.py, gbprime.py, gbprime.txt, exe_rows.json, committed.rs, parent.rs,
added_lines.txt, diff.txt)
RA-GEN-THUNK-7 record: FINAL (100/100 PASS, GB1/GB2/GB3 NON-BLOCKING) —
ctor 0x005752c0 cited from it and spot-verified below (constants match).

## VERDICT: 40/40 PASS (per-row, exe bytes vs committed code)
No row FAIL. SEAM-GBPRIME1: NON-BLOCKING (judgement below).
SEAM-GB1/GB2 slice-8 instances: NON-BLOCKING (RA-7 judgements cited,
slice-8 facts re-verified). Family closure 140/140 VERIFIED.

## Commit / diff proof
- PC w30: HEAD e738c2f, parent (git log %P) =
  fa190db26fe9f41c711e78d1cefc80842aab15a8 (GEN-THUNK-7) ✓; tree clean ✓;
  git show --stat = 1 file, +550 / −2
  (crates/fo3_ui/src/setting_collection.rs only) ✓.
- Fetched file SHA-256 = f39f42bf4fbbaf9da08736ecc5a80791f2d748f4463f5090705da03b04e233c5
  — identical to the PC certutil hash of the git-show blob AND to the
  lane's claimed transfer hash (cross-proof) ✓. No CRLF in transit.
- Parent file SHA-256 = 4446351fa944eaf889dddf96a35fcfde51be3279e2be760984e3e2b8f52d6a5c
  = RA-GEN-THUNK-7's committed-file hash ✓ (slice-7 anchor).
- Diff vs parent: exactly 2 deleted lines, both module-doc header count
  lines ("…139 件のうち / 最初の 100 件…" → "…139 件の全件 …と、
  メッセージハンドラ単一オブジェクト 1 件…"); insertions = header 3
  lines + main block 485 lines + test block 62 lines = 550 ✓.
  Everything else byte-identical to parent — the slice-7 (and all prior)
  prefix is untouched ✓.

## Ctor 0x005752c0 spot-verify (exe, gbprime.txt)
Full body disassembled: [obj+8] = name arg (2nd push), [obj+4] = value
arg (1st push), [obj+0] = 0x00de7728, singleton [0x01072b18] lazy-create
(alloc 0x114 via pool 0x01090a78 / call 0x86b930, init [+0x108]=0,
byte[+4]=0, [+0x10c]=0, [+0x110]=0, [+0]=0x00de76f4), call
[collection vtable+4] Register(obj), ret 8 — every constant identical
to RA-GEN-THUNK-7's record for family C ✓. (Improvement #21: cited +
spot-verified, not re-derived.)

## Per-row audit — 39 G-B rows (ALL, independent parse — audit.py)
Row set derived independently from prep sweep.json G-B skeleton sorted
by ledger line, entries 101–139 = lines 712–750; verdicts read from
ledger-S025.tsv directly: 39× 関数あるが中身が違う ✓. For each row:
pushes, mov ecx obj, ctor target, thunk push, name + value cstrings
from .rdata byte-exact, compared against the committed static +
VALUE_SETTINGS_SLICE8 table entry (family + order) + initializer fn:
- ctor target: 39/39 = 0x005752c0 (family C) ✓
- name / string-value bytes: 39/39 MATCH, 0 FAIL (all 39 arg2 are
  push-imm .rdata string pointers; string rule s-prefix ⇔ cstring
  holds, 0 mismatches). Byte-exactness includes the one irregular
  reading sRHand:DEFAULT = "1.0f, 1.0" (f present in exe AND port) ✓
- family in table + initializer fn: 39/39 = C; table order = ledger
  order 39/39 ✓
- thunk bodies: 39/39 mov ecx = the row's own obj, jmp 0x575420
  (family C dtor, per RA-7) ✓
- names unique 39/39; first byte: 39× 's' (0x73), 0× 'S' (0x53) —
  the family dtor's name-free gate never fires for slice 8 either ✓

## G-B′ deep audit — ledger line 300, VA 0x00c8b9b0 (exe, gbprime.txt)
Ledger row read directly: VA 0x00c8b9b0, verdict 関数がない未実装 ✓.
- Initializer body (7 insns, byte-exact): push 1; mov ecx, 0x0106e594;
  call 0x00aa5c40; push 0x00d87d20; call 0x00c00d1f; pop ecx; ret.
  Byte argument = 1 VERIFIED from the push immediate ✓.
- Ctor 0x00aa5c40 (thiscall, ret 4): call base ctor 0x0086c3e0
  (verified body: mov [eax], 0x00e27ebc — base vtable write);
  mov al, [esp+8]; mov byte [esi+4], al (the argument byte at +4);
  mov [esi], 0x00e89930 (derived vtable install);
  mov [0x0116d6c4], esi (global current-object store); return this.
  NO name, NO value word, NO collection Register ✓ — not a Setting ctor.
- RTTI at vtable 0x00e89930: COL 0x00eed54c → TypeDescriptor name
  ".?AVMessageHandler@@"; class hierarchy bases = MessageHandler,
  BSCoreMessage; base vtable 0x00e27ebc's COL → ".?AVBSCoreMessage@@"
  ✓. Type is MessageHandler : BSCoreMessage, as claimed.
- Atexit thunk 0x00d87d20: mov ecx, 0x0106e594; jmp dtor 0x00aa5c70 ✓.
- Dtor 0x00aa5c70: mov [esi], 0x00e89930 (reset to derived vtable);
  query global table at 0x0116d5a0 via call 0x005932b0 (out pair on
  stack); ONLY if return == 0 AND out.first == 0x46 AND out.second == 0:
  call 0x00bcd140 on the table (dispatcher-table removal) — key pair
  (0x46, 0) VERIFIED instruction-by-instruction ✓; then
  cmp [0x0116d6c4], esi — if equal, mov [0x0116d6c4], 0 (conditional
  clear) ✓; call base dtor 0x0086c3f0 (verified: writes base vtable
  0x00e27ebc) ✓.
- Port shape vs canon: static MESSAGE_HANDLER_OBJECT with flag byte 1;
  initialize_message_handler_object() sets CURRENT_MESSAGE_HANDLER =
  Some(&object) then registers the exit cleanup (same order as body:
  ctor call → onexit registration); run_message_handler_exit_cleanups()
  clears the current pointer ONLY on pointer identity (ptr::eq) —
  exactly the dtor's cmp-and-clear ✓. Every element of the lane's
  G-B′ claim is confirmed; no element contradicted.

## Seam judgements
- SEAM-GBPRIME1 (dispatcher-table query/removal + vtable resets not
  modelled): **NON-BLOCKING**. Reasons:
  (1) The row's own trace element — the 7-instruction initializer at
  ledger line 300 — does exactly three things: construct with arg 1
  (flag byte 1 at +4), store `this` into the global current pointer,
  register the exit cleanup. All three are modelled exactly and in
  order. The initializer itself never touches the dispatcher table,
  and neither does the ctor (no insertion anywhere in the init path;
  the table appears only inside the registered dtor).
  (2) The unmodelled removal lives in the dtor (0x00aa5c70), not the
  row body — the same structural position as the G-B family dtors'
  unmodelled side effects under SEAM-GB2 (vtable resets, gated name
  free), judged NON-BLOCKING by RA-GEN-THUNK-7. The one dtor effect
  on this object's own observable state — the conditional clear of
  [0x0116d6c4] — IS modelled, with the same pointer-identity condition.
  (3) The dispatcher table at [0x0116d5a0] has no port counterpart and
  nothing in the port reads it; the removal mutates only that external
  table's membership, so no trace element of THIS row can diverge
  observably in modelled state.
  (4) Vtable resets unmodelled = same accepted class as SEAM-GB2/GB3
  (port objects store no vtable).
  Latent note (not a blocker): if a future lane models the dispatcher
  table, the dtor's query/removal (key pair (0x46, 0), removal BEFORE
  the global clear) must be added at that point.
- SEAM-GB1 (slice-8 instances): NON-BLOCKING per RA-7 — family C uses
  the same canon Register 0x0042b500 / Remove 0x0042b5e0 as A/B; the
  39 names are unique per family and registered once, so the port's
  name-keyed SettingCollection reproduces the observable outcomes.
  RA-7's latent flag (1) (canon G-B duplicate diagnostic wording
  "…in list." vs port's "…in map.") applies to family C equally and
  is equally untriggered here (no duplicate names in slice 8).
- SEAM-GB2 (slice-8 instances): NON-BLOCKING per RA-7 — per-family
  exit cleanup ensure+Remove is what run_value_setting_exit_cleanups
  does; the 'S'-gated name free provably never fires for slice 8
  (0/39 names start with 0x53, verified above).
- SEAM-GB3: not re-opened by slice 8 (same statics + family
  initializer representation; RA-7 NON-BLOCKING stands).

## Disjointness (mechanical)
- Slice-8 39 names ∩ parent-file names = ∅; parent file holds exactly
  622 GameSetting names (522 G-A + 100 G-B) as claimed ✓
- Slice-8 39 names ∩ w05 S026 set (w05_9b3c.rs @ 9b3c3e31, 1,275
  distinct names, same source RA-GEN-THUNK-6/7 used) = ∅ ✓
- None of the 39 names occurs anywhere in ledger-S026.tsv text ✓

## Family closure — VERIFIED
- Ledger/prep census (classified.json + PREP-REPORT §2): G-B = 139
  rows, ctor split 0x0043b7f0 ×82 / 0x00491570 ×11 / 0x005752c0 ×46,
  plus G-B′ = 1 row.
- In-tree after e738c2f: VALUE_SETTINGS_SLICE7 table = 100
  (A 82 / B 11 / C 7, counted from parent file) + VALUE_SETTINGS_SLICE8
  table = 39 (C 39, counted from committed file) = 139 G-B
  (A 82 / B 11 / C 46) + the message-handler row (static + initializer
  + cleanup, committed) = **140/140 implemented in-tree** ✓.
  The committed census test asserts the same [82, 11, 46] totals.

## Naming grep over added lines (550)
FUN_ / DAT_ / Cls_ / GlobalObjectO2: 0 hits. Canon-address-style hex:
0 hits. PASS. The name "MessageHandler" in port code (type
MessageHandlerObject) is the canon RTTI type name — canon DATA read
from the exe's TypeDescriptor, not a decompiler identifier or an
address; acceptable on the same basis as the settings' own names.

## Stage
COMPLETE. READ-ONLY: no code changes, no ledger edits, no commits.
PC test counts (70→75) are the lane's claim, not re-run by this lane;
the verdict rests on the exe-bytes vs committed-code comparison.
