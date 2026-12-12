# S2-VV-140 状態 — f3blk_006e0000_o2.cpp 2行 (006e0670/006e06d0) MISMATCH 修正

- 根本原因: BASE crates/fo3_save/src/record.rs の decode_ref_id が表引きを欠く恒等写像
- 作業コピー: vv-140/base/ (vv-137/base のコピー)。元ツリー無編集。台帳フリップなし。PC 未接触。

## 自分で確認した正典/バイナリ証拠 (Fallout3.exe md5 cca1519163124089e768cfe336c416a5 一致を実測)
- 復号 (正典 f3blk_006c0000_o2.cpp L22421-22432 / バイナリ 0x6d6cd0):
  value = ((high<<8)+middle<<8)+low (BE24)。0x800000 ビット有り → (value&0x7fffff)|0xff000000 を即返す。
  無し → manager (ds:0x1079858) の [+8] テーブルへ call 0x6cdfb0(value) し、その戻り値を返す。
- 表引き (正典 同 L2149-2166 / バイナリ 0x6cdfb0):
  先に 0x43be40(key) を呼ぶ。バイナリ 0x43be40 = cmp key,0xff000000; sbb; +1 → key>=0xff000000 (符号なし) のとき真で、その場合は key をそのまま返す。
  復号経路では value<0x800000 のため常時偽 → 常時 map 引き。
  map はテーブルオブジェクト [+0x10] の連想表 (呼出 0xbea7b0(key,&result), result 初期値 0)。
  バイナリ末尾 neg/sbb/and → ヒット時 result、ミス時 0。
  map の実体: キー = セーブ格納値 (セーブ名前空間の 24 ビット ID)、値 = 実 formID。内容はロード済みプラグイン構成から作られる実行時データ → seam 入力が正しい形。
- 呼び出し側 (バイナリ 0x6e0670 / 0x6e06d0): 3B 読取→pos+=3→spacer 0x7c 照合 (不一致時 0x6cd570 へ 0xe0e500 を渡し継続)→pos+=1→復号呼出。06d0 は復号後に *output=復号値 を書き、その後 (a||b||c)&&decoded==0 で 1/0。RA-150 の読み取り部一致判定と整合。

## decode_ref_id 呼び出し箇所 (grep 全数、vv-140/base 内)
1. record.rs ChangeRecord::read (record.rs:119) ← file.rs SaveFile::read が呼ぶ
2. buffer.rs LoadBuffer::read_ref_id (006e0670 本体)
3. buffer.rs LoadBuffer::read_ref_id_flag (006e06d0 本体)
SaveFile::read の呼び出し: tests/roundtrip.rs、examples/verify_real_saves.rs のみ (他クレートからの利用なしを確認中)

## 進捗 (完了)
- [x] 正典+バイナリで復号/表引きの全経路をトレース
- [x] seam 実装: record.rs に RefIdTable (dyn Fn(u32)->Option<u32>) と resolve_ref_id
  (事前検査 value>=0xFF000000 で素通し → 表引き、ヒット=写像値/ミス=0) を追加し、
  decode_ref_id はマーカー経路以外で resolve_ref_id を呼ぶ形に変更 (恒等写像への折りたたみなし)。
  伝播: buffer.rs read_ref_id / read_ref_id_flag、record.rs ChangeRecord::read、
  file.rs SaveFile::read が全て table 引数を取る。差分 vv-140/diff-base.patch (5 ファイル)。
- [x] 恒等写像を期待値にしていた既存テストを正典どおりに差し替え:
  record.rs ref_id_coding (格納値 0x020304 は表引きヒットで 0x01020304 へ写る形)、
  buffer.rs ref_id_read_decodes_and_consumes_spacer / ref_id_flag_writes_output_before_signal。
  tests/roundtrip.rs は合成セーブの格納値 3 件を返す test_ref_id_table を供給。
  examples/verify_real_saves.rs は実表を供給できないため空表+注記 (非マーカー ID はミス=0 に復号)。
- [x] 新規テスト: 表引きミス=0 (record/buffer)、read_ref_id_flag の反例
  (バイト列 00 00 01 + 空表 → output=0/信号1)、ヒット時の信号0、マーカー値の表引き対象外、
  resolve_ref_id の 0xFF000000 境界 (表を呼ばないことを panic seam で固定)。
- [x] VM 実測 (flock -w 1800 直列化、CARGO_BUILD_JOBS=2、専用 target、実行後削除済み):
  cargo test -p fo3_save 全緑 (lib 29 件 + 統合 5 件)、ログ vv-140/logs/base-test.log。
  cargo check -p fo3_save --examples も通過、ログ vv-140/logs/examples-check.log。
  ※緑は一致の証拠ではなく、一致根拠は上記トレース。
- 台帳フリップなし。PC 未接触。
