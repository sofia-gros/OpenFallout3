# S2-RA-242 STATUS — 独立再照合: 行 004f01b0 (f3blk_004e0000_o2.cpp, multibound fixup) / VV-225 修正の再照合

- 実施: 2026-12-08 17:08–17:2x JST (RA-242、判定者≠実装者。VV-189/VV-225 の記録は主張として扱い、正典+バイナリで自己裏付け)
- バイナリ md5 自己確認: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/work/p3/Fallout3.exe) — 一致
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、プリアンブル+型定義 51179–51315 + 本体 51316–51386 を自分で切り出し (ra-242/canon.txt)
- バイナリ: 自分で objdump 逆アセンブル (ra-242/disasm_full.txt、0x4f01b0–0x4f04e0)
- 後継: ~/workspace/openfallout3/vv-225/crate (src/m08.rs::fix_bounds + BoundScene 継ぎ目)

## 判定: PASS

VV-225 の修正は正典・バイナリと要素単位で一致する。精度差異 (VV-189 主張 (2)) は観測不能という VV-225 の判定も、格子議論を自分で再検証して正しいと確認した。後継は観測不能と判定しつつ正典形 (f64 定数・f64 比較・格納点で f32 化) で実装されており、その形もバイナリと一致する。

## 精度主張への判定: VV-189 の主張 (2) は差異として成立しない (観測不能)。VV-225 の格子議論は正しい

### 定数の実値 (自分で .rdata ファイルオフセット + LE デコード、ra-242/verify_consts.py)
- 0xdce6c0 (file 0x9cd0c0): f64 1e-5 (bytes f168e388b5f8e43e) — 真に f64、f32 昇格値ではない
- 0xdc0760 (file 0x9bf160): f64 6.2831854820251465 (00000060fb211940) — Fraction で f32 値 (bits 0x40c90fdb) の昇格と完全一致
- 0xdce6b8 (file 0x9cd0b8): f64 1.5707963705062866 (00000060fb21f93f) — f32 (0x3fc90fdb) 昇格と完全一致
- 0xdce6b0 (file 0x9cd0b0): f64 4.71238899230957 (0000807cd91240) — f32 (0x4096cbe4) 昇格と完全一致
- 0xdce6a8 (file 0x9cd0a8): f64 0.0001 (2d431cebe2361a3f) — 真に f64
- 0xdbe0e0 (file 0x9bcae0): f32 9.999999747378752e-06 (acc52737) — 第2項だけ f32 閾値 (fcomp DWORD)
- 後継の Rust リテラル (6.2831854820251465f64 / 1.5707963705062866f64 / 4.71238899230957f64 / 1e-5f64 / 0.0001f64 / 9.999999747378752e-06f32) は上記バイナリ格納値とビット一致する形で解釈される

### 格子議論の自己再検証 (ra-242/lattice.py, lattice2.py)
- 解析的跨ぎ確認 (Fraction 厳密演算): 
  - π/2 項: 差は 2^-23 の倍数。83·2^-23=9.894371032714844e-06 < f32(1e-5)=9.999999747378752e-06 < 1e-5(f64) < 84·2^-23=1.0013580322265625e-05 → 両閾値の間に格子点なし
  - 3π/2 項: 差は 2^-21 の倍数。20·2^-21=9.5367431640625e-06 < 閾値 (両モデルとも f32 1e-5) < 21·2^-21=1.0013580322265625e-05 → 同上 (VV-225 記録が明示しなかった項だが自分で補って確認)
  - 2π 項: 差は 2^-21 の倍数。209·2^-21=9.9658966064453125e-05 < f32(0.0001)=9.999999747378752e-05 < 0.0001(f64) < 210·2^-21=1.0013580322265625e-04 → 両閾値の間に格子点なし
  - rotated 判定: f32(1e-5) の次の f32 は 1.0000000656873453e-05 > 1e-5(f64) → f32(1e-5) と 1e-5(f64) の間に f32 なし
