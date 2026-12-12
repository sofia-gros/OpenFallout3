# S2-VV-244 STATUS — 004ea0a0 write_sequences 長さバイト値 seam 修正

対象: f3blk_004e0000_o2.cpp 行 004ea0a0 (write_sequences)、RA-246 指摘 1 件のみ。

## 正典・バイナリ自測 (2026-12-08)
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 (指定値と一致)。
- 正典 (f3blk_004e0000_o2.cpp, SequenceSave4EA0A0, L45912-45984) の書込み列:
  1. time==-1.0f なら time=DAT_0106caf8。
  2. count=0、countPosition=(unsigned short*)Writer->position を控え、FUN_006db460(&count, 2) で件数領域を予約書込み。
  3. manager があり (ActiveMask()&1) のとき全 sequence について、sequence && sequence->data の場合だけ:
     a. `unsigned char length = static_cast<unsigned char>(strlen(sequence->name))`
     b. FUN_006db460(&length, 1) — 長さバイト書込み
     c. FUN_006db460(sequence->name, length) — 名前書込み。サイズは切り捨て後の length そのもの
     d. sequence->FUN_0049cbb0(time)
     e. ++count
  4. *countPosition = (unsigned short)count。
- キャスト位置: strlen の結果に対して (unsigned char) キャスト。長さ 256→0、257→1 に切り捨てられ、名前書込みサイズも同じ切り捨て値になる。
- バイナリ裏付け (Fallout3.exe VA 0x004ea0a0、file offset 0xe94a0):
  - 0x004ea0e3: manager->flags(+8) を shr 3 して bit0 テスト = ActiveMask。
  - 0x004ea0f3: size は +0x3e の u16、sequences は +0x38。
  - 0x004ea106: sequence->data (+0x44) の null チェック。
  - 0x004ea110-0x004ea11d: name (+8) に対するインライン strlen ループ。sub eax,edx で長さ算出、0x004ea124 `mov [esp+0x18], al` が (unsigned char) 切り捨て。
  - 0x004ea12a 付近: FUN_006db460(&length, 1) 呼出。0x004ea136 `movzx ecx, byte [esp+0x18]` → 切り捨て値をサイズに FUN_006db460(name, length) 呼出。続いて FUN_0049cbb0(time)。
- null の扱い: sequence と sequence->data はチェックされるが sequence->name はチェックされない。バイナリの strlen ループは name の先頭バイトを無条件に読むため、name==NULL は回避分岐なしでクラッシュする。正典にも分岐はない。Rust 側は String で null を表現できないため、この経路はモデル化せず doc に明記した。

## 修正内容 (成果物: ~/workspace/openfallout3/vv-244/crate/)
- 対象ファイル: reatk-b1-e0000b/crates/fo3_gamebryo_core/src/reatk_b1_e0000b/m04.rs の write_sequences のみ変更。他関数は VV-191 のテキストから無変更で書き起こし。土台ツリー (vv-191/crate) は無編集、ツリー丸ごとコピーなし。
- 変更: 新規 seam 引数 `write_len: impl FnMut(u8)` を追加。`let length = s.name.len() as u8;` (=(unsigned char)strlen の切り捨て) を計算し、write_len(length) で値そのものを渡してから "write_len" / "write_name" / "seq_call" イベントを記録する。旧形の `name.len()==2` での "write_len2" イベント分岐 (イベント名への値の符号化) を撤廃。呼出順・件数・戻り値 (count, time) は従来どおり。

## テスト (実測、ログ: vv-244/test.log)
- 新形: cargo test --test reatk_b1_e0000b_t04 → 11 passed; 0 failed (実行ログで確認)。
  - ea0a0_write (更新): "ab" で捕捉値 [2]、ログは reserve_count/write_len/write_name/seq_call/store_count1。mask=0 で長さ書込みなし。manager なしでは active_mask も write_len も呼ばれない。
  - ea0a0_write_len_bytes (新規): 名前長 0,1,2,3,255,256,257 → 書かれるバイト 0,1,2,3,255,0,1 を表明 (256→0、257→1 の切り捨てを含む)。
  - ea0a0_write_len_skip_rules (新規): has_data=false と None を飛ばし、値列 [3,4]、件数 2、store_count を表明。
  - 他 m04 関数 8 テスト (ea7f0/ea8c0/eae00/eb2e0/eb390/eb7f0/eb9f0/ebd80) は VV-191 t04 から無変更で書き起こし、全て合格。

## 弁別 (旧形で失敗することの確認、スクラッチのみ、ログ: vv-244/scratch/oldform-test.log)
- スクラッチに旧形 write_sequences (write_len2/write_len イベントのみ、値なし seam) を再現し、新テストを旧呼出規約に合わせると: 8 passed; 3 failed。失敗は ea0a0 の 3 テスト全てで、理由はバイト値が観測できないこと (left: [] vs right: [2] / [3, 4] 等)。他 8 テストは旧形でも合格し、差異が 004ea0a0 に限定されることも確認。
- mutant/旧形はスクラッチでのみ再現し、確認後に削除済み。成果物ツリーは新形のみ。target は専用 CARGO_TARGET_DIR を使い終了後に削除済み。

## 変更範囲の確認
- 変更は 004ea0a0 の関数とそのテスト (t04 の ea0a0 系 3 テスト) のみ。他の 72 行 (RA-246 PASS 済み) には触れていない。台帳フリップなし、PC 不使用。
- 実行条件: VM cargo、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、toolchain 1.95.0 (/home/hatch/workspace/rust/rustup/toolchains/)。
