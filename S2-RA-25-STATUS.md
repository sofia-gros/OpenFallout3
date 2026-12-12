# S2-RA-25 STATUS — independent re-audit of VV-28 (nipsysfieldmodifier.cpp, ledger-G072)

Lane: RA-25 (independent re-audit, step 2 phase ②). Date: 2026-12-07.
Judge ≠ implementer: this lane did not write the code judged.
Final form judged: commit 60ad09bce29836e4d5608df7adf015c9e76ac916 in
~/workspace/openfallout3/vm-drafts/vv-28/repo, module
crates/fo3_gamebryo_core/src/psys_field_modifier.rs.
Canon read directly by this lane: f3_decomp nipsysfieldmodifier.cpp
(FUN_00c32060 IsEqual, FUN_00c32120 LoadBinary, FUN_00c321f0 SaveBinary,
FUN_00c322b0 GetViewerStrings), base bodies in nipsysmodifier.cpp
(LoadBinary 0x00c318b0, IsEqual 0x00c31830, SaveBinary 0x00c31950,
GetViewerStrings 0x00c319e0), format helpers in nimain/niviewerstrings.cpp
(0x00a7d330 "--- %s ---", 0x00a7d5e0 "%s = %s", 0x00a7d550 "%s = %g",
0x00a7d370 "%s = true" / "%s = false").

## Verdict summary: 4 PASS / 0 MISMATCH — file is merge-ready (class (b) rows)

## Element-v1 traces and per-row verdicts

### 00ad18c0 IsEqual — PASS
Canon (FUN_00c32060), in evaluation order:
1. Base modifier IsEqual first; if false, return false. Base body
   (0x00c31830): IsSameAs(pkObject) && name-handle @+0x08 equal &&
   order @+0x0c equal && active byte @+0x14 equal, short-circuit &&.
   Target @+0x10 is NOT compared.
2. Field-object condition, one || chain, return false if true:
   (this.obj && !other.obj) || (!this.obj && other.obj) ||
   (this.obj && other.obj && !this.obj->IsEqual(other.obj)).
3. Scalar chain, return false if any: other.magnitude(+0x1c) != magnitude ||
   other.attenuation(+0x20) != attenuation ||
   other.use-max-distance(+0x24) != flag ||
   other.max-distance(+0x28) != max-distance.
4. Cached squared distance @+0x2c is never referenced. Else return true.
Port (`is_equal_to`): base call first with early return false; the identical
three-disjunct field-object condition in the same order; the four scalar
!= comparisons in canon order (magnitude, attenuation, use-max-distance,
max distance) as one || chain; squared distance not compared; else true.
Operand side in canon is `pkDest->f != this->f`, port is `other.f != self.f`
— != is symmetric (including NaN semantics), so the trace result is
identical. Every element corresponds 1:1. PASS.

