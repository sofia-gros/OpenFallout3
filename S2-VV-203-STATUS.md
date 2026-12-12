# S2-VV-203 STATUS — 004f0de0 (f3blk_004e0000_o2.cpp)

- 開始: 2026-12-08 16:07 JST
- 対象: 正典本文 004f0de0、1113 行。下書き: vm-drafts/reatk-b1-e0000f の m08::initialize_ref (VV-189 で hold・専任推奨)
- バイナリ md5: cca1519163124089e768cfe336c416a5 を work/p3/Fallout3.exe で自分で確認済み (一致)
- 正典切り出し: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp の @f3 0x004f0de0 マーカー (0-index 37206) から次マーカー 004f76d0 (38319) まで 1113 行を vv-203/scratch/canon_004f0de0.cpp に切り出し、自分で数えた (1113 行一致)。プリアンブル (ThreadData/SetWarningState/SetThreadAllowChanges/GetWarningCount、Form/BaseForm/NpcForm/CreatureForm/Cell/World/ExtraList/Ref の inline 定義群、FUN_004e6d80 / FUN_004e8880 / FUN_00564e60 / FUN_0055d310 / FUN_00439f90 / FUN_00569840 の同一ファイル内定義) も精読した。
- バイナリ実体確認 (objdump、vv-203/scratch/disasm.txt): finite 判定 (0xc01895: 指数ビット != 0x7ff0) → inf 判定 (0xc018aa) の x,y,z 短絡順序、警告状態 inc/dec+0 クランプ、health の符号なし変換 (fild+2^32 補正、.rdata 0xdb5744 = 4294967296.0f を LE デコードで確認、比較定数 0xdb39b8 = 1.0f)、FUN_004e6d80 の 2 回呼出 (0x4f109f / 0x4f111d)、scale-extra の operator new サイズ 12 (=NiPoint3 3×f32)、player ブロック (0x4f1271-0x4f12a1: this==[0x107a104] で FUN_00584710 を呼び結果を 0x10f2e90 へ格納)、exterior ログでの FUN_004e8880 の 2 回呼出、最終ブロックと FUN_0055d310 のインライン展開 (base 種別 0x1b→+0x30、0x2a/0x2b→+0x64) — いずれも正典本文と一致。正典とバイナリの食い違いは見つからなかった。
- DAT_0108ec68 (ゼロ点): RVA 0xc8ec68 は .data の raw 範囲 (RVA 終端 0xc6c800) の外・仮想範囲内 = 実行時ゼロ初期化領域。よって position/rotation リセット先は (0,0,0) で確定。DAT_010f2e90 も同領域 (ゼロ初期化 f32 グローバル)、かつ f3blk_008e0000 側で除数として読まれる実在の観測可能グローバル。
- 文字列定数: .rdata の 0xdceb60 / 0xdceb18 / 0xdcead0 / 0xdcea28 / 0xdce960 / 0xdce8c0 / 0xdb3438(空文字列) を LE デコードし正典コメントと一致を確認。

## 差異 (下書き m08::initialize_ref に対する要素単位照合の結果)

- D1 (欠落): actor ブロック末尾の player 専用グローバル書込が丸ごと欠落。正典: actor == グローバル player 参照のとき FUN_00584710(player+0x9c, 0.0, 0, 1, 0, 0) を呼び、戻り値をグローバル f32 (DAT_010f2e90) へ格納する。下書きはコメントで「観測不能」としたが、上記グローバルは他関数で除数として読まれる観測可能な状態であり、呼出自体も副作用。→ 後継で is_player / player_seam_value (呼出結果シーム) / player_global (出力) を追加し、SetEssential の直後・actor ブロック内で実装。
- D2 (型・符号性): health 再スケールの最大値変換。正典 FUN_00456720 は unsigned int 戻りで (float) 変換は符号なし (バイナリで裏付け済)。下書きは max_health: i32 で `as f32` = 符号付き変換。高ビット側の値で結果が変わる。→ max_health: u32 へ変更。
- D3 (ヘルパ意味論の未実装): FUN_004e6d80 (同一ファイル内定義) を下書きは実効スケール済みの入力として snapshot 化し、base 種別 0x2a (NPC、base+0x1d4 の f32) / 0x2b (Creature、base+0x13c の f32) の乗算 (被演算順序は base 側 × ref 側、f32 乗算) を実装していない。さらに scale-extra のオフセット写し→各成分へ実効スケールを f32 乗算→書戻し、という中身もイベントのみで値が無い。→ base_scale 入力を追加して実効スケールを計算し、scale_extra_offset: [f32;3] をその場で更新する。
- D4 (引数値の喪失): SetTemplateFlag の引数。正典: flag=false で初期化し、npc が存在するときだけ npc の述語結果で上書き。下書きは npc_flag 入力を未使用で、イベントに値が無く、npc 不在の入力も無い。→ npc_present を追加し set_template:{flag} とする。
- D5 (引数値の喪失): SetEssential の引数。正典: actorBase data の !(flags & 0x200) を無条件に渡す。下書きは essential 入力を未使用でイベントに値が無い。→ set_essential:{essential} とする (essential 入力 = その述語結果シーム)。
- D6 (引数値の喪失/反転の不可視): linked ブロックの FUN_00454260 引数。正典: extra 述語が真なら !linked->IsDisabled()、偽なら linked->IsDisabled()。下書きのイベント名は分岐しか表さず、反転の取り違えが観測不能。→ set_disabled_mirror:{!linked_disabled} / set_disabled_linked:{linked_disabled} と値を付ける。

