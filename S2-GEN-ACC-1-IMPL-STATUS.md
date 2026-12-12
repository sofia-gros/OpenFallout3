# S2-GEN-ACC-1-IMPL STATUS
Lane: S2-GEN-ACC-1-IMPL (ACC-1, 50 rows, strong-home canon files)
Worktree: A:\Project\openfo3-s2-w31 branch port/s2-w31 (to create, base int6 HEAD must be 36a19bd838f044476eb228d08cf767bd40547959)
Exe MD5 re-verified VM copy: cca1519163124089e768cfe336c416a5 OK
Scratch: ~/workspace/openfallout3/step2-scratch-gen-acc-1/

## Scope (50 rows, from prep primary_rows.tsv)
f3blk_004a0000 18, f3blk_00400000 5, f3blk_006a0000 3, f3blk_00500000 4, f3blk_00520000 1, f3blk_006e0000 4, f3blk_006c0000 3, f3blk_00bc0000 3, f3blk_00be0000 4, f3blk_007e0000 5

## Per-ledger baselines (live counts, before coding; 合格 = PASS+合格 verdicts)
- ledger-S001.tsv total 843: 未実装 760, 中身が違う 4, 現代化層 79, 合格 0
- ledger-S004.tsv total 636: 未実装 573, 中身が違う 11, 現代化層 44, 移植側のみ 8, 合格 0
- ledger-S007.tsv total 678: 未実装 543, 中身が違う 90, 現代化層 40, データ差異 1, 移植側のみ 4, 合格 0
- ledger-S008.tsv total 701: 未実装 395, 中身が違う 288, 現代化層 15, 移植側のみ 3, 合格 0
- ledger-S015.tsv total 550: 未実装 521, 中身が違う 6, 現代化層 19, 移植側のみ 4, 合格 0
- ledger-S016.tsv total 450: 未実装 385, 中身が違う 19, 現代化層 43, 合格 3 (PASS 1 + 合格 2)
- ledger-S017.tsv total 673: 未実装 617, 中身が違う 15, 現代化層 28, 移植側のみ 5, 合格 8
- ledger-G022.tsv total 384: 未実装 367, 中身が違う 2, 現代化層 15, 合格 0
- ledger-S023.tsv total 611: 未実装 523, 中身が違う 6, 現代化層 75, データ差異 1, 移植側のみ 3, 合格 3
- ledger-S024.tsv total 447: 未実装 305, 中身が違う 0, 現代化層 134, データ差異 3, 移植側のみ 5, 合格 0
All 50 ACC-1 candidate rows: verdict 関数がない未実装, port_location -/none (no existing implementation). None already-合格/現代化層.

## Stages
- [x] Inputs read (prep report, RULES, brief template); exe MD5 verified; ACC-1 row set extracted (50 exact)
- [ ] STEP 0 class-identification table
- [ ] Worktree w31 created + HEAD verified
- [ ] Implementation + tests
- [ ] Scoped cargo check per touched crate
- [ ] Local commit(s) + hashes recorded here immediately

## STEP 0 — class-identification table (own binary sweep: own_sweep.json in scratch; ALL 50 prep parameters confirmed byte-exact by my capstone sweep of the exe)
Legend: skeleton+param from EXE (own sweep); owner/field from ledger trace + decomp (identity only).
Verdicts: IMPL = confidently identified; EXCL-CLASS = owner is a decomp stand-in (S_/Cls_/Stub/OwnerNNN/WorldSpaceNNNN/O_/Obj/S::), no real class in decomp headers or landed tree (prep risk R1); EXCL-NAME = free constant/global function whose semantic identity cannot be grounded (any descriptive name would be invented).

### f3blk_00400000 (fo3_esm per prep precedent)
- S001:16 VA 0x004017d0 movzx eax,[ecx+0x4] int, owner S_004017d0 stand-in, field "m" — EXCL-CLASS
- S001:26 VA 0x004018a0 lea eax,[ecx+0x88] int*, owner FUN_004018a0_Owner stand-in, field unk88 — EXCL-CLASS
- S001:165 VA 0x00405e30 mov eax,0x54494e45 free __cdecl -> u32; decomp named tree defines 1414090309 as CHUNK_ID_ENIT_ID (e.g. src/fallout_shared/tesscriptfunctions_layout_support.h) — IMPL as enit_chunk_id in fo3_esm
- S001:166 VA 0x00405e40 lea eax,[ecx+0x6c] void*, owner S_00405e40 stand-in — EXCL-CLASS
- S001:204 VA 0x00408d80 mov eax,0x54495053 free __cdecl -> u32; decomp named tree defines 1414090835 as CHUNK_ID_SPIT_ID (same headers) — IMPL as spit_chunk_id in fo3_esm

