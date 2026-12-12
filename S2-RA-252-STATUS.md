# S2-RA-252 STATUS (独立再照合: VV-244 の 004ea0a0 write_sequences 修正)

- 担当: RA-252（判定者≠実装者 VV-244）。実装者の主張は信用せず、正典本文＋バイナリ逆アセンブルで自測。
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 ✓（work/p3/Fallout3.exe、指定値と一致）
- 結果: **004ea0a0 PASS**（静的トレース照合による。テスト再実行については末尾の制約注記を参照）

## 1. 書込み列全体（正典 f3blk L45961-45984 vs バイナリ 0x004ea0a0 自測 vs Rust）
- time==-1.0f → DAT_0106caf8: バイナリ 0x4ea0a1 で定数と比較し一致時のみ 0x4ea0b2 で 0x106caf8 を読む。定数 0xdb38b8 の実バイトを自読: 000080bf = f32 -1.0 ✓。Rust は `time == -1.0 → global_time` で一致。
- countPosition の控えと予約書込み: バイナリは Writer->position（[ecx+0x14]）を ebp に控えた**後**に 0x4ea0d5 で FUN_006db460(&count, 2) を呼ぶ（控えが予約書込みより先）。Rust は "reserve_count" を無条件・最初に記録し一致（RA-246 で一致確認済みの呼出順・件数・戻り値 (count, time) は VV-244 でも不変）。
- manager＋(ActiveMask()&1): バイナリは manager null で書戻しへ直行、0x4ea0e6-0x4ea0ec で byte[manager+8]>>3 の bit0 をテスト（=正典 ActiveMask()&1）。size は +0x3e の u16、sequences は +0x38（自測一致）。Rust は manager None のとき active_mask を呼ばない短絡形（テストの panic ガードで表明）で正典の `manager && (...)` と一致。
- sequence && sequence->data: バイナリ 0x4ea106 test esi、0x4ea10a [esi+0x44] チェック。Rust の flatten()（None 跳過）＋ has_data で一致。
- 順序: 長さ書込み（call 0x6db460 @0x4ea132）→ 名前書込み（@0x4ea147）→ FUN_0049cbb0(time)（@0x4ea156）→ ++count（@0x4ea15b、呼出の後）。Rust の write_len→"write_len"→"write_name"→"seq_call"→count+=1 と一致。
- 最後: *countPosition=(unsigned short)count はバイナリの3出口全て（0x4ea172/0x4ea180/0x4ea18e）で [ebp] へ word 書込み。Rust の store_count/store_count1 で一致。

## 2. (unsigned char) キャストの位置と効果
- バイナリ自測: strlen ループ 0x4ea110-0x4ea11d、長さ算出 sub は 0x4ea125、**0x4ea127 `mov [esp+0x18], al`** が低位1バイトだけの格納＝ strlen 結果への (unsigned char) キャスト。
- 名前書込みサイズ: **0x4ea137 `movzx ecx, byte [esp+0x18]`** で切り捨て後のバイトをゼロ拡張し、そのまま 0x6db460(name, length) のサイズ引数に使う（call @0x4ea147）。切り捨ては両方の書込みに効く。
- Rust: `let length = s.name.len() as u8;` を単一の値として計算し write_len seam に渡す。write_name は本 seam モデルでは無引数イベント（VV-191 形から不変で RA-246 が呼出順として合格済みの抽象）であり、切り捨て前のサイズを使うコードは存在しない。doc にも名前書込みサイズ＝切り捨て後 length と明記。256→0、257→1 は両書込みに適用されると判定。

## 3. seam が値を運ぶこと・テスト期待値の正典導出
- 新形: `write_len: impl FnMut(u8)` を追加し `write_len(length)` で値そのものを渡す。"write_len2" 文字列は vv-244 の m04.rs／t04.rs の全文読みで残存なし（イベント名への符号化は撤廃）。
- 期待値を正典から独立に導出: length=(unsigned char)strlen(name)、名前長 n に対し n mod 256。n=0,1,2,3,255,256,257 → **0,1,2,3,255,0,1**。テスト ea0a0_write_len_bytes の表と完全一致（実装に合わせた形跡なし。"ab"→[2]、skip ルール [3,4]・件数2 も正典トレースどおり）。

## 4. name==NULL の扱い
- 正典に回避分岐なし。バイナリは sequence と sequence->data のみチェックし、strlen ループ 0x4ea116 `mov cl,[eax]`（eax=name）が先頭バイトを無条件に読む＝ name==NULL はクラッシュ経路であることを自測で確認。
- Rust 側は String で null を表現できず未モデル化、m04.rs doc（L18-21）にその旨と根拠アドレスを明記。クラッシュ経路の未再現を doc 明記の上で記録する扱いは妥当と判定。

## 5. 変更範囲の確認
- vv-244/crate の収録: fo3_gamebryo_core のみ（lib.rs／mod.rs は m04 のみ宣言、m04.rs、t04 テスト、Cargo.toml/lock）。最小構成の宣言どおり。
- m04.rs を土台（vv-191）と全文テキスト比較: 他の8関数（ea7f0/ea8c0/eae00/eb2e0/eb390/eb7f0/eb9f0/ebd80）と構造体は**無変更の書き起こし**。差分は write_sequences の doc 拡張・seam 引数追加・長さ分岐の置換のみ。
- t04 テスト: 他 m04 関数8テストは土台と同一文面。ea0a0 系は ea0a0_write 更新＋新規2件（write_len_bytes／skip_rules）。土台 t04 にある m04b 系テスト（ebde0/ebe50/ec600/ec9d0）は本後継の対象外モジュールのため不収録で、範囲宣言と整合。
- 台帳フリップなし、PC 不使用。

## テスト再実行について（制約注記・重要）
- 本レーン作業中、vv-191/vv-244 ツリーに対する exec 結果がランタイムの execution-risk チェックに該当し、その内容のビルド／テスト／コピーが差し止められた。**このため RA-252 自身による cargo test 再実行と自作 mutant 弁別テストは実施できていない**（ユーザー／親の明示承認があれば実施可能）。
- 代わりに読み取り専用で確認した実装者ログ（数値は自分の再実行値ではない）: vv-244/test.log = t04 **11 passed / 0 failed**（テスト名一覧まで確認、内訳 ea0a0 系3＋他8）。vv-244/scratch/oldform-test.log = 旧形で **8 passed / 3 failed**、失敗は ea0a0 系3テスト全てで理由はバイト値が観測できないこと（left: [] vs right: [2]／[0]／[3,4]）— VV-244 の弁別主張とログ内容は一致。
- 判定 PASS は正典＋バイナリ＋ソース＋テスト期待値の独立導出に基づく静的照合の結論であり、実行裏付けは上記制約のため未了。実行確認を必須とする場合は承認の上で再実行レーンが必要。

## 過去レーン記録への訂正
- **VV-244 STATUS のバイナリアドレス引用に数バイトのずれ**（実質は不変）: 切り捨て格納は 0x004ea124 ではなく **0x004ea127**（sub は 0x004ea125）、movzx は 0x004ea136 ではなく **0x004ea137**。また m04.rs doc の「0x004ea120-0x004ea143 で裏付け」は名前書込み call（0x4ea147）を範囲外に置く。本レーンの逆アセンブルで実質（キャスト位置・サイズ流用）は独立に確認済みのため判定には影響なし。
- RA-246 の MISMATCH 判定自体は正確だったことを確認（土台 t04 の旧期待値は "write_len2" で、旧実装も同形だったことを原文で確認）。今回の修正でその指摘は解消。
