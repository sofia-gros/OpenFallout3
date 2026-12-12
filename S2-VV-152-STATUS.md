# S2-VV-152 STATUS — 修正レーン: f3blk_00600000_o2.cpp 17行 (RA-161 MISMATCH)

- 開始: 2026-12-08 09:48 JST
- 対象: 006030b0, 006061c0, 006078c0, 00608190, 00608510, 0060a610, 0060ba80, 0060d400, 0060ee30, 0060ee60, 0060efe0, 0060f590, 00610ca0, 00611db0, 00612210, 00612e40, 00614060 (17行)
- 作業コピー: ~/workspace/openfallout3/vv-152/crate/ (vv-148 クレートの後継コピー、part01–part06 のみ編集)
- バイナリ: ~/workspace/openfallout3/work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (自分で確認済み・一致)
- 修正済み: 17 / 17 (全行修正完了)

## 進捗ログ
- 09:48 後継コピー作成完了。元ツリー (vv-148) は編集しない。

## 証拠 (自分で確認)
- バイナリ md5 cca1519163124089e768cfe336c416a5 一致。
- 006030b0: 逆アセンブル 0x6030e2 で pBuffer を this+0xb8 から読込、0x6030ea/0x6030f6 でオフセット 0,12,24,... を加えて書込呼出 0x6e1830 へ渡すことを確認。count は this+0xbc。
- 006061c0: 0x6061f9 head語格納 → 0x6061fb call 0x5fc480 → 0x60620a tail語 (+0x2c) 格納、stride 0x30 の交互実行を確認。
- 00608190: 0x6081bb..0x608228 に AND 0xfffffffe のマスクが両 CAS 前後に反復、0x6081df に OR 1 (mark 設定) を確認。
- 0060a610: 0x432c1c で float 和を格納 → 0x432c24 で double sqrt 呼出 (0xbff9a0) → 0x432c29 で float 格納を確認。
- 0060ba80: 0x60ba9d/0x60bab0 で m_uiSize (this+0x70) をメモリから毎反復再読して cmp、0x60baa4 で m_pBase も再読、0x60baaa で item+0x18 へ i を格納。
- 0060d400: 0x60d626 fldl 0xdc0ac8 = f64 0.10000000149011612 (off 0x9bf4c8, LE 000000a09999b93f) が (double)0.1f と一致。成分ごとに fmul (double) → fstps (float 化) の後 fadds (float 加算) を 0x60d62c..0x60d66b で確認。
- 00611db0: call 0xb38030 が 0x611dbb (初回)・0x611e2b (第2ループ入口)・0x611e57 (反復ごと、inc の後 cmp の前) の3箇所にあることを確認。
- 00614060: 書式文字列を .rdata から実測 — 0xe02e50 (off 0xa01850) = "Data\Textures\Landscape\LOD\%s\Diffuse\%s.n.Level%i.X%i.Y%i.dds"、0xe02e90 (off 0xa01890) = "...\Normals\%s.n.Level%i.X%i.Y%i.dds" で実装定数と一致。逆アセンブルでも Name 仮想呼出×2 → 整形 → 提出呼出 0x42c500 の列が2回反復されることを確認。

## 修正済み (6/17)
- 006030b0 (part01): write seam が要素アドレス buffer+i*12 を受ける形に変更。
- 006061c0 (part02): 要素ごとに head copy → member_copy → tail copy の交互実行に変更。member seam は呼出時点の target 状態を受け取る。
- 006078c0 (part03): node arena 化し、pool へ pop した node 自身の id を返す形に変更。
- 00608190 (part03): cur/next を & !1 で unmark し、cas_next(unmarked, unmarked|1) / cas_prev(cur_ptr, unmarked_next)、free list へは cur_ptr を載せる形に変更。
- 00608510 (part03): 挿入経路を get_owner → location copy → view build → key byte 格納の順に実化し、pair に owner/location/view を保持。
- 0060a610 (part03): 長さを (float)sqrt(double(float和)) に変更。

## 修正済み (17/17 完了)
- 0060ba80 (part04): 配列を実構造で渡し、挿入 seam が配列を伸ばせる形に変更。ループ条件は arr.len() を毎反復再評価 (バイナリの this+0x70 再読と対応)。
- 0060d400 (part04): end = pos + (float)(delta * (double)0.1f) を成分ごとに計算 (float 加算)。弁別ケース: pos.x bits 0x41faebb5 / prefix.x bits 0x43aec508 → 正典 end.x bits 0xbee79800、旧形は 0xbee79803。
- 0060ee30 (part04): DListNode 実体化。previous 有無で slot へ node->next を書き、next 有無で後継の previous へ node->previous (slot ポインタ自身) を書く。値は本関数が自前で計算。
- 0060ee60 (part04): node arena 化。後継昇格時に後継の next を保持し previous_slot=slot index を設定、取得 node の previous_slot/next を零化。
- 0060efe0 (part05): hash 結果で 256 bucket から選択。slot は LinkSlot::Bucket(index) / NextOf(node) の実同一性を格納。格納順は value->next → value->slot → *link。
- 0060f590 (part05): rotations は count-1 件のみ push。
- 00610ca0 (part05): start_child が (a,b,c,d) を受け取り construct_child(a, c, d, b, 1, 1) を呼ぶ。
- 00611db0 (part05): 第2ループ条件で capacity() を毎回再呼出 (while i < capacity())。doc の「3回目は無い」主張はバイナリ (0x611e57 の3箇所目) に反するため削除・反転。
- 00612210 (part06): input 引数を追加し input_field へ格納。read_context(input) で *in->indirect を読み construct_child(context, x, y, value, 0)。
- 00612e40 (part06): object arena + owner list で found object 自身に active=true、その後 index を読んで list[index] の別 object に active=false。
- 00614060 (part06): 00610810 と同型に実化。Name() 計4回、format に (name, name, level, x, y)、submit に整形結果と flags byte (bits 16..23) を渡す。

## テスト実測
- VV-152: `cargo test` (flock 直列化、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、実行後削除) — 統合テスト 19 件全合格。ログ: ~/workspace/openfallout3/vv-152/test-log.txt
- 旧形弁別確認: 署名が不変だった2行 (0060f590, 0060d400) について、vv-148 原本の無改変コピーに VV-152 のアサーションを当て、両方とも FAIL することを実測 (rotations len 3≠2 / end bits 相違)。他行は署名変更を伴い旧形ではアサーション自体が構成不能な値 (要素アドレス列、CAS マスク引数、capacity 呼出回数 等) を検証している。
- 0060a610 の数値弁別について: sqrt の f64→f32 二重丸めは有意ビット数 (53 ≥ 2*24+2) のため無害であることが知られており、ランダム探索 200k 件でも数値差は見つからなかった。この行の弁別は命令トレース側 (0x432c1c float 格納 / 0x432c24 double sqrt 呼出 / 0x432c29 float 格納) で行い、テストは正典式から独立に計算したビットパターンの回帰ガードとして置く。

## 差分範囲
- diff -rq vv-148/crate vs vv-152/crate: 変更は src/part01.rs〜part06.rs のみ + tests/vv152_fixes.rs 新規。part07–part12、lib.rs、Cargo.toml は不変。hunk は対象17関数の範囲内のみ (part01:1, part02:1, part03:7, part04:4, part05:5, part06:2 hunk)。
- 台帳フリップなし。PC 未接触。元ツリー vv-148 は無改変。