### f3blk_004a0000 (fo3_esm)
- S004:301 VA 004ae330 mov al,[ecx+0x48] u8 NativeFlagOwner flag_48 — EXCL-CLASS (NativeFlagOwner occurs only in its own staging blocks)
- S004:302 VA 004ae340 mov al,[ecx+0x49] flag_49 — EXCL-CLASS
- S004:303 VA 004ae350 mov al,[ecx+0x4a] flag_4a — EXCL-CLASS
- S004:306 VA 004ae3a0 mov ax,[ecx+0x4c] i16 Cls_004ae3b0 m_4c — EXCL-CLASS
- S004:309 VA 004ae3e0 fld [ecx+0x54] f32 Cls_004ae510 m_54 — EXCL-CLASS
- S004:310 VA 004ae3f0 fld [ecx+0x58] Cls_004ae540 m_58 — EXCL-CLASS
- S004:311 VA 004ae400 fld [ecx+0x5c] Cls_004ae570 m_5c — EXCL-CLASS
- S004:312 VA 004ae410 fld [ecx+0x60] Cls_004ae5a0 m_60 — EXCL-CLASS
- S004:385 VA 004b1c70 lea [ecx+0xbc] void* AddrBc — EXCL-CLASS
- S004:537 VA 004ba420 mov eax,0x400 free extern-C -> i32 1024, no grounded identity — EXCL-NAME
- S004:553 VA 004bafb0 fld [ecx+0x6c] Stub004bafc0 unk6c — EXCL-CLASS
- S004:555 VA 004bafd0 fld [ecx+0x70] Cls_004bafe0 m_70 — EXCL-CLASS
- S004:557 VA 004baff0 fld [ecx+0x74] Cls_004bb000 m_74 — EXCL-CLASS
- S004:559 VA 004bb010 fld [ecx+0x78] Cls_004bb020 m_78 — EXCL-CLASS
- S004:561 VA 004bb030 fld [ecx+0x7c] FloatValueOwner value — EXCL-CLASS
- S004:563 VA 004bb050 fild [ecx+0x80] -> f64 IntAt80 — EXCL-CLASS
- S004:579 VA 004bc700 movzx [ecx+0x11d] Stub004bc700 unk11d — EXCL-CLASS
- S004:580 VA 004bc710 movzx [ecx+0x101] StandIn — EXCL-CLASS

### f3blk_00500000 (fo3_script)
- S007:19 VA 005010d0 fld [ecx+0xc8] WorldSpace1313 valueC8 (fabricated struct of unk fields) — EXCL-CLASS
- S007:20 VA 005010e0 fld [ecx+0xcc] WorldSpace1314 valueCC — EXCL-CLASS
- S007:32 VA 00501200 mov eax,[ecx+0x70] S_00501200 m — EXCL-CLASS
- S007:611 VA 0051e120 mov eax,901 free __cdecl, no grounded identity — EXCL-NAME

### f3blk_00520000 (fo3_script)
- S008:683 VA 0x0053dd00 mov eax,905 free __cdecl, no grounded identity — EXCL-NAME

### f3blk_006a0000 (fo3_esm)
- S015:48 VA 006a30c0 mov eax,0xc0 free __cdecl, no grounded identity — EXCL-NAME
- S015:229 VA 006a8d60 fld [ecx+0x28] ret4 Obj6a8d60 f28 (thiscall, 1 float arg ignored) — EXCL-CLASS
- S015:520 VA 006b75e0 fld1 ret12 free __stdcall(3 int args) -> 1.0f, no grounded identity — EXCL-NAME

### f3blk_006c0000 (fo3_save)
- S016:14 VA 006c0eb0 mov al,3 free __cdecl -> i8, no grounded identity — EXCL-NAME
- S016:230 VA 006ce2b0 mov al,[ecx+0x248] Owner6ce2b0 f — EXCL-CLASS
- S016:320 VA 006d4180 mov eax,0x15 free -> i32; decomp caller context casts this as a SaveGameManager method returning "version" but the binary is a free function using no this/global — identity conflict, not confident — EXCL-NAME

### f3blk_006e0000 (fo3_save)
- S017:4 VA 006e04b0 mov al,[ecx+0x1c] S_006e04b0 m — EXCL-CLASS
- S017:215 VA 006f0570 mov ax,0x20 ret4 free __stdcall(1 int arg) -> i16, no grounded identity — EXCL-NAME
- S017:364 VA 006f50b0 fld [esp+8] ret12 free __stdcall(int,float,int) -> arg b (stack-arg return) — EXCL-NAME (no grounded identity; also not a this-field row)
- S017:493 VA 006f7f20 mov eax,[ecx+0x13c] Owner006f7f20 value — EXCL-CLASS

