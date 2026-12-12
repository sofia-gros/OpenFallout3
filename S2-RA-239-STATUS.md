# S2-RA-239 状態 (独立再照合: f3blk_004e0000_o2.cpp 行 004ee3e0 / move_ref、VV-230 修正の検証)

- 実施: 2026-12-08。判定者≠実装者。VV-189／VV-230 の記録は主張として扱い、正典・バイナリで自己裏付け。
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (一致)。
- 正典: 自分で切り出し (f3blk_004e0000_o2.cpp 57037–57443行 → ra-239/scratch/canon_004ee3e0.txt)。プリアンブル込みで読了: CollisionObject::IsActive `(flags>>2)&1`、Enable(true)=`flags|=0xc` / Enable(false)=`flags&=~4`、Cell::IsInterior=`cellFlags&1`、Process::GetLevel=フィールド読取 (offset 0x28)、Ready=slot 0x288、Ref::GetWorld の inline 展開 (parentCell→無ければ GetPersistentCell→cell->FUN_004d3780)。fnv_FloatToInt は include/fnv_asm_helpers.h:25 の `fld`+`fistp` (現在の丸めモード) を確認。
- バイナリ照合 (ra-239/scratch/disasm.txt、objdump 0x4ee3e0–0x4ee89d): 正典と全点一致。本関数に .rdata 浮動小数定数は無く、関係定数は全て命令即値 (0xfffb / 0xc / push 1 / push 8 / sar 0xc) で再確認済み。

## 判定: PASS

要素単位の根拠 (バイナリ番地は実測):
- Get3D (slot 0x1d0) 呼出箇所は3つ: 0x4ee3ff (開始)、0x4ee7d8 (attached 節、IsActor slot 0xfc の短絡の後)、0x4ee888 (復元節)。後継は3箇所とも正典位置で新規呼出＋seq 消費。復元節は捕捉済み collision ポインタ ([esp+0x14]) へ `or word [eax+0xc],0xc` で、3回目 Get3D のノードではない — 後継の coll_flags 捕捉方式はこれと一致。
- IsActive: 0x4ee410 movzx flags、0x4ee416 `shr cl,2; test cl,1`。後継 `(flags>>2)&1` 一致。独立入力なし。
- Enable(false): 0x4ee422 `and eax,0xfffb` → 後継 `&= !4u16` 一致。Enable(true): `or 0xc` → 後継 `|= 0xc` 一致。
- IsPlayer (slot 0x100) 真時の短絡: dest 分岐 0x4ee4bf `jne` で FUN_0040bab0 (0x4ee4c8) を回避、world 分岐 0x4ee591/0x4ee59c も同形、world 別経路 0x4ee664 でも IsPlayer 呼出あり。後継の `!is_player() && !extra_has()` 連鎖は全箇所一致。
- FUN_004eb8f0 再呼出箇所は4つ: 0x4ee4df (dest、oldWorld 非null 条件付き)、0x4ee5b3 (world、呼出が先で oldWorld!=world 判定が後)、0x4ee73e (actor 節、FUN_00766d80==3 の後)、0x4ee85b (最終節)。後継は全箇所 seq 再呼出で、呼出/比較の順序も一致 (world 分岐は is_listed 先行)。
- FUN_00724400 再呼出: 0x4ee4fc / 0x4ee6a6 / 0x4ee790 / 0x4ee7a7分岐 / 0x4ee805 / 0x4ee82a の各経路で再呼出。後継 queue seq で一致。
- FUN_00433170: push 1 (=true) で 0x4ee55b (dest)、0x4ee63d (world target)、0x4ee69d (world kOldCell、moved 条件付き) の最大3回。後継 attach_check の位置・条件一致。
- GetPos (slot 0x1f4): 同セル控制器経路 0x4ee540 で1回、world 経路では 0x4ee5de (fld [eax]=x → fistp) と 0x4ee5f8 (fld [eax+4]=y → fistp) の2回別呼出、各々 `sar 0xc` (算術シフト、符号性は sar で確定) して FUN_00501d20 (0x4ee61b) へ。後継は x 用・y 用に2回呼び seq を別々に消費し `>>12` (i32 算術) — 一致。下書きの to_bits 再解釈は廃止済み。
- GetWorld: parentCell 有無で GetPersistentCell 呼出有無が変わる点まで後継のサブイベント記録と一致。
- 最終節 MarkChanged(8): parentCell 再読後の比較＋FUN_004eb8f0 再呼出＋プレイヤー参照ポインタ比較 (0x4ee864 `cmp esi,[0x107a104]`)。後継の is_player_ref ポインタ比較モデルと一致。

## fistp 境界値の自己検証 (ra-239/scratch/base/tests/ra_boundary_tests.rs、約28件、全通過)
- 偶数優先: 4095.5→4096、4094.5→4094、0.5→0、1.5→2、2.5→2、3.5→4。
- 負数側: -4095.5→-4096、-4094.5→-4094、-0.5→0、-1.5→-2、-2.5→-2、-3.5→-4。
- 非 .5: 4095.4→4095、4095.6→4096、-4095.6→-4096。
- NaN→i32::MIN、+∞→i32::MIN、-∞→i32::MIN、2^31 (2147483648.0)→i32::MIN、±3.0e38→i32::MIN (fistp 不定値 0x80000000 と一致)。
- 範囲内極値: 2147483520.0 (2^31 未満の最大 f32) →そのまま。-2147483648.0 ちょうど→i32::MIN (fistp でも同ビットパターン)。±0.0→0。
- 後継 float_to_int の範囲判定 `r >= -2^31 && r < 2^31` は上記全境界で fistp 意味論と一致することを確認。

## テスト再実行の実測 (flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 target、終了後削除済み)
- 後継コピー (ra-239/scratch/base): VV-230 テスト 11 passed / 0 failed (申告と一致) ＋ 自作境界テスト 1 passed / 0 failed。
- 自作 mutant (スクラッチ側コピーのみ、全て弁別成功):
  - RA-M1 float_to_int を round (half-away) 化 → world_branch_pos_and_float_to_int FAILED (10 passed)。
  - RA-M2 IsActive を bit3 化 → is_active_derived_from_flags / dest_different_full_order / restore_uses_third_get3d FAILED (8 passed)。
  - RA-M3 GetPos を1回呼出で x/y 兼用化 → world_branch_pos_and_float_to_int FAILED (10 passed)。
  - RA-M4 Enable(true) を or 0x4 化 → dest_different_full_order FAILED (10 passed)。

## 記録訂正・注記
- VV-230 の申告 (11 passed、mutant 3種弁別、差異3点) に誤りなし。訂正事項なし。
- 注記 (不一致ではない): 後継の seq 消費ヘルパ next() は列が尽きたら末尾要素を再利用する (テストハーネスの供給モデル)。呼出回数自体はカウンタで別途検証されており、正典意味論への影響はない。
- 台帳フリップなし、PC不使用、鍵素材不接触。target は全て削除済み。
