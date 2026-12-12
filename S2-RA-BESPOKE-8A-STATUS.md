# S2-RA-BESPOKE-8A — VM re-audit of L614 (canon 0x004139e0) — COMPLETE

Lane: S2-RA-BESPOKE-8A (READ-ONLY; no code edits, no ledger edits made)
Subject: commit deec2ff97a511f581bda70cf1228586e920ebec4 on branch port/s2-w67, base ef78ff4
File: crates/fo3_gamebryo_core/src/extra_data.rs (+162/-0) — `set_package` wrapper + bespoke8a_get_or_create_tests (8 tests)
Row: ledger-S001 L614 (canon 0x004139e0), ctor 0x41d9e0

## VERDICT: PASS — L614
No diverging element found. The finisher's report (S2-BESPOKE-8A-FIN-STATUS.md) and the
impl lane's binary proof (S2-BESPOKE-8A-IMPL-STATUS.md) are accurate in every particular
I could check. Test counts (384 baseline → 392 post-edit on PC) not re-run — VM
read-only lane; the PC test run is the finisher's record.

## Provenance / integrity checks
- Exe MD5 VERIFIED by me: cca1519163124089e768cfe336c416a5
  (~/workspace/openfallout3/playercam-work/Fallout3.exe, md5sum).
- ALL canon evidence below is from MY OWN disassembly this lane (capstone, scratch
  ~/workspace/openfallout3/step2-scratch-ra-bespoke-8a/: mydis.py, row_4139e0.txt,
  ctor_41d9e0.txt). The impl lane's disasm.txt was NOT used as evidence.
- Port file obtained via PC `git show deec2ff:...` → scp (inline quoted options).
  Local `git hash-object` = 4444f7cb7c2432ff0671eb5968e1da3ee586168d = PC
  `git ls-tree deec2ff` blob SHA-1. MATCH. Base file hash 30f01e3a2038d9961f954c54960a6d4ccab83413
  also matches the diff index line (30f01e3..4444f7c).
- Diff vs ef78ff4 (PC `git diff`, fetched and read in full): exactly 1 file,
  +162/-0, 2 hunks only — the `set_package` wrapper (@@4604) and the EOF test module
  `bespoke8a_get_or_create_tests` (@@13202). No other region touched. L554 untouched.

## Canon record (MY disassembly)
Row 0x4139e0 (thiscall, ret 0x18; esi = arg1 package; args: package, value, options, f1, f2, f3):
- esi=[esp+0x1c]=package; `test esi,esi / je 0x413a43` — the gate block runs ONLY if package != null.
- Gate 1: ecx=package, call 0x5a49a0; `test al,al / je 0x413a21` (false skips the type test);
  `cmp byte [esi+0x20],1 / jne 0x413b24` (return). ⇒ pred1 true AND type-byte[+0x20] != 1 → return.
- Gate 2: call 0x5a4a20(package); `test al,al / jne return`. ⇒ pred2 true → return.
- Gate 3/4: al = byte [esi+0x20]; `cmp al,0x18 / je return`; `cmp al,0x17 / je return`.
- Lookup: push 0x19, ecx=list, call 0x40a4c0 → eax=entry.
- Null package (0x413b09): `test eax,eax / je return`; SECOND lookup push 0x19 call 0x40a4c0;
  if non-null: push 1, push entry, call 0x40ecb0 (remove-entry). Absent → return (no-op).
  The second lookup has no interleaved mutation — remove-if-present is element-equivalent.
- Non-null + present (0x413acf): stores — dword [eax+0x10]=arg2 (value), dword [eax+0x14]=arg3
  (options), byte [eax+0x18]=low byte arg4, dword [eax+0xC]=esi (package), byte [eax+0x19]=low
  byte arg5, byte [eax+0x1A]=low byte arg6. (Instruction order +0x10,+0x14,+0x18,+0xC,+0x19,+0x1A;
  no interleaved calls ⇒ final state is the observable.)
- Non-null + absent (0x413a58): push 0x1C, alloc call 0x86b930; on null → push 0 / call add
  0x40a320 with null (owner UB class); else ctor 0x41d9e0 with stack args in declaration order
  (package, value, options, f1, f2, f3 — verified by stack-offset accounting through the push
  sequence at 0x413a74–0x413a90), then push result / call add 0x40a320.
Ctor 0x41d9e0 (thiscall, ret 0x18): dword [eax+0xC]=arg1 (package); dword [eax+0x10]=arg2 (value);
dword [eax+0x14]=arg3 (options); byte [eax+0x18]=arg4 low byte; byte [eax+0x19]=arg5 low byte;
byte [eax+0x1A]=arg6 low byte; header byte [eax+4]=0x19, dword [eax+8]=0, [eax]=vtable 0xdb6ffc.
Alloc size 0x1C ⇒ no field beyond +0x1A exists in this object.

