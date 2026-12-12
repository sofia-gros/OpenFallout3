# S2-VV-186 修正ステータス (VV-183 後継 / RA-193 MISMATCH 28行)

## 開始 (2026-12-08 14:44 JST)
- 前任 VV-183 は restart drain で異常終了・最終報告なし。その成果物は全て未検証の主張として扱う。
- バイナリ md5 自分で確認: ~/workspace/openfallout3/work/p3/Fallout3.exe = cca1519163124089e768cfe336c416a5 ✓
- 対象28行: 004c0180, 004c0210, 004c0260, 004c0420, 004c0b00, 004c0fe0, 004c1a50, 004c2170, 004c2910, 004c3050, 004c3190, 004c3240, 004c3500, 004c3920, 004c6700, 004c8ad0, 004c90a0, 004c92e0, 004c9630, 004cae90, 004cb000, 004cc450, 004cd700, 004cdb00, 004ce0d0, 004ce270, 004ce2c0, 004d3340
- 作業コピー: ~/workspace/openfallout3/vv-186/crate/（vv-183/crate を土台、検証済み部分のみ引き継ぐ）
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用（作業は vv-186/ 配下）。

## diff 棚卸し (自分で実施)
- b127: b127_state.rs + tests/b127_expectations.rs のみ変更
- reatk-b1-4c0000: m01/m02/m04/m05.rs + trace tests のみ変更
- reatk-b1-4c0000a: 変更なし（対象行なし、整合）
- reatk-b1-4c0000b: m02/m04/m06/m08/m09.rs + trace tests のみ変更
- reatk-b1-4c0000c: c01/c03/c04.rs + trace tests のみ変更
- reatk-b1-4c0000d: m01.rs + trace tests のみ変更
- → 変更範囲は対象28行の所在ファイル＋そのテストに収まる。PASS125行のファイルへの変更は上記以外なし（ファイル単位で確認済み。行単位の確認は各行検証で実施）

## 進捗
- [x] バイナリ md5 確認
- [x] diff 棚卸し
- [ ] 28行の個別検証（正典本文 vv-183/scratch/canon/*.cpp ＋必要に応じバイナリ）
- [ ] 不足・誤りの自前修正
- [ ] テスト完遂（修正形＋mutant、自分で実行）

## 検証所見 (2026-12-08)
- **重大発見: vv-183/crate の base クローン (reatk-b1-4c0000) は mutant 適用済み状態で残されていた。** mutant.py の置換4箇所すべてが mutant 形のまま: m01 lookup_resolve が `Option::None` で lookup を一切呼ばない (004ce270 の修正が無効化), m02 effect_ctor が kind 0x53 (004c8ad0), m04 insert_unique が `key2 = key` で第2回 key 読取なし (004c0210), m05 remove_by_type が `has_sub() && kind == 28` で短絡順序逆転 (004c0420)。vv-183 のテストログ (05:25-28) は src 最終編集 (05:43=mutant適用) より前であり、この状態では緑にならない。b127/b/c/d の mutant 対象箇所は全て修正形であることを grep で確認済み。
- 上記4箇所を vv-186 側で VV-183 の修正形 (mutant.py の置換前文字列＝正典照合済みの形) へ復元した。これらは「VV-183 の修正を検証のうえ引き継ぎ＋mutant 汚染の除去」として数える。
- 004cae90 は VV-183 が未修正。自分でバイナリを検証: 0x4cae90 は `mov 0x28(%ecx)` で cache を読み、null なら fallback、続いて `cmpl $0x0,0x4(%eax)` (cache+4=count) が 0 なら fallback へ落ちる (0x4cae96-0x4cae9e)。すなわち正典 GetCache は count!=0 を含み、下書きの count==0 ガードは正典と等価。**RA-193 の当該指摘 (count=0 でも normals/shapes を返す) はバイナリと矛盾し誤り。下書きが正しい** → 変更せず記録のみ (裁定は後続 RA)。
- 正典照合で確認した行: 004c0180 (バイナリ: 基底ctor 0x456190 呼出→vtable 0xdcb804 格納→movb $0x65 (+4)→memset 0x2c=44B。全て VV-183 修正と一致), 004c0210 (正典: unk0C を検査と追加で2回読取、DAT_01090bb0 読取は追加呼出の後), 004c0260 (正典: FUN_00452690((u8)type), type==0x51 短絡で FUN_0040a4c0(0x5d), type==0x1c 短絡で FUN_004e74a0), 004c1a50 (正典: TaskPtr が反復ごとに破棄、取得成功時は task.task が null でも FUN_004c1230 を無条件呼出), 004c92e0 (正典: sub18.v00() は比較時1回＋不一致経路で v15 用にもう1回、else 経路で1回。GetType() は type04 フィールドを返すため ty 入力での switch は等価), 004cc450 (正典の呼出列 FUN_004c9f80→FUN_004cad60→GetPosX/GetPosY→FUN_004cae90×(atVertex時1+通常時3)→FUN_004b1520×2→FUN_004cad60×4 と VV-183 修正の seam 列が一致), 004cdb00 (正典: FUN_00b35640 を条件と本体で2回、GetChild(0)、FUN_00826590(3)、mgr の 615520/615550/615350 と一致), 004c3920 (呼出総数 (42+13)×2=110 を数値確認), 004c90a0 (正典: *f=1021 書込→再読で面数 1019)。

## テスト実測 (自分で実行し実ログで計数、flock -w 1800 + CARGO_BUILD_JOBS=2 + クローン別専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形 (vv-186/crate、fo3_gamebryo_core): 6クローン全緑。合計 6,327 passed / 0 failed (共通 lib 1,013×6=6,078 + トレース b127=5, base=66, a=24, b=90, c=18, d=46 = 249)。ログ: ~/workspace/openfallout3/vv-186/test-*.log
- mutant (VV-183 の mutant.py を vv-186 へ移植し適用→vv183 テストのみ実行→復元し diff でバイト一致確認): 全クローンで対象テストが失敗し弁別性を確認。b127: 2 failed (vv183_b127_rows, vv183_004c9630_positive_missing_row_panics)、base: 4 failed (insert_unique_rereads, lookup_and_first_entry_seams, hash_and_effect_ctor_fields, remove_by_type_shortcircuit)、b: 1 failed (vv183_b_rows)、c: 1 failed (vv183_c_rows)、d: 1 failed (vv183_serialize_modifier_rereads)。

## 最終結果
- 修正済み 27行: うち VV-183 からの引き継ぎを自分で検証して採用 23行 (004c0180, 004c0260, 004c0b00, 004c0fe0, 004c1a50, 004c2170, 004c2910, 004c3050, 004c3190, 004c3240, 004c3500, 004c3920, 004c6700, 004c90a0, 004c92e0, 004c9630, 004cb000, 004cc450, 004cd700, 004cdb00, 004ce0d0, 004ce2c0, 004d3340)、VV-183 の修正形を mutant 汚染から復元して引き継ぎ 4行 (004c0210, 004c0420, 004c8ad0, 004ce270)。
- 下書きが正しかった 1行: 004cae90 (RA-193 の指摘はバイナリ 0x4cae96-0x4cae9e と矛盾。変更なし。裁定は後続 RA)
- hold: 0行
- 成果物: ~/workspace/openfallout3/vv-186/crate/ (6クローン)。台帳フリップなし。PC 未接触。鍵素材未接触。
- 注意: vv-183/crate の base クローンは今も mutant 適用状態のまま残っている (他者の成果物なので無編集)。参照する場合は vv-186 を正とすること。
