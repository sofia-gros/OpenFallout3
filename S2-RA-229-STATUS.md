# S2-RA-229 STATUS（完了）
対象: f3blk_004e0000_o2.cpp no-draft行 / VV-235による RA-204指摘2件修正の独立再照合
対象行: 004f06c0（行判定）、004eb950（テスト追加妥当性のみ、本体はRA-204 PASS確定・変更対象外）
実施: 2026-12-08 16:59〜17:1x JST。判定者≠実装者として RA-204/VV-195/VV-235 の記録は主張扱い、全て正典＋バイナリで自裏付け。

## 判定
- **004f06c0: PASS**
- **004eb950 テスト追加: 妥当（正典トレースを正しく符号化）**

## 根拠1: バイナリ同定
md5sum 自実行: cca1519163124089e768cfe336c416a5（期待値一致）。

## 根拠2: 基底連鎖の自裏付け（ra-229/dis-*.txt、objdump自解析）
- 004f06c0 本体冒頭 0x4f06e9: call 0x8f7c10（本体のいかなる格納より前）。
- 0x8f7c10: call 0x825800 → vtable格納 → [this+0x08]=0、ret。
- 0x825800: vtable格納 → [this+0x04]=0 → call *0xd9b068（引数として 0x108ed80 を push）→ vtable格納、ret。IAT を自前パースし 0xd9b068 = KERNEL32.dll InterlockedIncrement と確定（隣接 0xd9b064 = InterlockedDecrement）。
- 観測可能な状態変化の順序は (a) +0x04=0 → (b) InterlockedIncrement(&0x108ed80) → (c) +0x08=0。※0x108ed80 の push は (a) より前だが引数準備であり状態変化ではない。
- 本体後段（0x4f06fb〜）: [this+0x0c]=0、[this+0x10]=0、add [0x10f31d8],1（first）、add [0x10f3240],1（second）、[this+0x14]=0、[this+0x18]=0（pair、レイアウト vtable+0/unk04+4/unk08+8/unk0c+0x0c/unk10+0x10/pair+0x14 と整合）、call 0x8feed0(source)、add [0x10f321c],1（own）。RA-204 確認どおり保存。
- 最終形 construct_counted との要素比較: unk04=0 → base_counter wrapping_add(1) → unk08=0 → unk0c=0 → unk10=0 → first wrapping++ → second wrapping++ → pair 零化 → init(source) → own wrapping++。全要素・順序一致。本体の add 1 も InterlockedIncrement も u32 mod 2^32 であり wrapping 意味論一致。初期値センチネル（MAX）は全フィールドが返却前に上書きされるため未初期化ストレージ模型として妥当。vtable 格納は本クレートの模型外（従来行と同扱い）。

## 根拠3: diff 自実施（ra-229/diff-vv195-vv235.txt、109行・3ハンク）
変更は (i) 004f06c0 節（CtorGlobals.base_counter、CountedObj.unk04/unk08 追加、construct_counted 本体、counted_ctor テストの新フィールド対応、counted_ctor_base_chain 追加）と (ii) 004eb950 の新規テスト scan_list_early_exit_and_assignment 追加のみ。他21行の実装・テストは無変更。Cargo.toml 同一。VV-235 の diff 主張は正確（counted_ctor の変更は対象行自身のテスト内であり「他行」ではない）。

## 根拠4: 004eb950 テストの独立再計算
正典 Check: 自旗→即 true／リスト走行は while(it && !r) で GetNext 前進、非null項目で r = (c->unk0c != 0) と代入（OR でない）、null 項目は r 不変／r 真ならグループ未参照で return／グループ子へ再帰し真で即 return。バイナリ 004eb950 でも独立確認（bl=r、setne による代入、!r 短絡ループ、vtable+0x0c グループ、子数 +0xa6・配列 +0xa0）。
新規テストの再計算: [flagged(7), clean(0)] → 1項目目で r=true、短絡で2項目目未読 → true。早期終了が無ければ代入で r=false に上書きされ false になるため弁別的。[clean, flagged, clean]（node4）→ false→true で短絡 → true、同様に弁別的。正しく符号化されている。

## 根拠5: テスト自再実行（flock -w 1800、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、終了後 target 削除済）
- 修正形: **20 passed / 0 failed**（ra-229/test-fixed.log）。
- 自作 mutant A（基底連鎖除去、ra-229/mutant-chain）: 18 passed / **2 failed**（counted_ctor、counted_ctor_base_chain）。
- 自作 mutant B（scan 早期終了除去、ra-229/mutant-scan）: 19 passed / **1 failed**（scan_list_early_exit_and_assignment のみ）。
VV-235 の実測主張（20 green／mutant 2件・新規のみ失敗）を全て再現。ただし判定根拠は上記要素トレースであり、テスト全緑自体は根拠にしていない。

## 訂正事項
過去レーン（RA-204／VV-235）の根拠記述に誤りは見つからなかった。補足として、基底連鎖の「順序」は状態変化の順序であり、InterlockedIncrement の引数 push 自体は +0x04 格納より前に発行される（引数準備、観測不能）点を明記する。

成果物: ~/workspace/openfallout3/ra-229/（dis 4件、diff、テストログ3件、mutant 2件）。台帳フリップなし、PC 未接触。