- x87 80bit vs f64 近似: 閾値近傍 ±200,000 ulp で f64 減算が厳密値と一致しないケース 0 件、wrap 加算の f64→f32 格納が厳密演算→f32 格納と一致しないケース 0 件 (被演算子が共に f32 値=24bit 仮数で、同 binade では差が f64 に厳密に収まるため)。中点を跨がないという VV-225 の主張はこの厳密性で裏付けられる
- モデル走査 (厳密 Fraction モデル / 後継 f64 モデル / 下書き f32 モデルの3者比較): 臨界中心10点の ±200,000 ulp = 3,800,010 件で差分 0、ランダム 2,000,000 件 (全ビットパターン) でも差分 0。※走査は証明ではなく裏付けであり、判定の根拠は上記の解析的格子議論そのもの (格子点が閾値区間に入らないこと) に置く

### 実装形の一致
後継は (angle as f64 ± f64定数) as f32 の形、比較は diff を f32 化してから f64 閾値と比較 (第2項のみ f32 閾値を f64 昇格) — バイナリの fld f32 → fsub/fadd f64 定数 → fstp f32 → fcomp QWORD/DWORD の形と一致する。

## 要素単位の根拠 (正典本文 + バイナリで自己確認)

1. 入口: object null → false、呼出一なし (バイナリ test ebp,ebp → al=0 で epilogue)。後継 None→false ✓
2. 型判定: GetRTTI は vtable+0x08 仮想呼出、対象 RTTI 0x116d718、base は +0x04 を null まで走査 (0x4f01f1–0x4f0211)。後継は継ぎ目 is_kind_of_target をこの位置で呼ぶ ✓
3. 角度ヘルパ 0x822820、ecx=object+0x68 (回転行列)、angle は第1出力 [esp+0x18]。rotated = |angle| を f32 格納後に f64 1e-5 と比較 (fcomp QWORD 0xdce6c0)。後継 angle_is_rotated = (angle as f64).abs() > 1e-5f64 ✓
4. bound=[obj+0xac]、shape=[bound+0x0c]、null チェックなし (0x4f0257–0x4f025d)。後継は multi_bound→bound_shape をこの順・位置で呼ぶ ✓ (null bound は下記バグ級経路)
5. キャストヘルパ 0xc0050a を target 0xf4bd54 (AABB) → 0xf4bd74 (OBB) の順に2回無条件呼出 (間に分岐なし、source は共通 0xf4bd1c)。後継 cast_aabb→cast_obb 無条件 ✓
6. extents: aabb 非null なら aabb+0x18、次に obb 非null なら obb+0x18、両方 null なら大域 0x108ec68 (0x4f0291–0x4f02a3)。後継の if/else-if/else 順序一致 ✓
7. rotated 節: angle<0 で 2π 加算 (fld QWORD 0xdc0760 + fadd → fstp f32)、swap 判定は第1項 f64 閾値 1e-5・第2項 f32 閾値の OR 短絡、swap は extents.x/y 入替 + rotated=false、その後 2π 差の絶対値 < 0.0001 (f64) で rotated=false (0x4f02c7–0x4f0376)。後継の構造・順序・閾値幅一致 ✓
8. OBB 生成: aabb 無効化 → 0x48 バイト確保 (0x89eb90) → コンストラクタ 0xa9f4e0 → 軸は obj+0x68 から 9 dword を obb+0x24 へコピー → 取付 0x824c90、shape=新 OBB (0x4f037f–0x4f03c7)。後継 create_obb→set_axes→install_shape の順序一致 ✓
9. 中心決定: translate は obj+0x8c..0x94 を先に読む。WORD [obj+0xa8]==1 のときだけ children[0] ([obj+0xa0] 先頭) を取り、子が非null なら [child+0x20] (ワールドバウンド) の先頭3 float、ワールドバウンドが null なら大域 0x108edc8 (0x4f03cd–0x4f041d)。後継 translate→array_count==1→get_at→bound_center の順序・条件一致 ✓
10. 大域 0x108ec68 / 0x108edc8 は共に .data セクションの BSS 尾部 (vsize 0x23579c に対し raw 終端 VA 0x106c800、両アドレスはその先) = ゼロ初期化。自分で .text 全域を走査し、絶対アドレス指定のストア命令 (C7 05 / 89 05 / d9 1d / f3 0f 11 05) は両大域とも 0 件 → 非ゼロ初期化子なし (値はプロセス開始時 0)。後継は継ぎ目 (default_extents / bound_center のフォールバック) として値自体を継ぎ目側に委ねており、この扱いと矛盾しない ✓
11. SetCenter は shape の vtable+0xb8 (0x4f0421–0x4f0430)、中心の後に scale=[obj+0x98] を読み extents へ x,y,z の順に f32 乗算・格納 (fmuls/fstp の列)。後継 set_center→scale 取得1回→(x*s, y*s, z*s) の順序一致 ✓
12. 半 extents 格納: aabb があれば aabb+0x18..、obb があれば obb+0x18..、独立に両方ありうる (0x4f046a–0x4f0480)。後継の2つの独立 if 一致 ✓
13. UpdateBound は vtable+0xbc (0x4f0482–0x4f048d)、その後 found=true。後継 update_bound→found=true ✓
14. IsNode は vtable+0x0c、kind 節の有無にかかわらず object に対して呼ぶ (0x4f0498–0x4f04a2)。後継も無条件に is_node(object) ✓
15. 子走査: 初回は cmp WORD [parent+0xa8], 0 + jbe (符号なし)、反復ごとに再帰後に movzwl で個数を再読し inc 後に jb (符号なし) で継続判定 (0x4f04a8–0x4f04d4) = 個数は毎反復実質再読。子は [parent+0xa0]+i*4、null 子でも push して再帰呼出 (入口で false)。最初に true の子で即 return true、無ければ found を返す。後継 while i < array_count(parent) (毎反復再呼出、u32 比較 — バイナリの u16 ゼロ拡張と値域一致)、Option のまま再帰、即 return true、末尾 return found ✓

