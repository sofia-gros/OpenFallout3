# S2-W2-NICONTROLSEQ-FIX4 status — transition helper default duration (w19, port/s2-w19)

- Lane: S2-W2-NICONTROLSEQ-FIX4 (implementation fix, code only — NO builds/tests in this lane).
- Base: PC worktree A:\Project\openfo3-s2-w19 @ 0e2fde9 (FIX3 head), branch port/s2-w19, clean tree verified via PC git before editing.
- Flagged element (from S2-RA-NICONTROLSEQ-R2-STATUS.md): transition helper row 008aee80, default-duration branch — port used `effective_time = 0.0` under a "runtime-initialized/unproven" disclosure; the canon constant slot 0x00DBF91C file image reads a concrete non-zero f32.

## Step 1 — Arbitration (VM copy of Fallout3.exe, ~/workspace/openfallout3/playercam-work/Fallout3.exe): STATIC VALUE GOVERNS

- PE section map (hand-parsed in this lane): slot 0x00DBF91C lies in `.rdata` (VA range 0xD9B000–0xF4567C), section characteristics 0x40000040 = INITIALIZED_DATA | MEM_READ — NOT writable. File offset 0x9BE31C, bytes `17 b7 d1 38` = bit pattern 0x38D1B717 = f32 9.999999747378752e-05 (≈0.0001). Independently re-read in this lane, matches the R2 record.
- Write scan (exhaustive): a raw byte scan of the whole file image for the slot's little-endian VA bytes `1c f9 db 00` finds exactly 19 occurrences, ALL in `.text`, and every one is the operand of `flds 0xdbf91c` (opcode `d9 05`, an x87 FLD **read**). Full objdump disassembly grep confirms: 19 references, all `flds`; zero store/mov/arithmetic instructions reference the slot (no `fst`/`fstp`/`mov` to that address anywhere). Any absolute-addressed write would necessarily contain those 4 VA bytes, so the scan is exhaustive for direct writes; the address is also never materialised into a register as an immediate (no other occurrence form exists).
- Relocation check: parsed all 461,048 `.reloc` entries — NONE targets the slot's RVA (0x9BF91C), so the loader never patches the slot's contents either.
- Reading site named by the record confirmed in this lane's own disassembly of the transition helper (0x008aee80): 0x8aee96 `fldz`, 0x8aee98 `fcomps` time argument, branch at 0x8aeea1; when the argument is NOT > 0, 0x8aeea3 `flds 0xdbf91c` loads the constant and 0x8aeea9 `fstps` stores it over the effective-time stack slot. Read-only use, exactly as the R2 record describes.
- **Conclusion: no runtime code writes the slot before (or after) any read; the file-image value governs.** Proceeding to Step 2 (fix) per the brief — the STOP branch does not apply.

## Step 2 — Fix (done, committed)

- Port file: crates/fo3_render/src/controller_sequence.rs only (+5/−3, verified via PC `git diff` before commit; nothing else touched).
- Change 1 (new constant, beside the existing FLT_MAX sentinel constants at the file head):
  `pub const DEFAULT_TRANSITION_DURATION: f32 = f32::from_bits(0x38D1B717);` — the exact re-read bit pattern of the canon slot (0x38D1B717 = 9.999999747378752e-05, verified in this lane by decoding the bits). `f32::from_bits` follows project precedent (e.g. crates/fo3_nif/src/blocks/bhk.rs, crates/fo3_esm/src/records/image_space.rs).
- Change 2 (`transition_to_target`, default-duration branch): the `effective_time = 0.0;` assignment and its two-line "runtime-initialized / unproven" disclosure comment are replaced by `effective_time = DEFAULT_TRANSITION_DURATION;`. The branch condition (`effective_time <= 0.0`) and all other elements are unchanged.
- Naming grep on the committed diff (PC `git diff | findstr` for FUN_ / DAT_ / Cls_ / GlobalObjectO2): zero hits. The only new name, DEFAULT_TRANSITION_DURATION, is descriptive; no hex-address identifiers (0x38D1B717 is the constant's bit-pattern value, not an address).
- Commit: **5b66890** on branch port/s2-w19, stacked on 0e2fde9 (FIX3 head), local only, no push. Message: "S2 fix4: NiControllerSequence transition default duration = canon static constant (row 008aee80)". Identity sofia-gros <sofiagros4@gmail.com>. PC `git status` clean after commit.
- Exact diff:

```diff
@@ -19,6 +19,10 @@ pub const NEGATIVE_FLT_MAX: f32 = -3.402823466e+38;
 /// 原典の正の無限大センチネル (+FLT_MAX)。最初のキー時刻フィールドの初期値。
 pub const POSITIVE_FLT_MAX: f32 = 3.402823466e+38;
 
+/// 原典の既定移行時間（約 0.0001 秒）。移行ヘルパへ 0 以下の時間が渡された
+/// 場合に使われる既定値。原典の静的定数のビットパターンのまま表す。
+pub const DEFAULT_TRANSITION_DURATION: f32 = f32::from_bits(0x38D1B717);
+
 /// モーフ用テキストキーの接頭辞。バイナリ実測で "m:"（長さ 2）。
 pub const MORPH_TEXT_KEY_PREFIX: &str = "m:";
@@ -1303,9 +1307,7 @@ impl ControllerSequence {
         self.deactivate(0.0, true);
         let mut effective_time = time;
         if effective_time <= 0.0 {
-            // 原典の既定移行時間はランタイム初期化される定数で、静的には
-            // 確定できない（未証明）。0 のまま扱う。
-            effective_time = 0.0;
+            effective_time = DEFAULT_TRANSITION_DURATION;
         }
```

- NO builds/tests run in this lane (per brief). Follow-up: scoped re-audit of this element + CK + batch for the w19 stack at 5b66890.
- STEP2-STATUS.md Per-file state: one-line entry appended.
S2-W2-NICONTROLSEQ-FIX4 done.
