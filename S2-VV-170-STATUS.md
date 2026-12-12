# S2-VV-170-STATUS — 004348e0 専任修正レーン

開始: 2026-12-08 13:07 JST
対象: 正典 f3blk_00420000_o2.cpp の 004348e0 の1行のみ
バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5（work/p3/Fallout3.exe）

## 正典範囲
- セグメント: 正典ファイル 9977行〜10827行（namespace f3m_004348e0、約850行）
- 関数本体: 10729行〜10815行（Mgr::FUN_004348e0）
- 構造体定義部（9978〜10728行）: Ref/Cell/Obj3/BaseForm/Tree/Node/Node18/Mgr16/Settings の
  フィールド・仮想スロット配置が本体の前提

## 進捗
- [x] VV-163 主張・VV-166 hold 記録の確認（主張として扱い、以下で自己裏付け）
- [x] 正典本文全読（9977〜10827行）
- [x] バイナリ objdump 照合（0x4348e0〜0x434c10）
- [x] 定数機械照合: 200.0 double = fileoff 0x9b7500 の LE double（fldl 0x9b8b00）、
      1.0f = fld1 (0x434b80)、0x1000 (push 0x434ae7)、キャスト型トークン
      0x00f460fc / 0x00f493dc（0x434b04/0x434b09 の push で確認）
- [x] 要素トレースメモ作成（vv-170/trace.md）
- [x] 実装（vv-170/crate、lib.rs に全転写。hold なし＝正典 9977〜10827行の
      セグメント全体、関数本体 10729〜10815行の全要素を転写）
- [x] 弁別テスト 16件全合格（実ログ確認。flock 直列化、CARGO_BUILD_JOBS=2、
      専用 CARGO_TARGET_DIR 使用、終了後に target 削除済み）
- [x] 旧形ミューテーション確認: scratch/mutant に旧形欠陥4種（キャストトークン
      脱落／最終 notify の照会 snapshot 化／カウンタ u32 化／bit24 ガード除去）を
      再導入し、対応テスト3件（tree_height_full_args_and_order、
      main_path_full_sequence_and_u16_wrap、effect_priority_and_short_circuit）が
      失敗することを確認

## 下書きの実差異（自己裏付け済み、trace.md に詳細）
VV-163 の主張（キャスト5引数の1引数化）はバイナリ 0x434b02〜0x434b11 で裏付け。
加えて下書きには v100（最大3回呼出）・FUN_00424eb0（最大2回呼出）・
FUN_004e6ad0 / FUN_004e9160 / FUN_00432e30(2) / FUN_004e6d80 / v1bc / v1f4 の
フィールド snapshot 化、unkaa の u32 化（正典は u16 addw）、byte_b の独立
フィールド化（正典は flags bit24）があったため、全て呼出・生フィールド形で再転写した。

## 定数の機械照合
- 200.0: fileoff 0x9b7500 の LE double = 200.0（fldl 0x9b8b00）
- 1.0f: fld1 (0x434b80)
- 0x1000: push (0x434ae7)
- 型トークン: 0x00f460fc (0x434b09 push) / 0x00f493dc (0x434b04 push)
- 乗算は f32→f64 昇格の fmull (0x434b8f)、変換は fistpll 切捨て (0x434bae)

台帳フリップはしていない。再照合は別 RA レーンの担当。
