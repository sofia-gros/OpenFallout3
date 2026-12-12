# S2-VV-233 STATUS

対象: f3blk_004e0000_o2.cpp 行 004f19a0 (load_ref) の要素単位完全転写照合と修正
レーン: VV-233（この1行のみ担当）

## 段階記録
- 2026-12-08 開始。バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5（指定値と一致、~/workspace/openfallout3/work/p3/Fallout3.exe）。
- VV-189 verdicts.tsv の当該行を確認: mismatch。下書き所在（主張）= vm-drafts/reatk-b1-e0000e/crates/fo3_gamebryo_core/src/reatk_b1_e0000e/m12.rs::load_ref。実在確認済み（m12.rs 120行、load_ref 収録）。
- 特記（VV-189 主張）: フォーマット呼出の引数落とし — HeaderBadRec/HeaderBadNoRec イベントが書式引数（ファイル名・行 0xac3・id・describe・version・flags）を保持しない。本レーンで正典＋バイナリ両方で裏付け済み（下記）。
- 正典本文: f3blk_004e0000_o2.cpp 22629〜22759 行 = 関数本体 131 行。プリアンブル（22346 行〜、283 行）も読了: LoadForm(describe vslot 0x130 / type+4)、LoadRecord(id+0, type+4, flags0+5, version+9)、LoadManager(record+0x84, version+0x80, position+0x14, FUN_006daa00/006db490/006db890/006db950)、LoadObject(isActor vslot 0x100, reset vslot 0x1cc, actorState vslot 0x21c, formFlags+8, base+0x1c, scale+0x38, extra+0x40, light+0x5c)、inline FUN_00440da0=(formFlags>>11)&1 / FUN_00440d80=(formFlags>>5)&1、inline Container()（base null→0、type27→base+0x30、type42/43→base+0x64、他→0）。
- バイナリ照合: objdump 0x4f19a0〜0x4f1db8 で全呼出・分岐を確認。正典本文と一致（詳細は vv-233/disasm.txt）。
  - 書式文字列は .rdata から実物取得し正典と一致を確認: HDR_REC VA 0xdb6120 (off 0x9b4b20)、HDR_NOREC VA 0xdb60b0 (off 0x9b4ab0)、OVER_REC VA 0xdb5f90 (off 0x9b4990)、UNDER_REC VA 0xdb5f08 (off 0x9b4908)、OVER_NOREC VA 0xdb5ea8 (off 0x9b48a8)、UNDER_NOREC VA 0xdb5e48 (off 0x9b4848)、ファイル名 VA 0xdcebd0 (off 0x9cd5d0)。行番号 push 0xac3 / 0xb42 もバイナリで確認。
  - light 定数 DAT_00db7260: .rdata off 0x9b5c60, LE ffff7fff = f32 bits 0xff7fffff。バイナリ flds 0xdb7260 → light+8 へ格納、+4=0, +0=0 の順も確認。
  - 末尾比較は unsigned（jbe/jae、end vs start+length、lea による u32 wrap）。Version 比較は unsigned byte（jae/jb vs 0x43）。
  - 末尾ブロック: record 存在時は end==limit でも form 検索（FUN_00455190）を無条件に呼ぶ（0x4f1ca6〜、比較前）。describe は over/under 時のみ。
  - start の Position 読取はヘッダ4バイト読取の後（0x4f1a7d〜）。
- 段階: 差異列挙を確定し、後継クレート作成へ進む。