## Element-by-element comparison (port = deec2ff file, wrapper at line 4622)
- Signature: `set_package(&mut self, package: FormRef(u32), value: i32, options: i32,
  flag_18/19/1a: bool, first_package_check: bool, second_package_check: bool, package_type: u8)`
  — canon args first, in canon order; the three gate inputs appended after (family precedent).
- Gate: port `if package != 0 { if first_package_check && package_type != 1 { return; }
  if second_package_check { return; } if package_type == 0x18 || package_type == 0x17 { return; } }`
  — gate ORDER and conditions verbatim vs canon; merging the 0x18/0x17 returns into one `||`
  is exact (both are bare returns, nothing observable between them); gate skipped entirely
  for a null package, exactly as canon's `je 0x413a43`. PASS.
- Lookup: `get_extra_package()` / `get_extra_package_mut()` = get_by_type(0x19) — the
  0x40a4c0(0x19) equivalent. PASS.
- Null package: port `if package == 0 { if get_extra_package().is_some() {
  remove_entry_of_type(0x19); } return; }` — remove_entry_of_type removes the first
  type-0x19 entry, the same entry canon's lookup + second lookup + 0x40ecb0 removes;
  absent → no-op. PASS.
- Present: port stores all six — package_data=package (+0xC), field_10=value (+0x10),
  field_14=options (+0x14), flag_18/19/1a (+0x18/+0x19/+0x1A) — and returns. PASS.
  (value/options as i32 store the raw dword bit-identically; tests pin -7/-3.)
- Absent: port `add(ExtraData::ExtraPackage(ExtraPackage::new(package, 0, value, options,
  flag_18, flag_19, flag_1a)))` — ExtraPackage::new's parameter order (package_data,
  serialized_len, field_10, field_14, flags) verified at line 638 of the tip file, so the
  call constructs exactly the ctor's six fields at the ctor's offsets, with
  serialized_len=0. PASS.

## Disclosed seams — all NON-BLOCKING
(a) Caller-supplied gate inputs: predicates 0x5a49a0 / 0x5a4a20 and the type byte at
    package+0x20 are Package-object state, never list state (BESPOKE-7 L359/L532
    precedent). The gate ORDER inside the wrapper is faithful (verified above) and the
    null-package gate-skip is faithful AND pinned by test 8 (blocking gate inputs
    true/true/0x17 still remove). NON-BLOCKING.
(b) Port-only `package_data_serialized_len`: the canon object is 0x1C bytes ending at
    +0x1A; neither the ctor nor the row's present-store writes any such field — it is
    unobservable anywhere in this row's trace. Port constructs it 0 on create and
    leaves it untouched on present (pinned by tests 6 and 7, the latter pre-seeding 7).
    NON-BLOCKING.
(c) Allocator failure: canon pushes the null allocation into add 0x40a320 — the standing
    owner UB exclusion (2026-12-05 ruling). The port's value construction has no such
    path. NON-BLOCKING.
- Observation (not a divergence): canon stores the LOW BYTE of each flag argument
  verbatim; the port models the flags as bool — the variant's pre-existing field types,
  not introduced by this commit. Within the flags' boolean domain the stored byte is
  0/1 either way; the established family model. No input class in the modelled domain
  diverges.

## Tests (all 8 read line-by-line in the diff; expectations canon-derived, none snapshot the implementation)
1. package_gate_first_check_with_non_one_type_leaves_list_untouched — pred1=true, type=2
   on a present entry: canon returns before the lookup; test asserts all six original
   values kept and count still 1. ✓
2. package_gate_first_check_with_type_one_proceeds — pred1=true, type=1: canon falls
   through (jne not taken) → create proceeds. Type-1 pass-through pinned. ✓
3. package_gate_second_check_returns_without_creating — pred2=true → return, empty list. ✓
4. package_gate_type_0x18_returns_without_creating ✓
5. package_gate_type_0x17_returns_without_creating ✓
   (Tests 3–5 each isolate one gate condition, per the brief.)
6. package_absent_creates_entry_holding_all_six_fields — all six asserted
   (package_data 0xABCD, field_10 -7, field_14 42, flags t/t/f) + serialized_len == 0. ✓
7. package_present_stores_all_six_fields — all six overwritten asserted + serialized_len
   left at its pre-seeded 7. ✓
8. package_null_removes_present_entry_and_ignores_gate_inputs — absent+null with blocking
   gate inputs (true, true, 0x18) is a no-op; present+null with blocking inputs
   (true, true, 0x17) removes. Pins both the removal and the gate-skip. ✓

## Naming / scope
- Naming grep on added lines (163 `+` lines incl. header): no FUN_/DAT_/Cls_/GlobalObjectO2. Clean.
- Diff confined to the wrapper + test module (2 hunks, +162/-0, one file). ✓

## Scratch
~/workspace/openfallout3/step2-scratch-ra-bespoke-8a/ (mydis.py, row_4139e0.txt,
ctor_41d9e0.txt, extra_data_deec2ff.rs, extra_data_ef78ff4.rs, diff.txt).
PC temp files (A:\tmp\ra8a_*) deleted after fetch.
