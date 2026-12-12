# S2-VV-240 STATUS — f3blk_004e0000_o2.cpp mismatch 4行の修正 (VV-207 後継)

- 実施: 2026-12-08 JST
- バイナリ md5 自分で確認済み: cca1519163124089e768cfe336c416a5 (要求値と一致)
- 土台: VV-207 最終形 (読み取りのみ、無編集)。後継は ~/workspace/openfallout3/vv-240/crate に全ファイル自筆で書き起こし。含むのは対象4ファイルのみ (src/c_m09.rs, d_m01.rs, d_m02.rs, d_m03.rs + lib.rs + tests/fixes.rs)。
- hold: なし

## 行ごとの差異・裏付け・修正

### 1. 004e5650 (d_m03.rs distribute_refs)
- 差異: 旧形は `(x.to_bits() as i32) >> 12` のビット再解釈 (doc にも誤記)。
- 裏付け: 正典は fnv_FloatToInt を使用。同ヘルパは include/fnv_asm_helpers.h で fld/fistp。バイナリ 0x004e56ba flds → 0x004e56c4 fistpl → 0x004e56d6 sar $0xc、y 側も 0x004e56e6 fistpl → 0x004e56ee sar $0xc。値変換+符号付き算術シフトで確定。
- 修正: float_to_int ヘルパ新設 (round_ties_even、範囲外・NaN は i32::MIN = fistp 不定値)。VV-230 の同名ヘルパと同一形であることを確認の上で整合。x/y 両方に適用、doc の誤記も修正。

### 2. 004e31d0 (d_m02.rs build_cell_root)
- 差異: 旧形は `let old = !settings_set(false);` と否定し、復元はログ文字列 `settings_set:{old}` の代用 (seam 呼出1回のみ)。
- 裏付け: 正典 `bool old = Set(false); … Set(old);`。バイナリ: Set はインライン展開で、0x004e3c70 で TLS フラグ (+0x27c) 旧値を読み IsSet を作り、ビット設定 (Set(false)) → 0x004e3c87 call 0x6d11a0 → 0x004e3c9f/0x004e3ca1 call 0x6cf2b0 → 0x004e3caa〜0x004e3cb2 で old に応じビット復元 (Set(old))。計2回の Set 評価、old 無否定で確定。
- 修正: 否定を外し、復元点で settings_set(old) を2回目の seam 呼出として呼ぶ。ログ代用は削除。

### 3. 004e25e0 (d_m01.rs compute_cell_bounds)
- 差異: 旧形は位置取得が mid 用+xy 用の2箇所のみで、再チェックと low/high 更新は保存した pos を再利用。
- 裏付け: 正典本文を自分でトレース。バイナリは仮想スロット 0x1f4 の呼出箇所が12箇所 (0x004e26a9〜0x004e2a49) = 1参照あたり最大12回と一致。
- 修正: xy 判定を x 評価→(必要なら) y 評価の短絡2呼出に分割。修正後の bad 再計算は取り直した位置で1呼出。再チェックも取り直した位置で x→y 短絡。low/high 更新は各成分ごとに取り直し計6呼出。修正呼出の戻り値は保持しない。

### 4. 004e0160 (c_m09.rs render_test)
- 差異: 旧形は Get3D+境界中心が ref_bound_center seam 1呼出に畳み込み。
- 裏付け: 正典 `if (ref->Get3D()) pos = ref->Get3D()->GetBoundCenter();`。バイナリ: スロット 0x1d0 の呼出が 0x004e040d (条件) と 0x004e041d (取得) の2箇所、続いて [+0x20] の境界中心読み。
- 修正: seam を ref_get_3d (真なら2回・偽なら1回評価) と ref_bound_center (2回目の結果に対し1回) に分離。

## テスト (実ログ計数)
- 修正形: flock + CARGO_BUILD_JOBS=2 + 専用 target (toolchain 1.99.1 直接パス) で `cargo test` → 9 passed / 0 failed (tests/fixes.rs の9件)。終了後 target 削除済み。
- fitted 書直し: (a) t004e5650 は値変換トレースの期待値 [(2,-1),(3,0),(1,-1)] へ。(b) t004e31d0 は呼出引数列 [false, true] (2回) へ。(c) t004e25e0 count シナリオは正典再計算の17回 (参照1: 2+6=8、参照2: 1+2+6=9) へ。加えて xy 短絡 (1回) と修正経路の再評価 (19回、out=[5,10,15]) のテストを追加。

## mutant / 旧形弁別 (スクラッチのみ、成果物には未適用)
- 旧形再現 (scratch/oldform: d_m01/d_m02/d_m03 を VV-207 旧形に戻したコピー) に対し新テストは 5件失敗 (t004e5650 値変換、t004e31d0 ×2、t004e25e0 ×2)、4件合格。期待どおり弁別。
  - 注: float_to_int 単体テストは旧形再現側でも値変換ヘルパを置いたため合格 (弁別対象は distribute_refs 本体で、そちらは失敗を確認)。xy 短絡テストは旧形も1呼出のため合格 (回帰ガード)。
- mutant (scratch/mutant0160: Get3D を1回評価に畳む) に対し t004e0160_get3d_evaluated_twice が失敗 (呼出列 [0,1] ≠ [0,0,1])。mutant と成果物の diff は当該1行のみで、成果物側の修正形が復元済みであることを確認。

## その他
- PASS 68行のファイルは後継クレートに含めていない (変更なし)。
- 台帳フリップなし、PC 不使用。