## bound null 経路 (バグ級) のモデル化判定: 妥当、記録として十分

- バイナリは bound=[obj+0xac] を無検査で [bound+0x0c] 参照する。bound が null ならアドレス 0x0c の読取りでクラッシュする経路であり、オーナー定義のバグ (クラッシュ) に該当する。
- 後継は multi_bound が Bound (非 Option ハンドル) を返す「bound 必須の継ぎ目」としてモデル化し、クラッシュを再現しない。これは Rust の安全な継ぎ目では再現不能なクラッシュ経路を「バグ修正済み」特殊扱いとする枠組みに合致する。
- 記録: VV-225 STATUS が「バイナリ裏付け」節と「hold」節の2箇所でこの経路と前提 (kind なオブジェクトは bound を持つ) を明記しており、バグ級経路の記録として十分と判定する。
- 助言 (判定を変えない): 後継コード側の trait doc には multi_bound の必須前提が書かれていない。統合時に doc へ1行移すのが望ましい。

## テスト再実行の実測 (自分で実行、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 target、終了後削除済)

- 後継 (vv-225/crate): 18 passed / 0 failed — VV-225 の申告と一致
- mutantB (VV-225 の snapshot 差し戻し): 13 passed / 5 failed、失敗は kind_via_rtti_base_chain、not_kind_only_probes_kind_and_node、not_rotated_aabb_full_call_order、rotated_creates_obb_in_canon_order、recursion_visits_null_child_and_stops_at_first_true — 申告と一致、呼出列の差異は弁別可能
- mutantP (VV-225 の f32 形差し戻し): 18 passed / 0 failed — 精度差が観測不能であることの実測裏付けとして申告と一致
- 自作 mutant (ra-242/mutantRA: OBB 生成時の aabb 無効化を除去、スクラッチコピーのみ): 17 passed / 1 failed (rotated_creates_obb_in_canon_order — 余分な aabb_extents 書込みを検出) → 自作 mutant も弁別成立

## 記録訂正・補足 (VV-225 記録への)

- 誤りは見つからなかった。以下の2点は補足 (訂正ではない):
  1. 子数再読の正確な形: 初回判定はループ入口の cmp+jbe、2回目以降は再帰呼出の直後に movzwl で再読して inc 後の jb で判定する形。意味論は「毎反復再読」で VV-225 の記述どおり。
  2. 精度議論で 3π/2 項の格子 (2^-21、20/21 の跨ぎ) が VV-225 記録に明示されていなかったため、本記録の格子節に補った (閾値が両モデルとも f32 のため主張の結論は変わらない)。

- 台帳フリップなし。作業ファイル: ~/workspace/openfallout3/ra-242/ (canon.txt, disasm_full.txt, verify_consts.py, check_bss_init.py, lattice.py, lattice2.py, mutantRA/)