## 差異なしと確認した主点
初期化済み早期 return、fixup 呼出 (引数 0)、警告状態 on→カウント 0 の順序、種別 44/45 ログと IsDeleted→SetDeleted(true)、pos/rot の finite×3→inf×3 短絡順序とゼロ点リセット、extra 初期化の無条件呼出、health != 1.0 のときだけ最大値取得→乗算格納、種別 41 かつ extra 値 1 のときだけ component 種別 (base+0x84 の u8) を格納、39f90 ブロック内の world 追加、actor: ready でないとき初期化、状態なし&&述語のとき値 2 設定+イベント 3、base data 述語&&!7a00 のとき適用、非 actor のときだけ edf90→参照ベクトル設定、allow-changes 保存/復元 (旧値は bit0 の反転) を挟んだ linked ブロック (toggle 保存→false→…→復元)、ed250 無条件呼出→allow-changes 復元の順序、b010 結果の格納、rot.z の wrap、4240(true)、base あり&&種別 != 40&&extra110 ありのとき除去、警告状態 off→errors 読取→旧カウント復元の順序、errors != 0 のときの interior/exterior/セルなしの 3 分岐ログ、container (種別 0x1b/0x2a/0x2b) のときの selection 3 呼出+空なら b8e0、eb9f0、初期化フラグ (0x200000) クリア、最終ブロック (base の flags&64 && IsDisabled && world あり→pending 呼出)。

## シームとして保持 (差異としない、理由)
- warning_count_after: GetWarningCount() の読取シーム。間の被呼出側での増分は本区間からは決定不能 (ロガー本体は区間外)。
- has_39f90: 特定 2 グローバルとのポインタ同一性シーム。world: FUN_004e8880 結果シーム (親セル→world、無ければ子セル→world)。container: FUN_0055d310 非 null シーム (意味論は上記で確認済)。check_* 群: 区間外被呼出の述語シーム。
- FUN_004ebb30(1.0): 区間外被呼出のためイベントのみ (this->scale への格納かどうかは区間からは断定しない)。
- scale-extra 新規生成時: 初期オフセットはコンストラクタ (区間外) 由来。scale_extra_offset 入力は「スケーリング時点の extra オフセット」として両ケース共通のシームとする。
- base が null のとき正典が無条件デリファレンスで落ちる箇所 (種別 41 判定、actorBase、最終ブロック等) は、移植側フィールドがデリファレンス後の値を表す前提とし、クラッシュ再現はしない。

## 修正 (後継コピー vv-203/crate、下書きツリー無編集)
- D1: InitState に is_player / player_seam_value / player_global を追加。actor ブロック内 SetEssential の直後で is_player のとき player_global = player_seam_value + イベント player_global_set:{値}。
- D2: max_health を u32 化 (符号なし変換)。
- D3: base_scale 入力と effective_scale() を追加 (種別 0x2a/0x2b のとき base_scale * scale、それ以外は scale)。scale_extra_offset: [f32;3] を追加し、実効スケール != 1.0 のとき各成分へ実効スケールを f32 乗算して書戻す。
- D4: npc_present を追加し set_template:{npc_present ? npc_flag : false}。
- D5: set_essential:{essential}。
- D6: set_disabled_mirror:{!linked_disabled} / set_disabled_linked:{linked_disabled}。

## テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形: 26 passed / 0 failed (実ログで確認。初回は d2 の期待文字列が f32 Display の最短往復表記とずれて 25/26 だったため、数値比較に直して再実行し 26/26)。
- mutant (スクラッチ側コピーのみ、vv-203/scratch/mutants.log): M1 player 書込除去→d1 FAILED / M2 符号付き変換→d2 FAILED / M3 実効スケール=sacle素通し→d3 の 3 件 FAILED (他種別テストは mutant と一致する形のため pass、想定どおり) / M4 npc 不在を無視→d4 FAILED / M5 essential 値なし→d5 FAILED / M6 mirror 反転除去→d6 FAILED。全差異に弁別性あり。

- 段階: [x] 所在確認 [x] 正典精読・要素照合 [x] 修正 [x] テスト+mutant [x] 最終報告
- 成果物: vv-203/crate (src/m08.rs, tests/t08.rs)、証跡: vv-203/scratch/{canon_004f0de0.cpp, disasm.txt, mutants.log}
- 再照合は別 RA レーン担当 (本レーンでは台帳フリップなし)
- 台帳フリップなし / PC 不接触 / 下書きツリー無編集 (修正は vv-203/crate 後継コピー)
