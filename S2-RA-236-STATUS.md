# RA-236 独立再照合 — 004ec140 furniture_marker (VV-214修正)
開始: 2026-12-08 17:03 JST / 完了: 2026-12-08 17:14 JST
判定者≠実装者: VV-189/VV-192/VV-214記録は主張として扱い、正典+バイナリで自己裏付け

## 判定: PASS

## 自己裏付け
- バイナリ md5 実測: cca1519163124089e768cfe336c416a5 (指定値と一致)
- 正典: f3blk_004e0000_o2.cpp 本文 4531-4548 (18行)、プリアンブル 4373-4529 を自己切り出し
- バイナリ: objdump 0x4ec140-0x4ec239 を自己逆アセンブル
- 除算定数: .rdata fileoff 0x9b7648 の実バイト 0000000000408f40 を自己デコード = double 1000.0

## D1-D7 確認結果 (全て正典+バイナリで一致、最終形 vv-214/crate と要素一致)
- D1 GetNode 2回: バイナリ vtable+0x1d0 呼出が 0x4ec15e (ガード内) と 0x4ec17c (ab03d0引数) の2回。最終形もガード1回+データ検索時1回。一致。
- D2 評価順: バイナリは type byte [baseObject+4] cmp 0x27 (0x4ec14c) → GetNode初回 → [this+0x1c] 非null確認 (0x4ec168) の順。最終形は `base_type==0x27 && get_node().is_some() && base_present` で同順 (&&短絡)。一致。
- D3 データ取得呼出: バイナリ 0x4ec17f call 0xab03d0、null検査あり。最終形は2回目GetNode結果を marker_data へ渡し Option 検査。一致 (下記注記参照)。
- D4 件数ゲート: バイナリ movzwl [data+0x18] (u16 count) vs u32 index、cmp+jbe (符号なし) 0x4ec18f-199、markers=[data+0x10]、stride 16 (shl 4)、コピーは4 dword=16バイト。正典宣言も unsigned short count / unsigned int index。最終形は `(count as u32) > index`、フィールド単位16バイトコピー。一致。
- D5 変換: バイナリはローカルコピー元=代入後 output.position (0x4ec1c2-1d3)、result bl=1 セットは 0x4ec1e8 で GetPosition 呼出より前、GetPosition (vtable+0x1f4, 0x4ec1ea) → 回転取得 0x4e7c10 (0x4ec1f4) → 変換 0x8225c0 (0x4ec1fa, count=1) の順。最終形も result=true を get_position より前に置き同順で seam 呼出。一致。
- D6 heading: バイナリは変換後に output+0xc を読み直し (0x4ec1ff)、fild → fdiv [0xdb8c48]=1000.0 (double) → fstp f32 → fadd [this+0x28] rotationZ。最終形も変換後に output.heading 読み直し、(f64/1000.0) as f32 → rotation_z 加算の同順。一致。
- D7 heading適用: バイナリ 0x4ec22c call 0xab00a0 (ecx=output)。最終形は apply_heading(output, heading) を同位置で呼出。一致。

## テスト再実行 (自己実測)
- 本体: flock+CARGO_BUILD_JOBS=2+専用target で cargo test → 9 passed / 0 failed (VV-214主張と同数、実ログ自己確認)。target は削除済み。
- 自己 mutant (ra-236/mutant-* スクラッチコピーのみ、全て弁別失敗を確認):
  ma GetNode1回化 → 4件以上 FAILED / mb get_position・rotation 順序入替 → 1 FAILED /
  mc 除算定数100.0 → 2 FAILED / md base_present先行評価 → 1 FAILED

## 注記 (判定を変えない seam 境界事項)
- 2回目 GetNode が null を返す経路では、正典/バイナリは FUN_00ab03d0(null) を無条件に呼ぶが、最終形は marker_data 呼出を省略する (seam が非null Node を要求する設計)。GetNode は同一オブジェクトの単純アクセサで初回非null直後の再呼出が null になる状態は到達不能と判断し、被呼出ヘルパの null 時意味論は seam 境界外として PASS の範囲内とした。統合時に実ヘルパ接続で再確認されたい。
- markers Vec の index アクセスは count<=len のデータ不変条件に依存 (バイナリはポインタ読み)。seam のデータモデル事項として記録のみ。

## 訂正
- 過去レーン記録に判定根拠の誤りは見つからなかった (VV-214 のバイナリトレース記述は自己確認と一致)。
- 台帳フリップなし、PC未接触、鍵素材未接触。他レーンのディレクトリは開いていない (vv-214/crate と STATUS のみ参照)。
