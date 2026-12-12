# S2-VV-224 STATUS (f3blk_004e0000_o2.cpp 行 004efdb0 toggle_counter)

- 開始: 2026-12-08 16:46 JST
- 担当: VV-189 mismatch / VV-192 hold (正典137行級) の 004efdb0 のみ
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe、期待値と一致) ✓
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行 47057–47192 (136行、切り出し vv-224/canon_004efdb0.txt)
- バイナリ実体: objdump 0x004efdb0–0x004efeb7 (vv-224/disasm_004efdb0.txt)。正典とバイナリは一致 (下記)
- 下書き実在確認: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m02.rs::toggle_counter (237行目〜) ✓ テストは tests/reatk_b1_e0000c_t02.rs
- 後継コピー: ~/workspace/openfallout3/vv-224/crate/ (最小足場: m02 のみ収録、下書きツリー無編集)
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。再照合は別 RA レーン担当。

## 段階
- [x] バイナリ md5 確認、正典切り出し・行数計数、プリアンブル (同一名前空間内の構造体・inline IsFlag30・v100 宣言) 読解
- [x] バイナリ逆アセンブルで正典裏付け (次節)
- [x] 要素単位比較・差異列挙
- [x] 後継コピーで修正
- [x] テスト (修正形 + mutant) 実測

## バイナリ裏付け (正典と一致、食い違いなし)
- 0x5c の null テストで早期 return。on は setne→lea -1(%ecx,%ecx) で 2*on-1 を作り [state+4] へ符号付き加算・格納
- clamp: cmpl $0,[state+4] + jge (符号付き) = 正典の < 0 判定と一致。head (state+0) へ 0 格納
- switch: sub $0 で je (case0)、sub $1 で jne (脱出) = カウンタ 0/1 のみ処理
- case0 (0x4efe77): push $0x7e、lea [this+0x40]、call 0x40a4c0。null なら 0、非 null なら [e+0x1c]→[+0x10] を head へ
- case1 (0x4efe02): [this+0x3c] null テスト→call 0x4d3490 (1回)。ループ: data=[node]、null で break、push 0 / push $0xf4d77c / push $0xf460fc / push 0 / push [item+0x1c]、call 0xc0050a (RTTI キャスト)。結果の [+0x48] を shr $0x1e (論理) して bit0 テスト = inline IsFlag30 ((unk48>>30)&1)。真なら head=item で break、偽なら node=[node+4] で継続
- 末尾 (両ケース): vtable+0x100 の仮想呼出 (正典 v100、bool、test %al) が真で return。偽の場合のみ [this+0x1c]→cmpb $0x1c,[+4] (符号なしバイト比較) で return 判定。最後に push 0/1 で call 0x454200
- 定数: 0x7e (push 即値)、0x1c (cmpb 即値)。DAT_00f460fc / DAT_00f4d77c は .data セクション内 (ファイルオフセット 0xb442fc / 0xb4b97c)。先頭 LE u32 = 0x00eaaa7c, 0x00000000、続いて ".?AVTESB..." 型名文字列 = RTTI 型記述子オブジェクトであり、そのアドレス自体がキャスト引数として渡される

## 差異 (全て「呼出の snapshot 化」、VV-189 の主張を正典本文+バイナリで裏付け)
カウンタ加減・符号付き clamp・head クリア・switch 構造・末尾の早期 return 順序・フラグ呼出の引数 0/1 は下書きと一致。差異は以下の呼出列:
1. extra 取得 (FUN_0040a4c0(0x7e) → e ? e->unk1C->unk10 : 0): 正典は case0 でのみ 1 回呼ぶ。下書きは入力 extra として呼出前に snapshot 化
2. リスト先頭取得 (FUN_004d3490): 正典は case1 かつ所有者非 null のとき 1 回呼ぶ (空リストでも呼ぶ)。下書きは has_container bool + items Vec の snapshot で呼出なし
3. RTTI キャスト (FUN_00c0050a(base, 0, &DAT_00f460fc, &DAT_00f4d77c, 0)) + IsFlag30: 正典は訪問ノードごとに 1 回呼び、真の最初のノードで停止、null data で break。下書きは flag30 bool の snapshot で呼出なし
4. 仮想述語 v100(): 正典は case0/case1 の末尾でのみ 1 回評価。下書きは is_player bool の snapshot
5. 型判定 unk1C->unk04 == 0x1c: 正典は v100() が偽の場合のみ読み取る (短絡)。下書きは base_type: u8 の snapshot を常時保持
※キャスト結果が null の場合、正典/バイナリは [+0x48] を無条件に逆参照する (未定義動作、一致対象外)。seam は bool を返すため再現せず、hold ではなく対象外として記録する

## 修正 (後継コピー vv-224/crate、m02.rs の toggle_counter のみ)
- ToggleState から extra/is_player/base_type の snapshot 欄を除去。ListItem は flag30 を除去し base (it->unk1C トークン) を保持
- toggle_counter に seam を追加し正典位置で呼ぶ: extra_7e(i32)->Option<i32>、list_head()、cast_flag30(i32)->bool、is_player_v100()->bool、base_type()->u8
- 呼出回数・順序・短絡は正典通り: extra は case0 のみ引数 0x7e で 1 回、list_head は case1+所有者ありで 1 回、cast は訪問ノードごとに最初の真まで、v100 は case0/1 のみ 1 回、base_type は v100 偽の場合のみ 1 回。カウンタ 2 以上・状態なしでは seam は一切呼ばれない
- フラグ呼出は従来通り log の "set_flag:0"/"set_flag:1" として正典位置に残置

## テスト実測 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形: 21 passed / 0 failed (ログ: vv-224/test-fixed.log)
- mutant (スクラッチ側コピー vv-224/scratch/ でのみ適用、成果物ツリーには未適用を確認済):
  - mutant-a (v100 と base_type を switch 前に先行評価する旧 snapshot 形): 17 passed / 4 failed — 弁別確認
  - mutant-b (extra を無条件に先行評価する旧 snapshot 形): 15 passed / 6 failed — 弁別確認
  - mutant-c (cast を全ノードへ先行評価): 19 passed / 2 failed — 弁別確認
  - ログ: vv-224/test-mutant-{a,b,c}.log
- 下書きツリー無編集を diff で確認済
