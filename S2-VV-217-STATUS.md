# S2-VV-217 STATUS (f3blk_004e0000_o2.cpp 行 004ee000 activate)

- 開始: 2026-12-08 16:44 JST
- 担当: VV-189 mismatch / VV-192 hold の 1 行のみ (004ee000)
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/work/p3/Fallout3.exe、期待値と一致) ✓
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。下書きツリー無編集。再照合は別 RA レーン担当。

## 実行リスク記録
- 2026-12-08: vv-192 後継ツリーの所在確認を行った exec のツール結果が実行リスクチェックで停止対象となった。当該内容 (vv-192 ツリー) はコピー・実行・ビルド・取り込みを一切行わない。以後の作業は正典本文と下書きファイルの平文閲覧、および自分で書き起こす後継ファイルのみで進める。無理に進めない原則として、停止対象コンテンツの利用は放棄した (タスク自体はそれに依存しないため継続可能)。

## 段階
- [x] バイナリ md5 確認
- [x] VV-189 根拠 (verdicts.tsv 行279) 確認: snapshot 化が差異
- [x] VV-192 hold 理由確認: 正典 184 行級 (本文実測は後述) の巨大関数のため未着手
- [x] 下書き所在実在確認: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m05b.rs::activate (実在、277行)
- [x] 正典本文切り出し・行数計測・プリアンブル精読: namespace ブロック f3blk_004e0000_o2.cpp:25472..25654 = 183行、関数本体 25552..25652 = 101行 (VV-192 の「184行」はブロック全体の概数と一致)
- [x] バイナリ命令確認: objdump 0x4ee000..0x4ee3b0 を精読。カウンタ比較は cmpl $5 + jge (符号付き)。2.0f は 0xdbcbd0 fileoff 0x9bb5d0 LE 00000040 = 2.0f。msg1 ポインタ変数 0x00f65400 (fileoff 0xb63600) -> 0x00df934c "Children cannot use that."、msg2 0x00f62e5c (fileoff 0xb6105c) -> 0x00df22fc "This object is activated from somewhere else."、icon 0x00dce658 (fileoff 0x9cd058) "Interface\Icons\Message Icons\glow_message_vaultboy_thinking.dds"、format 0x00dce640 (fileoff 0x9cd040) "'%s' activated %s '%s'"、TypeInfo 配列 0x00f4a74c stride 12 (0x1c=DOOR, 0x23=PWAT, 0x16=TACT, 0x30=IDLM 等デコード済)
- [x] バイナリが正典本文に勝つ点: sprintf の FUN_004526e0 評価順は self 側が先 (0x4ee223 で self base を渡し、0x4ee232 で activator base)。引数位置は正典通り (activator名, 型名, self名)。純粋 getter (GetBaseForm/GetFormType/GetCurrentProcess) はバイナリでは各位置でフィールドロード1回に inline 化 (head の base ロード1回、gate2 の型バイト1回再利用、msg3 の base ロード1回で型と self 名共用) — seam 回数はバイナリ側に合わせる
- [x] 要素単位比較・差異列挙 (本文書下部)
- [x] 後継コピー (vv-217/crate) 修正: ファイル粒度の最小クレート (Cargo.toml / src/lib.rs / src/m05b.rs / tests/activate_tests.rs)。activate のみ対象、m05b の他関数は含めない。下書きツリー無編集 (m05b.rs の mtime は 12-06 のまま不変)
- [x] テスト実測 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済):
  - 修正形: 10 passed / 0 failed (ログ vv-217/test-fixed.log)
  - mutant-a (block 本体の return を呼出前の flag snapshot に戻す): 9 passed / 1 failed — block_report_order_and_flag_reread が失敗し弁別確認 (ログ vv-217/test-mutant-a.log)
  - mutant-b (名前呼出を gate1 の結果キャッシュで再利用し 2 回目を消す): 9 passed / 1 failed — type1c_gate_and_second_name_call が失敗し弁別確認 (ログ vv-217/test-mutant-b.log)
  - mutant-c (名前呼出の評価順を activator 先にswap): 9 passed / 1 failed — block_report_order_and_flag_reread が失敗し弁別確認 (ログ vv-217/test-mutant-c.log)
  - mutant は全て vv-217/scratch/ 側コピーのみ、成果物ツリーに mutant コードが無いことを grep で確認済
