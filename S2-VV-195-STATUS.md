# S2-VV-195 STATUS
開始: 2026-12-08 16:07 JST / 完了: 2026-12-08
対象: f3blk_004e0000_o2.cpp の VV-189 no-draft 47行のうち VA昇順 後半23行 (25〜47番目)
バイナリMD5: cca1519163124089e768cfe336c416a5 (playercam-work/Fallout3.exe で自ら確認済)
成果物: ~/workspace/openfallout3/vv-195/crate (新規クレート vv195_e0000_o2_second_half, src/lib.rs)
テスト: cargo test (flock, CARGO_BUILD_JOBS=2, 専用target, 実行後削除) — 18 passed / 0 failed (実ログ確認)

## 下書き不在の再確認
- vv-189/va_index.json で対象23行を照合: 21行は全ツリー言及なし。
- 004e9020 / 004e9050 は step2-scratch-dx1d の say_package 下書き内に seam 呼出先として現れるのみで、本体の下書きは存在しない (VV-189 の主張どおり)。よって「下書きが実在した」行は 0件、全23行が新規実装対象。

## 実装済み (23行, hold 0)
004e7ff0 storage挿入(item,owner)1回→item返却 / 004e8010 同型・別storage入口 / 004e82d0 vslot122 1回 / 004e8710 +0x20格納→slot48(2) / 004e8730 +0x24格納→slot48(2) (バイナリでも fstps 0x24・slot0x48 を確認) / 004e8b80 vslot108(a) / 004e8dd0 +0x1c 読取→呼出(self) / 004e9020 list呼出(value)→slot48(0x80000000) / 004e9050 同型・別list入口 / 004e9080 data(+0x5c→+0x08) 有無で値 or -FLT_MAX (0xff7fffff, バイナリ .rdata から実測) / 004e9160 result=0→target有で count>0 / 004e9170 target仮想呼出 (slot 0xb8) 無条件1回 / 004eb950 プリアンブル Check/GetNext の再帰走査 (自flag→リスト走査→vf0cグループ子再帰, 短絡保存) / 004ed400 基底構築 references=1,next=0,type=0x1d / 004eeb60 position複写→z差替→呼出1回 (原position不変) / 004f0680 プリアンブル Find (先頭から key 一致まで next 走査) →呼出1回 (不一致は null) / 004f06c0 構築順: unk0c/unk10=0→大域counter++→counter++→pair零化→init(source)→counter++ (u32 wrapping) / 004f40f0 プリアンブル本体まで実装: 一時強参照 inc→node確保→旧object相違時 dec/destroy→格納→inc→先頭リンク→count++→一時参照 dec/destroy / 004f9970 構築順: 基底ctor呼出→メンバctor呼出→byte04=0x3a→unk5c=0→init呼出→unk1c=0→unk3c=0 / 004fe220 (float)((int)byte / 100.0) 倍精度除算 (除数はバイナリから double 100.0 を実測) / 004fec40 size==0xffff のときだけ strlen 呼出 / 004fec60 value or 空文字列アドレス 0x00db3438 / 004ff460 4ワードを順に 0

## hold
なし (0行)。バグ修正済み特殊扱いの宣言もなし。
