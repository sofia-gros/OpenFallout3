# CRT __CI* 機械移植レーン STATUS

開始: 2026-12-10（VM のみ。公式台帳は変更しない）

## 進捗
- [x] Phase 0 レポートと crt_callers.json を確認。対象は13種: __CIsqrt / __CIcos / __CIsin / __CIpow / __CIacos / __CIfmod / __CIatan2 / __CIatan / __CItan / __CIasin / __CIexp / __CIlog10 / __CIlog（呼出側は重複除き630関数）
- [x] f3_decomp 側の対応付け（途中）: 13入口すべて units.json には無い（__CIatan2 の VA だけ units の10バイト関数と一致、要検証）。function_index.json には13件すべて開始点として存在
- [x] f3_decomp README の範囲外宣言を確認: VC2005 ランタイムのアセンブリ部分は「実ランタイムをリンクする」ため再構成対象外 → CRT 本体は f3_decomp ソースには無い見込み。バイナリ抽出が本線
- [x] 各ルーチンの実体範囲と内部呼出の閉包を逆アセンブルで確定（57領域・16,454バイトを抽出。crt_regions.json / crt_bytes.bin / crt_bytes.rs）
- [x] 移植ドラフト生成（crt_impl.rs: sqrt/fmod は純 Rust、残り11種は原典機械語＋契約表）
- [x] 検査計画（sin/cos 全数・pow サンプル・sqrt 丸め。所要時間は VM 実測アンカー付きの見積もりとして CRT-PORT-REPORT.md §3）
- [x] 呼出側630関数の実引数を集計（実呼出 1,221 箇所を走査。caller_args.json。大半は実行時値で全域検査が必要という結論）
- [x] CRT-PORT-REPORT.md 執筆

## 主要な発見（詳細はレポート）
- CRT 本体は f3_decomp の再構成対象外（README の範囲外宣言＋units.json 実測）。正本は exe の機械語
- 各ルーチンは SSE2 経路／x87 経路の二重実装で、ゲーム実効状態では SSE2 経路が走る。SSE2 コア11本は x87 超越命令ゼロ → transliteration 候補
- x87 本体の CW 扱いは2系統（0x027F 固定群と、PC を引き継ぐ群 sqrt/asin/acos/pow）

## 環境
- 作業 venv: crt/venv（pypcode 4.1.0 / capstone 5.0.7 / pefile）
- 対象 exe: ~/workspace/openfallout3/work/p3/Fallout3.exe（md5 は Phase 0 で照合済み）
