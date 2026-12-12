# S2-RA-REHOME-BESPOKE-4-XD — Independent Element Re-Audit (RA pool)

Lane: S2-RA-REHOME-BESPOKE-4-XD (VM-side, read-only; no code edits, no ledger edits, no commits)
Target: commit `9be18615a7103f02d79567ff987f26c068c95611` on `port/s2-w56`
(worktree `A:\Project\openfo3-s2-w56`; parent = int6 @ `0865b66c5718b03d8a08e8b45982f57b573be767`)
File: `crates/fo3_gamebryo_core/src/extra_data.rs` (+274/−0)

Binary under audit reference: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
MD5 verified at lane start: `cca1519163124089e768cfe336c416a5` ✓ (matches brief)

## Rows under audit (enumerated BEFORE auditing — ledger-S001)

| # | Ledger line | Function | Class | Notes from brief |
|---|-------------|----------|-------|------------------|
| 1 | L434 | `state_outputs_for_type_30` | A | calls L754's `StateValueAtC`, landed via INT-26 |
| 2 | L543 | `set_byte_for_type_14` | B | additive arm `set_payload_byte_at` (+0xC) |
| 3 | L544 | `add_bits_to_byte_for_type_14` | B | additive arm `set_payload_byte_at` (+0xC); canon SECOND lookup must be preserved |
| 4 | L545 | `clear_bits_from_byte_for_type_14` | B | additive arm `set_payload_byte_at` (+0xC); canon SECOND lookup must be preserved |
| 5 | L546 | `set_dword_at_1_for_type_14` | B | additive arm `set_payload_dword_at` (+0x10 → `field_10`) |

Shared elements for L543–L546: create path via existing `get_or_create_for_type_14`;
removal via the GATED `remove_by_type_if_present(14)`.
All arms keyed by TYPE BYTE (14), never by variant name.

## Pins to verify

- (i) Removal in L543–L546 = GATED entry-addressed path (canon 0x40ecb0) — NOT ungated
  remove-by-type (0x40a3f0), NOT remove-by-entry-found helpers with different gating.
- (ii) L544/L545 preserve canon's SECOND lookup.
- (iii) `set_payload_byte_at` RMW is exactly `(value & !0xFF) | byte` at +0xC
  (§7.4 discriminating case: plant 0x1234_5609, store 1 → 0x1234_5601).
- (iv) `set_payload_dword_at` writes +0x10 and lands in `field_10`.
- (v) L434 defaults order: 1.0 then 0 written first, then float/code conversions in canon
  order; callee is the landed `StateValueAtC`.
- (vi) All arms keyed by TYPE BYTE (14), never by variant name.

## Naming grep

No decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2), no canon addresses in
code/comments/tests of the diff.

## Batch tripwire (from records)

Baseline 288/0 → 293/0 with 5 named new tests.

## Progress log

- 2026-12-05 20:21 JST — lane started; rows enumerated; binary MD5 verified.
- Records read: ANALYSIS (§2/§7 pins), XD-IMPL status, GEN-B4/RA-B4 records.
- Commit verified on PC: `9be18615a7103f02d79567ff987f26c068c95611`, parent
  `0865b66c5718b03d8a08e8b45982f57b573be767` (INT-26), 1 file +274/−0.
  extra_data.rs blob at the commit: `6e665e530f832aa71e8259a5c417df95a411ca8b`
  (pre-image blob f22c1d9 per the diff header).
- w27 flipped bodies fetched @ cbe269d (git grep with context; PowerShell slicing
  proved unreliable and was abandoned) and element-compared.
- Binary independently disassembled (capstone, this lane): 0x410b60, 0x410bb0,
  0x410c10, 0x410c70 incl. found-branches 0x410b8b/0x410bf3/0x410c57/0x410c9a,
  0x40d110, and the head of 0x40ecb0.
- Tripwire verified from the impl lane's actual PC logs
  (A:\Project\openfo3-re\staging\s2w56-baseline.log / s2w56-postedit.log).

## VERDICTS — all 5 rows PASS

