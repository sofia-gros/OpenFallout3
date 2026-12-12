# S2-RA-151 状態 — f3blk_006e0000_o2.cpp 2行 (006e0670/006e06d0) VV-140 修正の独立再照合

- 対象: VV-140 が修正した復号表引き (decode_ref_id と伝播範囲)。実装者ではない独立再照合。
- バイナリ md5 実測: cca1519163124089e768cfe336c416a5 (指定値と一致)。

## 自分で裏付けた証拠
- 復号 0x6d6cd0 (バイナリ実読): BE24 組み立て ((high<<8)+middle)<<8+low、test 0x800000 → 有り: (v&0x7fffff)|0xff000000 を即返却。無し: [0x1079858]+8 のテーブルへ call 0x6cdfb0(v)、戻り値をそのまま返却。正典 f3blk_006c0000_o2.cpp L22427-22431 と一致。
- 表引き 0x6cdfb0 (バイナリ実読): 先に 0x43be40(key) — cmp key,0xff000000 + sbb +1 = 符号なし key>=0xFF000000 で真、その場合 key を素通し返却。偽の場合 result=0 初期化で [obj+0x10] の map を 0xbea7b0(key,&result) 引き、末尾 neg/sbb/and で ヒット=result / ミス=0。
- 事前検査の値域: 復号経路では marker ビット無し ⇒ v <= 0x7FFFFF < 0xFF000000 ⇒ 0x43be40 は常時偽 ⇒ 常時 map 引き。確定。
- 呼び出し側 0x6e0670 / 0x6e06d0 (バイナリ実読): 3B 読取→pos+=3→0x7c 照合 (不一致時 0x6cd570(0xe0e500) 呼出のみ)→pos+=1→復号呼出。06d0 は復号後に *output=復号値 を格納 (0x6e0729)、その後 (a||b||c)&&decoded==0 で 1/0 を返却。
- 実装 (vv-140/base): decode_ref_id は marker 経路以外で resolve_ref_id(v, table) を呼び、resolve は value>=0xFF000000 で素通し、それ以外 table(value).unwrap_or(0)。seam RefIdTable = dyn Fn(u32)->Option<u32>、None=ミス=0 は正典の neg/sbb/and 意味論と一致。キー=セーブ格納値、値=実 formID。
- 伝播 grep 全数 (vv-140/base 全体): decode_ref_id の呼び出しは record.rs ChangeRecord::read と buffer.rs read_ref_id/read_ref_id_flag のみで全て table を受領。ChangeRecord::read の呼び出しは file.rs SaveFile::read のみで table を伝播。SaveFile::read の呼び出しは tests/roundtrip.rs と examples/verify_real_saves.rs のみで両方 table を供給。read_ref_id/read_ref_id_flag の外部呼び出しなし (テストのみ)。伝播漏れなし。
- 反例を実装トレースで検証: [00 00 01]+空表 → v=1、表ミス → output=0 / 信号1 ✓。[02 03 04] → ヒット時は map 値、ミス時は 0 ✓。
- 差分範囲: 5 ファイル (record.rs / buffer.rs / file.rs / tests/roundtrip.rs / examples/verify_real_saves.rs) のみ。範囲内。
- 期待値差し替えテスト3件: いずれも「ヒット時は差し込んだ表の写像値、ミス時は 0」という正典意味論どおりの期待値 (表の内容自体は実行時データなので合成値で正当)。

## 進捗
- [x] 正典+バイナリで復号/表引き/呼び出し側の全経路をトレース
- [x] 実装トレース照合 + 伝播 grep 全数
- [x] テスト自己実行: flock -w 1800 直列化、CARGO_BUILD_JOBS=2、専用 target (ra-151/target、実行後削除済み)。cargo test -p fo3_save 全緑 (lib 29件+統合5件、exit 0、ログ ra-151/logs/ra151-test.log)、cargo check -p fo3_save --examples 通過 (ra-151/logs/ra151-examples-check.log)。ref_id 系新規/差替テスト9件の ok を個別確認。※緑は判定根拠ではなく補助確認。
- [x] verdicts.tsv 記録: ra-151/verdicts.tsv

## 判定 (最終)
- 006e0670: PASS
- 006e06d0: PASS
- 伝播範囲: 漏れなし (PASS 相当の所見を verdicts.tsv に記録)
- 台帳フリップなし。PC 未接触。鍵素材未接触。
