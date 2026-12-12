# S2-RA-157 STATUS — f3blk_006e0000_o2 2行独立再照合 (006fa160 / 006fdb80)
開始: 2026-12-08 09:07 JST / レーン: RA-157 (VV-145 修正形の独立再照合)
バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5
## 自分の証拠
- 自前 objdump: ra-157/dis_006fa160.txt / dis_006fdb80.txt
- 006fa160 末尾: 6fa2f0 child [vtable+0x28]=v10 / 6fa2fa child [vtable+0x704]=v449 push edi(this) / 6fa308 owner [vtable+0x2f4]=v189 push 1,0,esi(pkg) ecx=edi / 6fa319 ecx=[0x107a104] call 0x76dc50 — 4呼出・正典テキストと一致
- 006fdb80: 6fdbc8 call 0x564bf0 → 6fdbd3 call 0x765ee0 → 6fdbdb call 0x4e9050(push topic) → 6fdbe0-6fdbe6 で初めて null 判定。flag78=[esi+0x78] 書込は 6fdd32 (bl=0、名前分岐内 bd00c0 の後) の1箇所のみ、初期化書込なし
- diff vv-143↔vv-145: m09.rs / m10.rs / tests/trace_expectations.rs の3ファイルのみ
## 進捗
- [x] 正典・バイナリ照合 (両行)
- [x] 修正形の全体照合
- [ ] テスト実測
- [x] テスト実測: 自分で実行 (flock, CARGO_BUILD_JOBS=2, 専用 target ra-157/target、実行後削除済) — b-crate ok 22 passed; 0 failed (ra-157/test-b-crate.log 実読)。緑は回帰確認のみ、判定根拠は正典+バイナリ照合。
## 判定 (ra-157/verdicts.tsv)
- 006fa160: PASS — 末尾4呼出 (10/449/189/0x76dc50) 順序・引数一致、末尾以外も全照合一致
- 006fdb80: PASS — 無条件ペアは response 取得後・null判定前、flag78 書込は名前分岐内1箇所のみ・入力保持、全経路一致
- 差分範囲: 対象3ファイルのみ、他行不変を確認
完了: 2026-12-08。台帳フリップなし。PC 未接触。
