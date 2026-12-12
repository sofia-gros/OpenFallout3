# RA-233 独立再照合 — 004ef680 Walker walk_sounds (f3blk_004e0000_o2.cpp)
開始: 2026-12-08 17:01 JST / 判定完了: 同日
判定者: RA-233 (実装者 VV-221 と独立)
バイナリ md5: cca1519163124089e768cfe336c416a5 — 一致確認済 (自分で md5sum)

## 判定: PASS

## 根拠 (要素トレース: 正典本文 + バイナリ 0x004ef680–0x004ef8e0 実地照合 vs 最終形 vv-221/crate m04.rs walk_sounds)
- (1) IsKindOf: バイナリ 4ef6c4–4ef6e4 GetRTTI(vtbl+8)→null 終端→cmp 0x116d6ec→[eax+4] base 走査。正典本文と一致。最終形は seam 呼出を同位置 (culled 後・lookup 前) に 1 回。✔
- (2) FUN_0043c570: バイナリ 4ef6e9 push [ebp+0xb0] (value) / ecx=[0x106cdcc] → call 0x43c570 は 1 回のみ。最終形 obj_value→lookup_record の順で 1 回。✔
- (3) GetSound 最大4回: バイナリは [ebx+0x54] 読取が guard(4ef705)・GetData 複写1(4ef7a4)・複写2(条件付き 4ef7c6)・FormID(4ef7ee) の最大4回。最終形 record_sound も guard+評価1+評価2(条件付き)+form_id 用の最大4回、同位置。✔
- (4) FUN_00824a50 + スマートポインタ: バイナリ 4ef717 call 0x824a50、結果非 null なら 4ef726 InterlockedIncrement(ds:0xd9b068)、出口 4ef879 call 0x424aa0 (dec)。代入 4ef79f call 0x8e9650 は正典 Ptr::FUN_008e9650 通り (同値 no-op／旧 dec→格納→新 inc)。最終形 ExtraPtr が構築 inc・assign 同値 no-op・dec旧→inc新・dispose dec を同位置で実装。単体テスト3件も実在。✔
- (5) FUN_00541960: バイナリ 4ef7ba call → test → 0 なら 0x102 (4ef7e9)、非0 なら GetData 再複写 (4ef7c6、[ebx+0x54] 再読+9dword 複写) の上で 4ef7dc 再呼出 → or 2。すなわち 1回/2回評価・各評価前に flags 再読。最終形も record_sound+sound_data_flags を各評価前に再実行し同分岐。✔ (下書きの「2回評価して同じ結果」注記は誤り、という VV-221 の指摘も正典/バイナリと整合)
- (6) IsNode/GetArrayCount/GetAt: バイナリ 4ef88a vtbl+0xc 呼出、子数 [ebx+0xa6] (unsigned short) を初回 cmp + 毎反復 movzx 再読、比較は jbe(4ef8a3)/jb(4ef8cb) の符号なし。子は [ebx+0xa0]+i*4、null 子 (test/je 4ef8b2) は再帰を飛ばす。最終形 is_node/array_count 毎反復再評価 (u32 符号なし)/get_at Option で null 子スキップ。✔ 正典宣言型 (unsigned short childCount, unsigned int GetArrayCount) とも一致。
- (7) new SoundExtra 確保位置: バイナリ 4ef773 push 0x18 → call 0x89eb90 → ctor 0x4a38c0 → Ptr 代入 0x8e9650 が flags 評価 (4ef7a4) より前。最終形 new_extra→assign が map 評価より前。✔
- (8) object null 検査: バイナリ入口 4ef6b1 test ebp,ebp / je 終了。最終形 Option で入口 return。✔
- 一致要素: GetAppCulled は [ebp+0x30] bit0 の inline 読取 (4ef6b9)、stop 伝播と再帰引数 (4ef8a5–4ef8ba で stop を積んで再帰)、handle 呼出順 (bcfbb0→複写代入→bd0470→bd0290→bd00c0(false)→824920)、定数 0x102・|2、座標 +0x8c/0x90/0x94 の x/y/z 順、除去経路 824b10→bd0140→bd03b0 の順 — 全てバイナリで確認し最終形と一致。✔

## テスト再実行 (RA-233 自身、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 最終形: 単体 3 passed + 統合 19 passed、失敗 0 (ra-233/test-rerun.log)。VV-221 主張と一致。
- 独自 mutant (ra-233/scratch-mut のみ改変: form_id 取得で record_sound 再呼出を省き最初の sound を再利用): 統合 17 passed / 2 failed (create 系2件が弁別失敗) → GetSound 再呼出回数の弁別性を確認 (ra-233/test-own-mutant.log)。
- VV-221 の mutant 4種 (a: map 1回化 / b: 子数 snapshot / c: inc-dec 除去 / d: 確保位置を flags 後へ) も差分を自分で読み、各ログの失敗 (a:1 / b:1 / c:単体3 / d:2) と整合することを確認。

## 訂正事項
- なし。VV-221 の差異8群・一致要素の記述に、正典/バイナリと食い違う点は見つからなかった。
- 留意 (MISMATCH ではない): 確保が null を返す経路は正典でも extra->handle を無条件に参照する (バイナリも同様に進む) ため、seam が fresh を常時 Some として返すモデル化は原典の到達可能な振る舞いと矛盾しない。
