# S2-VV-107 STATUS — RA-113 MISMATCH 7行修正 (f3blk_004a0000_o2.cpp records 系)

開始: 2026-12-08 03:00 JST 指示 / 完了: 同日
仕様出典: ra-113/verdicts.tsv / S2-RA-113-STATUS.md (主張として扱い、正典本文で自己確認済み)
正典: f3_decomp/src/f3staging/f3blk_004a0000_o2.cpp (読み取り専用・直接確認)
編集先: vm-drafts/reatk-b1-4a0000/crates/fo3_esm/src/records/ (VV-100 の load_body 系統)
作業dir: ~/workspace/openfallout3/vv-107/ (tag_census.py / canon_direct_check.py / fix.patch / logs/)

## 正典自己確認 (機械的・実施済み)
- LE デコード: tag(b"MODS")=0x53444f4d = 正典 case 値と一致。現行 tag(b"SMOD")=0x444f4d53 は不一致。
  tag(b"LVLD")=0x444c564c = 正典 case 値と一致。現行 tag(b"LVLC")=0x434c564c は不一致。
- 全数タグ照合 (正典本文の各関数範囲から case 定数を LE デコードし、移植 load_body 内 tag() と集合比較):
  修正前は不一致が SMOD→MODS (7行全て) と LVLC→LVLD (LVLI/LVLC) のみで、他タグに同種取り違えなし。
  修正後は7行全てでタグ集合が正典 case 集合と完全一致 (再実行で確認)。
- LVLI/LVLC Entry.Swap: level u16 / form u32 / count u16 を各バイト交換してから渡す (正典本文で確認)。
  配置 level+0, form+4, count+8, 12バイトは移植と一致。
- LIGH LightData: Word×6 = 24バイト、falloff +16 / fieldOfView +20、Swap() は全6ワード交換。
  DATA 読取は sizeof(data)=24 固定。後段 if (chunk==DATA) の範囲は括弧対応で確認:
  swap → スカラー読取 → fov ゼロ判定 → falloff ゼロ判定が全て内側 (移植も同範囲に再構成)。
- 仕様と正典の食い違い: なし (RA-113 仕様は全て正典本文で裏付けられた)。

## 行単位進捗 (全行 修正済み)
- 004a57c0 CLAS (clas.rs): tag(b"SMOD")→tag(b"MODS") + 判別テスト clas_mods_chunk_fires_texture_swap
- 004aa580 AMMO (equipment.rs): 同上 + ammo_mods_chunk_fires_texture_swap
- 004aee40 LVLI (lvli.rs): MODS 化、確率タグ tag(b"LVLC")→tag(b"LVLD") (list_chance の doc も LVLD へ)、
  LVLO エントリに swap_bytes を実際に適用 (level/count u16, form u32) + lvli_lvld_mods_and_endian_swap
- 004af300 LVLC (lvlc.rs): 同3点 (LVLF→chance_none の分離は正典どおりで不変) + lvlc_lvld_mods_and_endian_swap
- 004b0410 LIGH (light.rs): MODS 化、DATA 読取を固定 24 バイト化 (chunk_size 依存を排除)、
  endian 時はブロック全ワードを交換してからスカラー抽出・ゼロ判定 (抽出を後段 if 内へ移動し正典順序に一致)
  + light_mods_and_data_endian_swap
- 004b5ae0 BOOK (misc_items.rs): MODS 化 + book_mods_chunk_fires_texture_swap
- 004b7010 CONT (items.rs): MODS 化 (CNTO のバイト交換は既に適用済みで正典一致、不変) + cont_mods_chunk_fires_texture_swap

## テスト (全て flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (vv-107/target, 終了後削除済み)・cargo test --offline -p fo3_esm・ログ実読)
- 修正後: exit 0, 合計 426 passed / 0 failed (lib 389 + 統合 37)。新規判別テスト7件すべて ok
  (logs/test-reatk-records.log)。VV-100 時点の 419 件から +7 件で新規テスト分と一致。
- 判別性確認: 本番アームだけを旧形へ一時変異 (SMOD/LVLC 化・swap 除去・chunk_size 読取) して
  新規7件のみ実行 → 7件全て FAILED (logs/test-discriminating-oldform.log)。
  その後 fix.patch で復元し全件再実行 → exit 0, 426 passed / 0 failed (logs/test-reatk-records-restored.log)。
- FULLTEST は未実施 (オーナー停止指示)。関係クレート fo3_esm のスコープテストのみ。

## コミット (push なし)
- vm-drafts/reatk-b1-4a0000: c08b756 (VV-100 の 41d514c の直上、対象7ファイルのみ)

## 残件
- なし (対象7行の範囲外には触れていない。PC 側ツリー・凍結ペイロード未接触)
