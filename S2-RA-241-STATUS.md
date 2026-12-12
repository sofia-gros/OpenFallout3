# S2-RA-241 STATUS — 独立再照合 行 004f0890 (remap_copy, f3blk_004e0000_o2.cpp)

- 実施: 2026-12-08 17:08〜 JST / レーン RA-241（判定者≠実装者 VV-226≠VV-189）
- **判定: PASS**（VV-226 の修正は正典＋バイナリと計算トレース一致）
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe)
- 正典: 自分で切り出し 36950〜37156行 = 207行（プリアンブル含む、ra-241/canon/canon_004f0890.txt）。本体は末尾 Ref::FUN_004f0890。VV-226 申告の行範囲と一致
- バイナリ: 自分で PE セクション解析→VA 0x4f0890〜0x4f0dd1 を切り出し objdump（ra-241/disasm/f0890.asm, 476行）。末尾は ret $4 (c2) を 0x4f0dd1 で確認
- 作業: ~/workspace/openfallout3/ra-241/（/tmp 不使用、PC 不使用、鍵素材不接触、台帳フリップなし）

## 要素単位の根拠（全て正典＋バイナリ実命令で裏付け）

- ガード: map 無し→return (0x4f089c cmp/je 0x4f0dcb)、RemapSelf の FUN_00bea7b0 失敗/値 null/cast null→return。修正形はゲッタを一切呼ばずに return（テスト f0890_no_map_or_copy_calls_no_getters で trace 空を確認）
- D1 親 FUN_0040c420: バイナリ call 0x4f08f6、null なら bea7b0 を呼ばずスキップ（Remap の空短絡、0x4f08fd je）。成功時の順序 = setter FUN_004ed210 (0x4f093c) → flag ゲッタ FUN_0040c510 (0x4f0943) → FUN_0040c530 (0x4f0958) → 通知 FUN_00413c60 (0x4f0965)。修正形・テスト trace と一致
- D2 flag FUN_0040c510: 親 remap 失敗時は呼ばれない（テスト f0890_flag_getter_only_after_parent_set / parent_none で呼出 0 回を実測）
- D3 リンク FUN_0040c7e0: call 0x4f096c、成功時のみ FUN_004ecb80 (0x4f09b0)、通知なし。正典・修正形一致
- D4 標的 FUN_0040c8f0: call 0x4f09b7、順序 = FUN_004ecbb0 (0x4f09ff) → FUN_00413dc0 (0x4f0a08)。一致
- D5 pair FUN_0040cea0 (i=0,1): call 0x4f0a15。生マップ分岐を実命令で確認: bea7b0 失敗 (0x4f0a33 je) または値 null (0x4f0a3b je) → 0x4f0a59 で旧フォームを push して FUN_004174f0 (fallback); 両方成功し cast だけ失敗 (0x4f0a54 je 0x4f0a67) → setter 無呼出 (FoundNoCast 無呼出を裏付け)。修正形の RawMap 3 分岐と一致。setter 引数順は (i, mapped/old)
- D6 quad FUN_0040ce30 (i=0..3): call 0x4f0a78、Remap 経由、成功時のみ FUN_00411d80 (0x4f0ac0)、引数順は (mapped, i) で pair と逆——修正形のログ順 set_quad:{mapped}:{i} と一致
- ループ上限の符号性: pair は add $1 / cmp $0x2 / **jl** 0x4f0a10 (0x4f0a67-6d)、quad は add $1 / cmp $0x4 / **jl** 0x4f0a71 (0x4f0ac5-cb)。0x7c = signed jl を自分で確認。VV-226 申告どおり
- D7 weighted FUN_0040caa0 + changed FUN_0040cb10: リスト取得 call は 0x4f0acf の 1 回。走査中の setter 順 = FUN_00413e70 (0x4f0b58) → FUN_00413f80 (0x4f0b6b, weight は flds=f32) → FUN_00414060 (0x4f0b7d)、changed フラグはその後ろでセット (0x4f0b78)。changed の時だけ FUN_0040cb10 (0x4f0b99) → FUN_0040cb30 (0x4f0ba6)。修正形・テスト（lookup 全失敗時 changed_flag 呼出 0 回）と一致
- D8 linked FUN_0040cc40: call 0x4f0bad の 1 回、成功時のみ FUN_0040cc60 (0x4f0c3c)、引数は (mapped, &first, &second)。ノード前進は処理後 (0x4f0c41〜、weighted の処理前前進と非対称だが seam の Vec 走査では観測差なし)
- last FUN_0040d020: call 0x4f0c5c、null なら bea7b0 無呼出、成功時のみ FUN_004ed1e0 (0x4f0ca0)。一致（VV-189 の verdict 文はこのゲッタと teleport ゲッタを列挙の末尾で省略しているが、下書き snapshot には last_src/teleport も含まれており修正形も両方を seam 化している——下記「記録訂正」参照）
- teleport FUN_0040aac0 + 宛先フォーム FUN_004237e0 **3 回**: call 位置は 0x4f0cb8 (条件判定)・0x4f0cd0 (生マップ引数、直後に null チェック無しで bea7b0 呼出)・0x4f0d40 (送り元位置の取得元)。成功後の順序を実命令で確認: FUN_004e74b0 (0x4f0d14) → 宛先 setter FUN_004237f0 (0x4f0d1e) → 回転取得 FUN_00bd81e0 (0x4f0d25) → 宛先フォーム 3 回目 (0x4f0d40) → v1f4 仮想呼出=送り元位置 (0x4f0d4f, vtable +0x1f4) → オフセット位置取得 FUN_00bd8090 (0x4f0d55) → f32 減算 fsubs (0x4f0d5c〜) → 宛先位置 v1f4 (0x4f0d80) → f32 加算 fadds → 位置 setter FUN_00423800 (0x4f0db9) → 回転 setter FUN_00423820 (0x4f0dc5)。修正形の呼出順 (rotation→dest_form 3回目→src_pos→offset_pos→dest_pos) と計算 (offset_pos − src_pos) + dest_pos、setter 順（位置→回転）と完全一致。テスト f0890_teleport_remap は dest 呼出 3 回と trace 全列を固定。1 回目 None→1 回で停止、raw 失敗→2 回で停止もテストで確認
- 定数再確認: dynamic_cast の RTTI 引数 0xf47aa8 / 0xf46078 は .data ファイルオフセット 0xb45ca8 / 0xb44278 に実在し、LE デコードで ".?AVTESObjectREFR@@" / ".?AVTESForm@@" と読める（cast 先が TESObjectREFR であることを裏付け）。※所在は .rdata ではなく .data