### L434 `state_outputs_for_type_30` (class A) — PASS
- Binary 0x40d110: `fld1; fstp [out_float]` (1.0 written FIRST), `mov [out_code], 0`
  (SECOND), both before the lookup `push 0x1e (30); call 0x40a4c0`; present →
  `call 0x41df00` (StateValueAtC) → `fstp [out_float]`, then `call 0x41df40`
  (StateCode) → `[out_code]`. Port order identical: defaults 1.0 then 0, then
  `StateValueAtC::new(state).value()`, then `StateCode::new(state as i32).code()`.
- State read: canon's callees read [entry+0xC]; port reads
  `payload_dword_at(0xC)` — ExtraDataValue1E arm @2189 = `data as u32` ✓.
- Callee identity: `StateValueAtC` present at the audited commit (FP cap 34485c0 via
  INT-26) with the binary table {0:0.25, 1:0.5, 2:0.75, _:1.0}; `StateCode` present.
  Test expectations (state 1→0.5/−1, 4→1.0/0, 0→0.25/1) match both bodies.
- w27 body element-identical (modulo seam names get_extra_data→get_by_type,
  payload_dword→payload_dword_at+unwrap_or(0), arm always Some for this variant).

### L543 `set_byte_for_type_14` (class B) — PASS
- Binary 0x410b60: lookup type 0xE; absent + value==1 → ret; absent otherwise →
  0x40b050 (get-or-create) → `mov byte [entry+0xC], bl`; found-branch 0x410b8b:
  value==1 && dword[entry+0x10]==0 → `push 1(value); push entry; call 0x40ecb0`;
  otherwise byte store at +0xC. Full-dword ==1 compare, low-byte store.
- Port reproduces every branch/order; store via the new shared byte arm.

### L544 `add_bits_to_byte_for_type_14` (class B) — PASS
- Binary 0x410bb0: first lookup → current = movzx byte[+0xC] or default 1;
  `or ebx, arg` (full dword); **SECOND lookup call 0x40a4c0 at 0x410bd2**; found
  branch 0x410bf3 = L543 tail (vanish iff full-dword result==1 && [+0x10]==0 →
  0x40ecb0; else store bl). Port: computes new_value, then re-runs the whole
  presence tail on a fresh `get_by_type(14)` — second lookup preserved in canon
  order (pin ii ✓). Full-dword ==1 compare and `as u8` store truncation match.

### L545 `clear_bits_from_byte_for_type_14` (class B) — PASS
- Binary 0x410c10: same shape; `not eax; and ebx, eax` on full dwords; second
  lookup at 0x410c36; found branch 0x410c57 identical tail. Port
  `current & !mask` + identical tail ✓ (pin ii ✓).

### L546 `set_dword_at_1_for_type_14` (class B) — PASS
- Binary 0x410c70: absent + value==0 → ret; absent otherwise → 0x40b050 →
  `mov dword [entry+0x10], edi`; found branch 0x410c9a: byte[entry+0xC]==1 &&
  value==0 → `push 1; push entry; call 0x40ecb0`; otherwise dword store at +0x10.
- Port matches; store via the new dword arm @0x10 → `field_10`, the exact inverse
  of the read arm @2245 (0xC→value, 0x10→field_10) (pin iv ✓).

## Pin verification results

- (i) **Removal = GATED 0x40ecb0 path — VERIFIED.** Binary: all four rows call
  0x40ecb0 with (entry pointer, 1); no call to 0x40a3f0 anywhere in the four
  bodies. 0x40ecb0's own head takes the entry from [esp+8] and null-gates it
  (`test ebp,ebp; je exit`) — entry-addressed, gated. Port: all four wrappers call
  `remove_by_type_if_present(14)` (grep of added lines: exactly 4 calls, no other
  remove variant); that seam's body @6559-area = gated lookup first, only then
  `remove_by_type`, no-op when absent.
- (ii) **Second lookup in L544/L545 — VERIFIED** in binary (0x410bd2 / 0x410c36)
  and in the port (fresh `get_by_type(14)` tail after the read/compute).
