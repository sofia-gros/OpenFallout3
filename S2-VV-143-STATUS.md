# S2-VV-143 STATUS — f3blk_006e0000_o2 MISMATCH 31行修正 (RA-148)

開始: 2026-12-08 08:40 JST / 作業コピー: ~/workspace/openfallout3/vv-143/{wv-f6e,b-crate,c-crate,b140,a-crate,d2-crate,short4-src}
バイナリ md5 確認済: cca1519163124089e768cfe336c416a5 (一致)

## 自分で確認した証拠 (バイナリ実測)
- 006f43c0: `cmpl $0,0x6c(%ecx)` + `jbe` = 符号なし >0 (非零判定)。RA主張を確認。
- 006f7540: `cmpl $2,0x28(%eax)` + `jge` = 符号付き <2。生成 0x1b=27、`orl $4,0x1c` も確認。
- 006fa6a0: 真→`orl $0x40000,0x294(%ecx)`、偽→`andl $0xfffbffff,0x294(%ecx)`。RA主張を確認。
  ただし誤読の実体は short_rows_4.rs.bak 側 (ワンウェイラッチ+それを前提にしたテスト)。
  work/crates 側の short_rows_4.rs は既に set/clear 実装+正しいテストだった (要記録)。
- 006f5d00: 実体あり (sub esp,0x1c / vtable+0x1dc,+0x1d8 / flds/fsubs / call 0x4e6d80)。RA主張を確認。
- 006f9960: `mov arg→+0x144`、`flds 0xf5e2f0`→`fstps +0x148`。定数 .rdata fileoff 0xb5c4f0 bytes 00 00 a0 40 = 5.0f (float格納)。
- 006fe7d0 定数: .rdata fileoff 0x9ffad8 bytes 00 00 40 3f = 0.75f。
- 006fe810 の被呼出 0x477b20: `fdivs x/y`→`call 0xc03350`(atan)+象限補正 = 方位角計算であり長さではない。RA主張を確認。
- **006f8530: RA主張をバイナリが否定**。実測: list呼出 0x4130d0 → vtable+0x48 に 0x80000000 で呼出 → 0x40e350 で entry → form 0x4a7c60 を2回評価 → container(+0x60) の vtable+0x12c に確定値で呼出 → return。下書きの actor_mark / container_dispatch は実在の呼出に対応し、順序も一致。→ 修正不要 (false MISMATCH) として記録。

## 進捗
- 修正済み: 0/31 (裏付け完了: 上記8件)
- b140 完了 (5件): 006f43c0 u32化 / 006f9960 time=f32定数5.0 / 006f5d00・006f5d80・006f6bc0 empty_body廃止し実体実装+テスト追加。
- wv-f6e 完了 (4件): 006f3bc0 TLS scope(13書換/復元)+callback取出・クリア / 006f4800 (sub,value)引数追加 / 006f5120・006f5330 source values第5引数追加+テスト更新。
- a-crate: 006f4f30 第3引数を object-0x9C トークンに修正+テスト更新。006f8530 はバイナリで下書き正しさを確認し無修正。
- 修正済み累計: 10/31 (+無修正確定1件)
- c-crate 完了 (7件): 006f3f70 poll実行+followup呼出/難易度は player 存在時のみ/Top=data[count] / 006f6c00 getter再読込 (set+再get、非sentinelも再get) / 006f7540 count i32化 / 006f8a70・006f8af0 解決値の捕捉と全引数転送 / 006fa6d0 aux ガード+再query+per-entry extra_key / 006fe650 全変換 (回転含む Xform 合成・逆変換)。
- 修正済み累計: 17/31 (+無修正確定1件)
- b-crate 完了 (10件): 006f3cc0 connected非sticky化・difficulty_flag無条件代入・service counter 0化 / 006f64e0 full経路3呼出化 / 006f9c20 raw byte格納 / 006fa160 descriptor/location/type/field30ステップ追加 / 006fa9f0 len先行+null時"" / 006fae30 短絡順序どおりのseam呼出化 / 006fba60 r->y=controller.y / 006fdb80 pendingローカル初期値true・topic呼出追加・response呼出をdata取得前へ・flag78を戻り値化 / 006fe7d0 speed=0.75f / 006ff160 構築ステップ列追加。
- d2-crate 完了 (2件): 006fd240 第3引数=boolチェック結果・条件も同チェックで再評価 / 006fe810 seam を方位角 (heading_angle) に訂正。
- short4 完了 (1件): 006fa6a0 .bak 側のワンウェイラッチを set/clear に修正し、誤読前提テストも修正 (false時はビットが立った状態からクリアされることを検証する形に変更)。
- 編集完了: 30件修正 + 1件無修正確定 = 31/31。テスト実行中。

## テスト実測 (VM, flock直列化, CARGO_BUILD_JOBS=2, 専用target, 実行後に削除済)
- b140: ok 29 passed (vv-143/test-b140.log)
- wv-f6e: ok 12 passed (vv-143/test-wv-f6e.log)
- a-crate: ok 33+29 passed (vv-143/test-a-crate.log)
- c-crate: ok 16 passed (vv-143/test-c-crate.log)
- b-crate: ok 19 passed (vv-143/test-b-crate.log)
- d2-crate: ok 9+15+12 passed (vv-143/test-d2-crate.log)
- short4 (fo3_gamebryo_core, t_short4_006fa6a0 のみ抽出実行): ok 1 passed (vv-143/test-short4.log)。修正後の .bak の関数・テストは work 版とバイト同一になったことを grep で確認。

## 最終結果: 31/31 処理完了 (30件修正 + 006f8530 はバイナリで下書きの正しさを確認し無修正)
台帳フリップなし。元ツリー無編集 (作業は vv-143/ 配下のコピーのみ)。
