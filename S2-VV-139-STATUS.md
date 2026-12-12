# S2-VV-139 STATUS — f3blk_00520000_o2.cpp MISMATCH 23行修正 (RA-146 検出分)

開始: 2026-12-08 08:15 JST
作業コピー: ~/workspace/openfallout3/vv-139/crate/ (vv-130/crate のコピー、済)
バイナリ md5: cca1519163124089e768cfe336c416a5 (実測一致)

## 自分で確認した定数証拠 (.rdata)
- VA 0x00db38b8 → file offset 0x9b22b8, LE bytes 00 00 80 bf = -1.0f
- VA 0x00db38a8 → file offset 0x9b22a8, LE bytes 00 00 00 00 00 00 f0 3f = 1.0 (f64)
- VA 0x00dba730 → file offset 0x9b9130, LE bytes 00 00 00 00 00 00 59 40 = 100.0 (f64)
(PE: imagebase 0x400000, .rdata VA 0x99b000 raw 0x999a00)

## 進捗
- [ ] 23行の裏付け (正典+バイナリ)
- [ ] 修正
- [ ] テスト追加・実測

## 裏付け完了 (2026-12-08)
- 定数: 0xdb38b8=-1.0f (off 0x9b22b8, 00 00 80 bf) / 0xdb38a8=1.0f64 (off 0x9b22a8) / 0xdba730=100.0f64 (off 0x9b9130, 00 00 00 00 00 00 59 40) / 0xdb5744=4294967296.0f (off 0x9b4144, 00 00 80 4f) / 0xdb88e0≈1e-6f (off 0x9b72e0, bd 37 86 35)
- 命令確認: 005282c0 call 6e2a90→fsubl db38a8→fstps 0x20 / 0052a830 0x52a93c flds db38b8→fsts+fstps (2スロットへ同値) / 00534210 0x534308 flds db38b8→fstps 0x70 / 00534fe0 0x5350a6 flds db38b8 / 0052bd20 0x52be44 fdivl dba730 + fsubp(fld1) / 0052a4b0 浮動小数命令なし / 00539280 bound: 0x5397a9 fildl + jge で 0xdb5744 加算 (unsigned 補正) → fmuls fraction → fstps 1回
- 00539280 bound は RA の「float 化して float 乗算」解釈とバイナリが食い違う: バイナリは unsigned を正確に変換し単一の float 化のみ → バイナリ優先で (u32 as f64 * fraction as f64) as f32 とし、seam の型を u32 に直す
- 正規化ヘルパ 0x468d00: 全て float 演算、長さ sqrtf、長さ <= 0xdb88e0 (約1e-6f) で全成分 0、他は 1/長さ を各成分に float 乗算

## 修正実施 (src 変更ファイル)
part01 00530c50 / part04 00532690 / part05 00532410 / part06 00535100 / part07 00533300 /
part08 00526140+00532f00 / part11 00526360 / part12 005282c0 / part13 00528730+0052a4b0 /
part14 0052a830+0052af20 / part15 0052bd20+0052ec90 / part17 00531b50 / part18 00534210 /
part19 00534b20+00534fe0+005381d0 / part20 00539280 / part22 0053f850 / part23 0053be90
PASS 行の関数には触れていない (変更は上記23行の関数とそのコメントのみ)。

## テスト実測 (VM、flock 直列化、CARGO_BUILD_JOBS=2、専用 target は削除済)
- cargo test (debug): exit=0
  - smoke.rs (既存17件): 17 passed / 0 failed — PASS 行の形は不変
  - tests/vv139.rs (新規23件、修正行ごとに1件): 23 passed / 0 failed
  - ログ: ~/workspace/openfallout3/vv-139/test.log
- 差分範囲: src は対象23行の関数を含む17ファイル内の小ハンクのみ。他ファイル・PASS 関数は不変。
- 台帳フリップなし。PC 未接触。

## 行ごとの修正サマリ
- 引数欠落4: 00526140 evaluate に target 追加 / 00526360 StartConv に 0 を flag_b と value の間へ / 00530c50 actor_context が context を返し component_add(context, value, &collection, 0) / 00532410 notify(object, 0x1007, axis, value)
- 定数・型・精度7: 005282c0 field20 を f32 格納化 (減算は double のまま) / 0052a4b0 getter・apply を i32 化 / 0052a830 末尾2引数を -1.0f×2 (off 0x9b22b8, 00 00 80 bf) / 0052bd20 x を double 計算→f32 (除数 100.0 は off 0x9b9130 の f64) / 00534210 speechTime -1.0f / 00534fe0 Set334 -1.0f / 00539280 normalize を seam 呼出化 + bound は u32 seam で (u32 as f64 * fraction as f64) as f32 (バイナリ優先、根拠は上記)
- 制御フロー・意味4: 00528730 エラー後も player_finish 実行 (return 削除) / 0052af20 actor 存在で常時 true / 00531b50 "ps" 2文字前方一致 / 00533300 空リスト行は quest 自身の名前 (quest_name seam 追加)
- getter 回数8: 0052ec90 form_check を object null 判定より先に / 00532690 child_of 最大3回 / 00532f00 script getter 2種を各2回 / 00534b20 current_process 入口2回+末尾3回 / 00535100 name_of 各行2回 / 005381d0 process_of 2回 / 0053be90 locked_state 2回 + aux_base を各チェックで短絡付き再読 / 0053f850 process_of 最大3回