- (iii) **Byte RMW — VERIFIED.** New arm @2500:
  `v.value = (v.value & !0xFF) | value as u32` at byte_offset 0xC — the exact
  inverse of the read arm @2397 (`value as u8`) and of canon's byte store at
  [entry+0xC]. Discriminating case present in the new test: plant
  `value=0x1234_5609, field_10=0x55`, `set_byte_for_type_14(1)` →
  `payload_dword_at(0xC) == 0x1234_5601`, field_10 untouched (0x55) (§7.4 case).
- (iv) **Dword arm — VERIFIED.** New arm @2351 in `set_payload_dword_at`:
  `byte_offset == 0x10 => { v.field_10 = value; true }`; read-back arm @2245 maps
  0x10→field_10. Test asserts create leaves payload @0xC at ctor value 1 and a
  store of 0 with byte0≠1 touches only the second word.
- (v) **L434 defaults order + callee — VERIFIED** (see L434 above): 1.0 then 0
  written first; conversions in canon order float-then-code; callee is the landed
  `StateValueAtC` (FP cap), sibling `StateCode` already on int6.
- (vi) **Keyed by TYPE BYTE — VERIFIED.** Binary pushes 0xE (14) / 0x1E (30);
  port wrappers pass literal 14/30 to `get_by_type`/`remove_by_type_if_present`/
  `get_or_create_for_type_14` (which passes 14 to `get_or_create`); the variant's
  `type_id()` = 0x0E @2038. No variant-name keying anywhere.

## Supporting seam re-judgements (analysis §7)

- §7.1 lookup seam: `get_by_type` re-read at the audited commit — presence-bit
  gate (`has_type`) first, then cache, then scan by type byte. Cache grep: only
  ever initialised all-None and invalidated (all-None); never populated with a
  Some — observable behaviour = presence-gated scan, as judged. PRESERVED.
- §7.3 get-or-create: `get_or_create_for_type_14` @6762-area constructs
  `ExtraIntValue0E::new(1)` (value 1, field_10 0 — struct/new verified @572).
  PRESERVED.
- §7.4 arms: both arms additive only; the diff's hunks touch no existing line
  (+274/−0 confirmed by git show --stat and hunk inspection).

## Naming grep (on the diff)

- Decompiler identifiers FUN_/DAT_/Cls_/GlobalObjectO2: **NONE**.
- Canon VA patterns (0x004xxxxx / 0x40xxxx / 0x41xxxx) in added lines: **NONE**
  (only structural offsets 0xC/0x10, mask 0xFF, and test data values appear).

## Batch tripwire

Baseline 288 passed / 0 failed → post-edit **293 passed / 0 failed**, read from
the impl lane's actual PC logs (s2w56-baseline.log line 391 area;
s2w56-postedit.log line 365). The 5 named new tests all present in the post-edit
log under `rehome_bespoke4_xd_tests`: state_outputs_for_type_30_default_then_
follow_entry_state, set_byte_for_type_14_stores_creates_and_removes,
add_bits_to_byte_for_type_14_ors_with_default_one,
clear_bits_from_byte_for_type_14_ands_with_default_one,
set_dword_at_1_for_type_14_stores_creates_and_removes. Diff confined to
extra_data.rs, +274/−0. Tripwire satisfied.

## Disclosed / modelled elements (named explicitly)

- Callee 0x40ecb0 (removal) remains an **unimplemented, modelled callee** on the
  gate list; on int6 its contract is modelled by `remove_by_type_if_present`.
  NON-BLOCKING per RA-B4 gate item 2 / analysis §7.2 — call pattern (entry, 1)
  re-verified by this lane in all four binary bodies.
- Callee 0x40a4c0 (lookup) likewise modelled by `get_by_type` (§7.1 above).
- Callee 0x40b050 (get-or-create) is 合格/landed; only ctor values re-verified.
- L434 inherits L754 StateValueAtC's disclosed ≥5 fall-through to 1.0 (UB class,
  owner's 2026-12-05 ruling; analysis §7.5) through its callee — not a surface of
  this diff; the FP slice carries it.
- No other unproven or modelled elements in these 5 rows.

## Flags

None. No tool result was flagged in this lane. All PC access read-only
(git log/show/grep/rev-parse via ssh-pc.sh, windowless); no code, ledger, or
commit actions taken.