### 00ad1980 LoadBinary — PASS
Canon (FUN_00c32120), in order:
1. Base load FUN_00c318b0 (= NiPSysModifier::LoadBinary 0x00c318b0):
   object-level base load; name read — fixed string if stream version
   < 0x14010001, string-table entry otherwise; order read (4 B);
   stream-state reset (#1); active byte read (1 B), active = (byte != 0).
   Target is NOT read (link step resolves it).
2. Second stream-state reset (apOwner->FUN_00a645b0()).
3. Read 4 B → magnitude @+0x1c (read byte counts accumulate into the
   stream position counter after each read).
4. Read 4 B → attenuation @+0x20.
5. Read 1 B → local flag; use-max-distance @+0x24 = (flag != 0).
6. Read 4 B → max distance @+0x28.
7. max_distance_squared @+0x2c = max_distance * max_distance.
Field object @+0x18 is NOT read.
Port (`load_binary`): base load (with reset #1 inside it, version branch
0x14010001, order u32, active byte, active = byte != 0), reset #2, then
f32 magnitude, f32 attenuation, u8 flag → use_max_distance = flag != 0,
f32 max distance, then max_distance_squared = max_distance * max_distance;
per-read byte-count accumulation reproduced; field object untouched.
Byte total for the table-branch stream: 4 (name index) + 4 (order) + 1
(active) + 4 + 4 + 1 + 4 = 22, confirmed by the scoped test. PASS.

### 00ad1a50 SaveBinary — PASS
Canon (FUN_00c321f0), in write order:
1. Base save FUN_00c31950: object-level base save; name object link;
   order as u32 primitive write (4 B); target object link; active as a
   1-byte boolean write.
2. SaveLinkID(field object @+0x18).
3. Magnitude f32 (4 B). 4. Attenuation f32 (4 B).
5. use-max-distance converted to unsigned char, written as 1 B.
6. Max distance f32 (4 B).
Squared distance @+0x2c is NOT written.
Port (`save_binary`): base save first, then field-object link ID, f32
magnitude, f32 attenuation, `use_max_distance as u8` written as one byte,
f32 max distance; squared distance absent. The scoped test verifies the
exact ordered 10-event save sequence. PASS.

### 00ad1b10 GetViewerStrings — PASS (with caveat 2 judgement below)
Canon (FUN_00c322b0), append order:
1. Base call FUN_00c319e0 first.
2. Heading: helper 0x00a7d330 over the class-name data string →
   "--- NiPSysFieldModifier ---" ("--- %s ---").
3. Helper 0x00a7d5e0("Field Object", field-object ? its name : "None")
   → "%s = %s".
4. Helper 0x00a7d550("Magnitude", +0x1c) → "%s = %g".
5. Helper 0x00a7d550("Attenuation", +0x20) → "%s = %g".
6. Helper 0x00a7d370("Use Max Distance", +0x24) → "%s = true" / "%s = false".
7. Helper 0x00a7d550("Max Distance", +0x28) → "%s = %g".
Port (`get_viewer_strings`): base call first, then exactly entries 2–7 in
order, with a %g formatter (6 significant digits, trailing-zero trimming,
exponent form outside [1e-4, 1e6)), the "None" fallback, and true/false
rendering. The scoped test verifies the exact 9-entry sequence (3 base +
6 derived) and the None/false variants. All of this row's own sequence
and format elements correspond 1:1. PASS.

## Caveat judgements

### Caveat 1 — IsEqual delegates the field object's IsEqual: PASS, seam noted
The delegation sits at exactly the canon call position: it is evaluated
only after the base comparison passes, only as the third disjunct of the
null-symmetry condition, only when both field objects are present, and
before the four scalar comparisons. The port reproduces that position and
short-circuit structure exactly. The delegated body belongs to the field
object's own class (a different canon file's row); the port's
FieldObjectState::is_equal_to (name comparison) is that class's model and
is NOT judged by this row's audit — it is recorded here as a seam for
that file's own re-audit. The seam does not block this row: every element
owned by this row (call position, order, guard conditions) matches. PASS.

### Caveat 2 — GetViewerStrings base-entry label literals: PASS for this row
The base call (FUN_00c319e0, nipsysmodifier.cpp — a different file's row)
formats its name and order entries with label literals held in binary
data strings (DAT_00e8b13c / DAT_00e8b128) whose text does not appear in
any canon source; the port's base entries use the member names m_kName /
m_uiOrder as labels. Judgement:
- Game-visible computation affected: NONE. GetViewerStrings only appends
  display strings to an array; it computes or mutates no game state, no
  save data, and no gameplay value. Viewer strings are a debug/modder
  surface only.
- The two unverifiable literals are sub-elements of the BASE function in
  another file, not elements of row 00ad1b10. Every element this row owns
  — base-call-first order, the heading format, and the six derived
  entries' labels, formats (%s / %g / true-false), value sources and
  append order — is fully verified from canon source text.
- Therefore the row PASSes at trace level for its sequence/format
  elements. The m_kName / m_uiOrder labels remain a flagged open
  sub-element of the base file's GetViewerStrings row, resolvable only
  against binary data, and are recorded here rather than hidden.

## Scoped test (run by this lane, fresh local clone)
- Clone: git clone --local from vm-drafts/vv-28/repo into
  ~/workspace/openfallout3/ra-25/repo, checkout 60ad09b
  (HEAD verified 60ad09bce29836e4d5608df7adf015c9e76ac916).
- Command: cargo test --offline -p fo3_gamebryo_core psys_field_modifier,
  under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR (~/workspace/openfallout3/ra-25/target,
  deleted after the run), toolchain 1.99.1.
- Result: **5 passed; 0 failed; 0 ignored; 1039 filtered out.**
  (load order + squared cache + both resets + 22-byte count + field object
  untouched; old-version fixed-string branch + zero flags; exact 10-event
  save sequence; IsEqual base-first / null symmetry / field-object
  inequality / each of the 4 values / squared NOT compared; viewer strings
  exact 9-entry sequence + None/false variants.)
- Note: a first test invocation was interrupted by a service restart
  before producing results; it was re-run from scratch and the counts
  above are from the completed re-run (log:
  ~/workspace/openfallout3/ra-25/test.log).

## Conclusion
All 4 rows PASS on element-level confirmation by an independent lane,
and the scoped test is green (5/5). Per VERIFICATION.md §4/§5 the file
nipsysfieldmodifier.cpp (ledger-G072, rows 00ad18c0 / 00ad1980 /
00ad1a50 / 00ad1b10) is merge-ready. This lane did not edit the ledger,
flip any row, or push anything.
