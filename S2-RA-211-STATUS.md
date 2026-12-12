# S2-RA-211 独立再照合 — 004f8e60 (TESObjectREFR::ReplaceModel)

- 対象: f3blk_004e0000_o2.cpp 巨大本文行 004f8e60 / VV-198 最終形 m03.rs::replace_model
- 判定: **MISMATCH**（要素トレース根拠。テスト再実行は実行リスク停止により保留）
- 日時: 2026-12-08 16:30 JST 開始

## 検証済みの土台（自分で確認）
- 正典区間: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行47940 (`// @f3 0x004f8e60`) 〜 行48695、756行。開始行と本文（行48580–48695 付近で FUN_004f8e60 本体全文）を原ファイルで直接確認。VV-198 の canon_004f8e60.cpp 抜粋と一致。
- バイナリ照合: VV-198 の disasm.txt（0x4f8e60–0x4f91d9）を全行精読し正典本文と突合。食い違いなし（詳細は最終報告）。ただし Fallout3.exe 本体の md5 (cca1519163124089e768cfe336c416a5) は VM 上で自分では確認できていない（バイナリ本体はワークスペースに無く、disasm は VV-198 供給物）。この点は VV 主張の未裏付けとして記録。
- D1〜D5 のうち D1（strcpy_s 意味論・境界）, D2（GetScale の位置/回数）, D3（HasSkinnedGeometry/FindBoneByName の無条件実行と順序）, D4（null clone → AttachNode 経路の分岐結果）自体は正典/バイナリと一致することを確認。

## MISMATCH 差異（修正レーンがそのまま直せる粒度）
- S1 model_path の再読点: 正典はループ反復ごとに GetTESModel (0x4f8f75 call 0x4f2df0) + GetModel (vtbl+0x14, 0x4f8f82) を再呼出する。m03 は入口で凍結された単一の Option<String> を読み回すだけ。不変性の証明なし。
- S2 has_biped / has_3d の評価位置: 正典/バイナリは GetBiped (vtbl+0x1e8, 0x4f8eac) → GetAnimation (vtbl+0x1e4, 0x4f8eba) → Get3D (TLS, 0x4f8ec7–0x4f8ef8) を switch 前に無条件でこの順に呼ぶ。m03 は has_anim を先に読み、has_biped は 0x2a 分岐内でのみ、has_3d は 0x2b 分岐内でのみ読む（読順入替＋条件化）。getter の純粋性の証明なし。
- S3 has_3d の恒等性喪失: 正典は Get3D のポインタそのものを FindBoneByName (0x4f9081) / AttachToSkeleton (0x4f9106) / AttachNode (0x4f9122) の第1引数に渡す。m03 は bool のみで、どの 3D かを痕跡が区別できない。
- S4 skinned の対象違い: 正典は HasSkinnedGeometry(pclone)（clone/deep-copy の結果オブジェクトへの問合せ, 0x4f906d call 0x45cd20）。m03 は元の skin の skinned プロパティを流用。clone 前後で答えが変わらない証明なし。
- S5 リスト走査の再読点: 正典は各反復末で GetNext を読み直し (0x4f9182)、次ノードで IsEmpty (next/item の再読, 0x4f8f64–0x4f8f6d) を再評価する生きた連結リストを辿る。m03 は事前計算済み empty bool を持つ Vec のスナップショット。不変性の証明なし。
- S6 省略された副作用: 反復ごとの NiPtr 代入の InterlockedIncrement (0x4f9050)、NiPtr デストラクタの Decrement＋条件付き DecRef (0x4f9137–0x4f914d)、BSCloningProcess デストラクタの DeleteThis×2 (0x4f9162–0x4f9178)、NiFixedString の AddFixedString (0x4f909d) と Decrement (0x4f90dc) が m03 の痕跡に一切現れない。

## seam / UB 判断への見解
- snapshot 判断（「痕跡差なし」）: **不採用**。上記 S1–S6 の通り、評価位置・回数・再読点の保存も不変性証明もない（RA-203 基準）。
- UB 判断: **概ね妥当**。'\\' なし / モデルパス ≥260 / モデルなし の3経路はいずれも定義された結果を持たない（strrchr の NULL→+1 への strcpy_s、ないし NULL src への strcpy_s の無効パラメータ）。m03 のフォールバック（item 名のみ）はこの3経路でのみ到達可能で、定義済み経路の結果には影響しない。ただし VV の記述への訂正: モデルなしの場合は strrchr 以前に strcpy_s(NULL src) の段階で破綻する（結論は不変）。

## テスト
- 再実行: **保留**（初回 exec 結果が実行リスクで停止。規則により要素トレースで判定し、再実行のみ保留と明記）。
- VV-198 のログ（test-fixed.log: 15 passed / 0 failed、mutant-m1.log: 13 passed / 2 failed で弁別）は他者の記録として読んだのみ。自分の実測ではない。