## テスト再実行（自分で実測）

- 修正形 (vv-226/crate): flock + CARGO_BUILD_JOBS=2 + 専用 target (ra-241/target、終了後削除済) で `cargo test` → **14 passed / 0 failed**（ra-241/test-fixed.log）。VV-226 申告と一致
- VV-226 の mutant 3 種は diff を自分で確認（a=flag 先読み / b=宛先フォーム 1 回化 / c=changed_flag 無条件化）。申告ログの実測値 (11/3, 12/2, 13/1 failed) はログファイルに実在
- 自作 mutant 2 種（ra-241/ 配下のスクラッチコピーのみ）:
  - mutant-pairnocast（FoundNoCast も fallback 化）→ 13 passed / **1 failed** (f0890_pair_cast_failure_sets_nothing) — 弁別成功
  - mutant-quad3（quad ループ 0..3 化）→ 13 passed / **1 failed** (f0890_full_remap) — 弁別成功

## 記録訂正

1. VV-189 verdicts.tsv の 004f0890 行は snapshot 化ゲッタを 9 個 (c420/c510/c7e0/c8f0/cea0/ce30/caa0/cb10/cc40) 列挙するが、正典には last FUN_0040d020・teleport FUN_0040aac0・宛先 FUN_004237e0・回転/位置ゲッタもあり、下書きはそれらも snapshot 化していた。VV-226 の「D1〜D8」への束ね方は記録上 1 対 1 には追えないが、修正形は全ゲッタを seam 化しており要素単位では漏れなし（本書で全ゲッタを個別に判定した）
2. RTTI 定数 0xf47aa8/0xf46078 の所在セクションは .rdata ではなく .data
3. 留意（PASS を妨げない）: teleport の 2 回目の宛先フォーム取得が None を返す病的ケースでは、バイナリは null チェック無しで FUN_00bea7b0 を呼ぶが、修正形は and_then で raw_map を呼ばない。実ゲッタは格納ポインタの単純返却で 1 回目 Some→2 回目 None は通常起こらず、3 回目 None ではバイナリ自体が逆参照で落ちる経路のため、定義された計算トレースの差とは扱わない

## 結論

004f0890 は **PASS**。D1〜D8（全 extra ゲッタ群の snapshot 化）は解消され、「一致していた」とされた要素（pair FoundNoCast 無呼出、Remap 空短絡、setter 順、f32 Vec 減算/加算、位置 setter→回転 setter の順、ループ上限 2/4 の signed jl）も全て自分で裏付けた。台帳フリップなし。