## 差異（下書き m12.rs::load_ref vs 正典＋バイナリ、自分で裏付け済み）
1. 【特記・引数落とし 確定】HeaderBadRec/HeaderBadNoRec が書式呼出の全引数を落とす。正典/バイナリ: Rec=(書式 VA 0xdb6120, ファイル名 VA 0xdcebd0, 行 0xac3, record->id, form->describe(), record->version(+9), *(u32*)&record->flags0(+5))、NoRec=(書式 VA 0xdb60b0, ファイル名, 0xac3, 管理側 Version())。書式文字列は .rdata 実物と正典で一致。末尾 over/underrun 報告も同様に全引数落とし（書式4種 VA 0xdb5f90/0xdb5f08/0xdb5ea8/0xdb5e48、差分、ファイル名、行 0xb42、id/describe/version/flags語 または Version()）。
2. フォーム検索＋describe の欠落: ヘッダRec では検索→describe の呼出列自体が無い。末尾では record 存在時に end==limit でも検索を無条件に呼ぶ（バイナリ 0x4f1ca6〜で比較前）点も下書きに無い（describe は over/under 時のみ、は正典通り後継で再現）。
3. snapshot 化（呼出の時点・回数・副作用の喪失）: isActor（正典5箇所で都度 vcall）／管理側バッファ判定 FUN_006daa00（冒頭・末尾の2回、独立）／ヘッダ読取 FUN_006db490(&hdr,4)／長さ読取 FUN_006db490(&len,2)／Position（start はヘッダ読取の後に取る＝読取で進んだ位置、下書き pos_start は時点不定の snapshot）／GetRecord（ヘッダ時と末尾で再取得）／Version（NoRec報告・extraFlags・scale gate で都度、符号なしバイト比較 vs 0x43）／件数読取 FUN_00454340(&count,2)（A: flags&0x10000000 && !isActor の内側でのみ、B: flags&4 で常時、count=0 でも読取自体は実行）／scale 読取 FUN_00454340(&scale,4)（格納先は scale フィールド自体）／追加データ述語 FUN_0040baf0(8)。
4. Container の base null 欠落: 下書きは base_type だけで真偽化し base の有無を見ない（type 27/42/43 でも base null なら正典は分岐に入らない）。また +0x30/+0x64 のオフセット区別も消えている（後継は container_offset として保持；本関数内での下流利用は null 判定のみ）。
5. light 定数の snapshot 化: 正典は定数 DAT_00db7260（.rdata off 0x9b5c60, LE ffff7fff = f32 bits 0xff7fffff）を書く。下書きは任意入力 light_default。
6. limit 計算: 正典/バイナリは u32 wrap（lea）＋符号なし比較（jbe/jae）。下書きの `start + length` は debug で overflow panic しうる形（後継は wrapping_add/sub、比較は u32 符号なし）。
- 差異でないと確認した点: 基底ロード (flags,more)、set_true 条件、reset 述語のビット（inline 関数＝formFlags フィールド読取、bit11→bit5 の短絡順もバイナリ一致）、extraFlags の 0x10 化、ExtraLoad1 の flags|more、ExtraLoad2 の短絡（(flags&extraFlags) 成立時は isActor を呼ばない、バイナリ一致）、scale の version>=0x43 && flags&0x10、light の c→b→a 格納順。

## 修正（後継クレート、 下書きツリー無編集）
- ~/workspace/openfallout3/vv-233/crate/ (vv233-load-ref): src/lib.rs (347行) に LoadSeams トレイトとして全呼出を正典位置で呼ぶ load_ref を実装。Report 列挙型が書式呼出の全引数（書式定数・ファイル名・行・差分・id・describe・version・flags語）を保持。定数は全て .rdata ファイルオフセット＋LE で裏付け済み（lib.rs の doc に VA/off 記載）。
- テスト: tests/load_ref.rs 12 件（引数完全性、start 時点、buffer 2回独立、末尾 equal での検索、wrap、container null、count 読取、scale gate/格納、light 定数、全順序トレース、ガード類）。

## テスト実測（実ログ vv-233/test.log）
- 修正形: 12 passed / 0 failed（ユニット0＋統合12＋doc0）。
- mutant（scratch 側コピーのみ、成果物には未適用）:
  - M1 buffer 判定を1回目でキャッシュ（下書き形）→ 8 passed / 4 failed（buffer_active_called_twice_independently, final_equal…, final_overrun…, header_bad_rec…）。
  - M3 start をヘッダ読取前に取る（snapshot 時点）→ 8 passed / 4 failed（start_position…, buffer_active…, final_overrun…, full_order_trace）。
  - M2 Container の base null チェック除去 → 11 passed / 1 failed（container_requires_base_present のみ、弁別的に検出）。
- 実行条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（vv-233/target と scratch/target は終了後に削除済み）。
- hold: なし（全要素を正典＋バイナリで裏付け、修正完了）。台帳フリップはしていない。再照合は別 RA レーン担当。
