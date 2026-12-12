# S2-RA-LOADSAVE-T3-2-FIX — Independent Re-Audit of T3-2 Fix

Lane: S2-RA-LOADSAVE-T3-2-FIX (VM, READ-ONLY — no ledgers/code edited)
Scope: ONLY the previously-failing element — item-load helper 0x8b17d0 @ 008b1865 priority version gate.
Fix commit: 8fe09ad56ba6746af11d79ed6f929450c5bc7068 on PC A:\Project\openfo3-s2-w13 (port/s2-w13), parent fae132c, tree clean, 1 file +31/−14 (independently recounted from `git show`: 31 added / 14 removed lines).
Committed file SHA-256: 5a9e179cbc39102fed9f5a1503b89bc50af24f494c95ee8360a6debc3b9b63ad — matches fix-lane record.
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 — VERIFIED.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-t3-2-fix/ (fix.diff.txt, helper_dis.txt, committed_file.rs).

## Verdicts
| VA | Row | Verdict |
|---|---|---|
| 008b19a0 | NiBlendInterpolator Load | **PASS** — gate element now exact |
| 008b3c60 | NiBlendAccumTransformInterpolator Load | **PASS** — inherits corrected behaviour via Blend Load call |

## 1. Diff scope — exact
`git show 8fe09ad` hunks are confined to: doc comment on BlendInterpItemLoadFields; `load_blend_interp_item` signature (+stream_version) and its gated priority read; the 2 call sites in `load_blend_interpolator`; 3 test fixtures (modern, mid-regime, accum). No other function's body appears in the diff → the 6 previously-PASS rows' bodies are byte-identical to fae132c.

## 2. Disassembly (own capstone run on VM exe copy, helper 0x8b17d0)
- 008b1865: `cmp dword ptr [edi + 0xd8], 0xa01006e; jae 0x8b18a1` (edi = stream, +0xd8 = version field; jae = unsigned ≥, so exactly 0x0a01006e takes the byte path).
- ≥ path (0x8b18a1): read size set to 1 (`mov dword ptr [esp+0x2c], 1`), destination `lea edx, [ebx + 0xc]` — single byte read directly into item+0xc.
- < path (0x8b1878): 4-byte read (ebp=4) into stack temp; 008b188f `cmp eax, 0x80000000; jne` → equal: `mov byte ptr [ebx+0xc], 0x80`; else `mov byte ptr [ebx+0xc], al` (low byte).
- Port now: `if stream_version >= 0x0a01_006e { stream.read_u8() } else { priority_from_u32(stream.read_u32()) }`, and committed `priority_from_u32` = `raw == 0x8000_0000 → 0x80, else raw as u8` — exact match on both regimes and at the boundary.

## 3. Call sites / inheritance
Both call sites pass `load_blend_interpolator`'s own `stream_version` parameter (the same variable driving that function's 0x70/0x6e/0x6c gates — not a constant): modern branch (≥0x0a010070) line 1973, legacy branch line 1992. `load_blend_accum_transform_interpolator` (line 2097) passes its own `stream_version` into `load_blend_interpolator` (lines 2104–2106) → BlendAccum Load inherits the corrected item behaviour.

## 4. Fixtures — expectations derived from the binary layout, not port output
- Modern (0x0a010070): base 1 + flags 1 + size 1 + threshold 4 + 4 bytes + 4 f32 (16) = 27; item = resolve 4 + weight 4 + norm 4 + priority **1 byte 0x80** + ease 4 = 17 → 44; single resolve 4 → **48** ✓ (asserted 48; priority asserted 0x80).
- Accum (0x0a010070): blend part identical → 48; transform item = 8 f32 + 8 f32 + 9 f32 = 100 → 148; accumulated transform 8 f32 = 32 → **180** ✓ (asserted 180).
- Mid-regime (0x0a01006f, legacy branch): base 1 + size byte 1 = 2; item 17 (priority 1 byte) → 19; manager byte 1 → 20; threshold 4 → 24; only-highest byte 1 → 25; count/single bytes 2 → 27; resolve 4 (≥0x6c) → 31; single-time 4 → 35; high/next bytes 2 → **37** ✓ (asserted 37; fixture now loads 1 item with full assertions: resolve 7→1007, weights 1.0/2.0, priority byte 0x80, ease 3.0).
- Legacy (0x0a01006d): NOT touched by the diff (no hunk) and still correct — item priority encoded as u32 0x12345678, asserted priority 0x78 (low-byte conversion), position 51.

## 5. Naming grep
Over the diff's changed lines (+31/−14): zero matches for FUN_/DAT_/Cls_/GlobalObjectO2 and zero canon addresses (0x0a01_006e is a version data value).

Stage: DONE — PASS on the element for both rows.
