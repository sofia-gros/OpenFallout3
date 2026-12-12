# S2-RA-221 STATUS — 行 004ec740 supports_emittance 独立再照合
開始: 2026-12-08 16:55 JST / 完了: 2026-12-08
判定者: RA-221（実装者 VV-215 とは独立。VV-189/192/215 の記録は全て主張として扱い、正典とバイナリで裏付けた）

## 判定: PASS
VV-215 の最終形（~/workspace/openfallout3/vv-215/crate の supports_emittance）は、正典本文の計算トレースと
バイナリの呼出列に要素単位で一致する。D1–D5 の差異主張は全て実在し、修正は全て正典／バイナリ位置にある。
台帳フリップはしていない。PC 未接触。鍵素材未接触。/tmp 不使用。

## 本人確認
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5（指定値と一致）。

## 正典（自分で切り出し）
- f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp（58,374行）、マーカー1379行目。
- 関数スパン: 1524–1536行 = 13行（署名〜閉じ括弧）。本文トレース:
  result=false → `baseForm->typeID==0x1E && GetEmittance()` で早期 return true（&& 短絡）→
  `if (Get3D()) { result = RCheck3D(Get3D()); if (!result && GetEmittance()) DebugPrint(fmt, GetEditorName(), GetFormID()); }` → return result。
- プリアンブル（1380–1522行）: RFormStandIn4ec7{unk00; unsigned char typeID@+4}、
  RExtraListStandIn4ec7{GetEmittanceStandIn}、RRefStandIn4ec7 の vtable を自分で数えた:
  GetEditorNameStandIn = 仮想 index 76 → +0x130、Get3DStandIn = index 116 → +0x1D0。
  フィールド: refID@+0xC、baseForm@+0x1C、extraList@+0x40。GetFormIDStandIn は refID の inline getter。

## バイナリ（objdump 0x004ec740–0x004ec7b9、ra-221/disasm_004ec740.txt）
- xor bl,bl（result=false 初期化）。[esi+0x1c]→[eax+0x4] cmp 0x1e、jne で GetEmittance（call 0x40d890、ecx=esi+0x40）をスキップ。test eax / je で早期 return 1 を制御。
- Get3D: vtable +0x1d0 を 2回呼出（0x4ec760 / 0x4ec770）。1回目 null で 0x4ec7b5 へ。2回目の戻りを push し check（call 0x4ec6c0）、結果 bl。
- test bl / jne で 2回目 GetEmittance をスキップ。2回目 GetEmittance 後 test で debug を制御。
- D4: 0x4ec797 mov eax,[esi+0xc] → 0x4ec79c push eax の後に、vtable +0x130 GetEditorName 呼出（0x4ec7a5）→ push eax → push 0xdce568 → call 0x887da0。すなわち formID の読取・push が editor name 呼出より先（正典 C++ 本文の引数記載順と食い違う → バイナリ優先）。
- 書式文字列: VA 0xdce568 → .rdata ファイルオフセット 0x9ccf68、実バイト =
  "3D for Ref '%s' (%08X) does not support external emittance but ref has explicit emittance data" + NUL を確認。

## D1–D5 ごとの確認結果（旧下書き vm-drafts/.../reatk_b1_e0000c/m04.rs:149–172 を自分で読んで照合）
- D1 実在: 旧下書きは emittance: bool 入力 snapshot。最終形は `base_type==0x1e && probe.get_emittance()` の短絡位置で呼び、2回目は `!result && probe.get_emittance()`。呼出回数・位置・「回ごとに値が変わり得る」性質が復元されている。
- D2 実在: 旧下書きは obj3d_check: Option<bool> に畳み込み。最終形は get_3d を2回呼び、2回目の戻り（None でも無条件に）を check_3d へ渡す — バイナリの push eax（無条件）と一致。
- D3 実在: 旧下書きは editor_name: &str 入力。最終形は debug 分岐内でのみ get_editor_name() を呼ぶ。
- D4 実在・バイナリ優先で修正正当: 最終形は debug 分岐で get_form_id() → get_editor_name() の順に取得（バイナリ順）。書式化される文字列自体は正典書式と同一。
- D5 実在（副次）: 旧下書き base_type: Option<u8>（None=不一致として続行は正典に無い）。最終形は素の u8。正典の baseForm 無条件参照はバイナリ [esi+0x1c] 無条件ロードとも一致。baseForm=null は未定義動作として対象外（記録のみ）で妥当。
- 一致していた要素も自分で確認: 早期 return true の条件形、result 初期値 false、debug 条件 (!result && emittance)、debug 文字列・%08X 相当書式、戻り値 result — 全て旧下書き・最終形とも正典通り。

## 最終形の要素単位比較
呼出位置・回数・引数・短絡の全要素が正典トレース＋バイナリ順序と一致:
get_emittance（最大2回、位置2箇所とも短絡ガード内）／get_3d（正確に2回、存在時のみ2回目）／
check_3d（1回、引数=2回目 get_3d の戻り）／get_form_id→get_editor_name（debug 分岐のみ、バイナリ順）／
result 初期値・早期 return・最終 return。差異なし。

## テスト再実行（自分の実測、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済）
- 修正形（ra-221/crate-test コピーで実行）: **19 passed / 0 failed**（test-fixed.log）。対象行テスト8件＋他11件。
- 自分の mutant（ra-221/mutant/ のスクラッチコピーのみ、成果物ツリー無編集）:
  - mA（debug で editor_name を form_id より先に取得 = D4 逆転）: 17 passed / **2 failed**（ec740_check_receives_second_get3d_value、ec740_other_type_never_queries_emittance_first）— D4 弁別あり。
  - mB（get_3d を1回だけ呼び最初のトークンを check に再利用 = D2 退行）: 14 passed / **5 failed**（check 引数が Some(10)≠Some(20)、2回目 null ケース等）— D2 弁別あり。
- 判定根拠は上記要素トレースであり、テスト全緑は根拠にしていない。

## 訂正（判定とは別記録）
- VV-215 の「本体 1524–1535行目（12行）」は1行ずれ: 関数スパンは 1524–1536 の13行（閉じ括弧を含む）。閉じ括弧を除く12行という数え方なら合うが、範囲表記としては 1536 までが正しい。トレース内容への影響なし。
- VV-192 の hold 理由「正典本文137〜539行の巨大関数」および本行の「(159)」という規模は、正典本文には対応しない（本行の正典本文は13行スパン＋プリアンブル約140行）。159 は正典ではなく下書き側の規模とみられる。規模主張としては VV-215 側（小さい本文＋プリアンブル）が実態に合う。

## 成果物
- ra-221/disasm_004ec740.txt、ra-221/test-fixed.log、ra-221/test-mutant-mA.log、ra-221/test-mutant-mB.log、ra-221/crate-test/（実行コピー）、ra-221/mutant/（mA/mB スクラッチ）