### f3blk_007e0000 (fo3_save weak precedent)
- G022:22 VA 007e1280 mov al,[ecx+0xde] O_007e1280 v — EXCL-CLASS
- G022:125 VA 007eb080 mov eax,[ecx+0xb0] O_007eb080 v — EXCL-CLASS
- G022:126 VA 007eb090 mov eax,[ecx+0xb4] O_007eb090 v — EXCL-CLASS
- G022:221 VA 007f1400 fld [ecx+0x8c] Obj_7f1400 f8c — EXCL-CLASS
- G022:265 VA 007f8824 mov eax,[0xf71430] free __cdecl global load; global identity = canon address label only — EXCL-NAME

### f3blk_00bc0000 (fo3_bsa)
- S023:150 VA 00bc8610 mov eax,[ecx+0x154] S:: fld — EXCL-CLASS
- S023:152 VA 00bc8640 mov eax,[ecx+0x168] S:: fld — EXCL-CLASS
- S023:389 VA 00bd09b0 mov al,2 free __cdecl -> i8, no grounded identity — EXCL-NAME

### f3blk_00be0000 (fo3_render)
- S024:149 VA 00be7480 mov eax,[ecx+0x14278] S:: fld — EXCL-CLASS
- S024:170 VA 00be81b0 mov eax,[ecx+0x1b08] S:: fld — EXCL-CLASS
- S024:306 VA 00bf1a00 mov eax,0x387 (903) free __cdecl; Tile-factory adjacency in ledger is not evidence for this free function — EXCL-NAME
- S024:309 VA 00bf1b50 mov eax,0x388 (904) free __cdecl — EXCL-NAME

STEP 0 RESULT: implement 2 / exclude 48 (35 EXCL-CLASS incl. lea+stack-arg, 13 EXCL-NAME incl. 1 global + 12 constants... count check: EXCL-CLASS 35, EXCL-NAME 13, IMPL 2 = 50)

## Worktree
- [x] Telemetry: RAM free 65.2%, A free 107.8 GB, C free 30.9 GB, GPU 40C — all within limits (C close to 30 GB floor but above)
- [x] int6 HEAD verified 36a19bd838f044476eb228d08cf767bd40547959, tree clean
- [x] A:\Project\openfo3-s2-w31 created via git clone --local, branch port/s2-w31, origin re-pointed to GitHub URL, git identity sofia-gros <sofiagros4@gmail.com> set
- [x] STEP 0 done: implement 2 (S001:165 ENIT, S001:204 SPIT), exclude 48 (35 EXCL-CLASS, 13 EXCL-NAME)
- [x] Implemented: crates/fo3_esm/src/chunk_ids.rs (new) enit_chunk_id()->u32 0x54494E45, spit_chunk_id()->u32 0x54495053 + honest unit tests (expected values from exe immediates + decomp CHUNK_ID_* names); lib.rs +1 line (pub mod chunk_ids;). SHA-256 verified after scp; git diff = 1 insertion only.
- [ ] Scoped cargo check fo3_esm (private target A:\tmp\s2t-w31)
- [ ] Commit
- [x] Scoped cargo check: cargo check -p fo3_esm (CARGO_TARGET_DIR=A:\tmp\s2t-w31) Finished OK in 10.52s; no warnings from chunk_ids.rs (2 pre-existing lib warnings + thiserror manifest warning only). No cargo/rustc running against w31 at commit time (process list empty).
- [x] COMMITTED: 853c0cb1037da0acf33d1911a1b2aeb04d557742 on port/s2-w31 (fo3_esm only; one crate touched, so one commit). Tree clean after commit.
## Implemented rows (2)
- ledger-S001.tsv line 165 VA 0x00405e30 f3blk_00400000 mov eax,IMM ret, eax, IMM 0x54494e45 -> fo3_esm::chunk_ids::enit_chunk_id
- ledger-S001.tsv line 204 VA 0x00408d80 f3blk_00400000 mov eax,IMM ret, eax, IMM 0x54495053 -> fo3_esm::chunk_ids::spit_chunk_id
## Excluded rows (48) — full per-row table in STEP 0 section above
- EXCL-CLASS 35: this-field/lea/stack-arg rows whose owner is a decomp stand-in only (R1)
- EXCL-NAME 13: free constant/global functions with no grounded descriptive identity (incl. G022:265 global load and S017:364 stack-arg return)
## Ledger defects found
- None new in the ACC-1 set (prep D1/D2 are outside ACC-1). Note for repair list: S016:320 (VA 006d4180) trace/decomp treats a free constant function as a SaveGameManager method — identity conflict recorded in STEP 0, not a ledger edit.
