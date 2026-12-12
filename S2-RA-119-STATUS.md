# S2-RA-119 独立再照合ステータス — f3blk_00580000_o2.cpp 不一致29行（VV-102/VV-102F 修正分）

判定者: RA-119（実装者 VV-102/VV-102F とは独立）。判定根拠は正典本文
（f3_decomp/src/f3staging/f3blk_00580000_o2.cpp および vv-99/work/canon 抽出）のみ。
VV-102/VV-102F の記録・テスト結果は根拠にしていない。テストは本レーンでは未実行（未実測）。

## 結果: 29行 全件 PASS（MISMATCH 0 / 保留 0）
詳細は ra-119/verdicts.tsv。

## 重点確認
- 005969d0: 正典 switch を文単位で確認。case 0 は if(count!=1){ case 1 本体; break; } の後
  default へ fallthrough。mode0/count==1 の無条件選択化は正典と一致。
- 00583a40: 全面書換えを正典全文と要素照合し一致（合成順・finalScale・設定ペア線形式・
  rating 基準 base・adjustedFactor の double チェーン・bonus の (float)(AV+double定数)）。
  bonus_add/skill_scale/default_skill/final_scale_value は入力シーム（関数内の捏造定数返しではない）。
- VV-102F のテスト側修正2件の結論を正典で検証し、どちらも正しいと確認:
  - t_normalize_adjust (005850b0): 正典は coeff*v が f32 積、offset/divisor が double、
    和が double→float。実装は正典どおりで旧期待値が誤り。
  - t_round_count (00584a00): 正典の丸めはステップ丸めヘルパー FUN_0047ca30(u,1.0f)。
    旧テストの切り捨てシームが誤り。実装の t チェーン（VV-102 修正）も正典形と一致。
  - t_update_chain の型修正・t_blend_frames の assert 位置修正はテスト整形のみで判定対象外。

## 範囲外の追加変更（29行外、本レーンでは判定対象外だが正典と照合した観察）
- base m01 power_formula の pow double 化（005856a0 相当）、c m03 face_morph_apply の
  age double 化（0058f5c0: 正典 fAge8 += (double)0.1f と一致）、d m01 build_leaf_lods の
  shade double 除算（0059ce80: 正典 ((...)>>8)/255.0 の double 除算と一致）、
  b118 va_00584330_pair の double チェーン化 — いずれも正典形と矛盾しない見た目だが
  正式判定は各行の担当レーンで行うこと。
- base クローンの fo3_ui/src/barter.rs 変更（005844d0）は VV-102 系でない並行レーンの変更。
  正典 005844d0 本文とは整合する形（double 除算→f32、double pow→f32、>=1.0 で round_mul）。

## 命名規則監査
- VV-102/VV-102F の追加行（6クローンの fo3_combat 差分）に FUN_/DAT_/Cls_ 識別子は無し。
- 残存指摘: barter.rs のコメントに逆コンパイル由来識別子が多数残存
  （ファイル冒頭の FUN_005854e0/FUN_00585530/FUN_005844d0/FUN_0047cf30/_DAT_00dba730 等）。
  RA-115 の指摘は未解消（今回の並行変更でも除去されていない）。
- 残存指摘: damage.rs 冒頭モジュールコメント（既存行）にも FUN_00583a40 / FUN_00583cb0 が残る。