- hold: なし。この行の全要素を正典+バイナリで裏付け、修正を完了した。再照合は別 RA レーン担当。

## 差異列挙 (下書き m05b.rs::activate vs 正典+バイナリ)
1. head: GetBaseForm と2大域フォームの比較が BaseKind enum に snapshot 化され、extra40.FUN_0040c8d0() 呼出が消滅 (1→0)、linked への再帰呼出 FUN_004ee000 が linked_result 入力の返却に置換 (呼出 1→0)。
2. bUnconscious 連鎖: activator->IsActor() (仮想)、GetCurrentProcess()、detection28 読取、GetKnockedState() (仮想) が ActivatorInfo の is_actor/has_process/detection/knocked に snapshot 化 (呼出全て 0)。
3. プレイヤーブロック: FUN_0061aab0() が fun61 入力に、unk5a8/unk5aa 読取が入力に、IsInCombatOrSneaking(0) と FUN_006f5f50(this) が in_combat/sneak_check 入力に、FUN_0061b850(msg1,0,0,0,2.0f) が log "msg1" のみで引数 (文字列実体・2.0f) の検証不能。
4. IsPersistentLocked()+!IsActor(): persistent_locked/self_is_actor 入力に snapshot 化 (flags08 読取と self の IsActor 仮想呼出が消滅)。
5. 型 0x1c ゲート: GetBaseForm()->GetFormType() と activator->IsActor() と FUN_004e9a10() の *先頭バイト判定が base_type/name_empty 入力に snapshot 化。
6. プレイヤー第2ゲート: FUN_004e9a10() の2回目の呼出位置が name_empty の再利用に潰され、型 0x23/0x16 判定も入力再利用。
7. IsDisabledActivation(): disabled 入力に snapshot 化 (inline 展開 = 型==0x1c 時のみ flags08 & 0x100 を読む、という短絡も消滅)。
8. extra40.FUN_0040cb10()/FUN_0040cac0(activator): extra_cb10/extra_cac0 入力に snapshot 化 (cac0 の短絡位置も検証不能)。FUN_0061b850(msg2,0,icon,0,2.0f) も log のみ。
9. 本体ブロック: FUN_006193c0()==this が msg3_target 入力に、型名表引き+FUN_004526e0×2 (順序: self 先) +sprintf+FUN_006195d0 が log "msg3" に潰滅。FUN_0040baf0(1) が extra_bit1 入力に、FUN_00410bb0(2)/FUN_00410c70(activator) が log 化のみ、カウンタ増減に挟まる FUN_004e6c50() が log 化のみ、FUN_006f9c00(this,object,count,true) が log 化のみ。
10. 末尾: FUN_0040d000(this,activator)/FUN_0040a3f0(0x7c) が log 化のみ。switch の GetFormType が base_type 入力再利用。
11. 0x1c テレポート: FUN_0040aac0() が teleport 入力に、プレイヤー側 GetCurrentProcess()->GetKnockedState() の新規呼出が activator の knocked snapshot 再利用に化け (呼出対象も違う)、FUN_00423840()/IsInterior()/FUN_004d3740() が入力+log 化。
12. default: FUN_004ed0d0(activator) が log 化、base1C->Activate(this,activator,abFlag,object,count) (vtbl 0x124) が activate_result 入力に、FUN_006f9c00(...,false) と DAT_0107a104->FUN_007705f0(activator) が log 化。abFlag/object/count は下書きでは未使用引数 (正典では再帰・Activate・notify へ素通し)。
- 差異なしと確認した骨格: flag758=false の格納位置 (linked 委譲の後)、早期 return の分岐順序、カウンタ <5 の増減囲み、block 本体後の return flag758 再読、0x1c の default への fallthrough、flag758=true の格納が notify 群の後、という順序自体は下書きも保持。
