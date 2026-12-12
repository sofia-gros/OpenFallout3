# S2-VV-225 STATUS — 行 004f01b0 (f3blk_004e0000_o2.cpp)

- 開始: 2026-12-08 16:46 JST / 完了: 2026-12-08 17:0x JST
- バイナリ md5 確認済: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/work/p3/Fallout3.exe)
- VV-189 判定: mismatch — (1) 呼出列の snapshot 化、(2) 角度演算の精度差 (double 定数 vs f32)
- 下書き所在: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m08.rs::fix_bounds (実在確認済、無編集)
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、プリアンブル+型定義 51179–51315 (137行)、関数本体 51316–51386 (71行)
- 後継: ~/workspace/openfallout3/vv-225/crate (src/m08.rs が後継ファイル。他関数は下書きのまま転写、担当行のみ修正)

## バイナリ裏付け (0x4f01b0 逆アセンブル、disasm.txt 保存)
- GetRTTI は vtable+0x08 の仮想呼出、一致対象 RTTI は 0x116d718、base は +0x04 を走査 (inline IsKindOf と一致)
- 角度ヘルパ呼出 0x822820、ecx = object+0x68 (回転行列)
- bound = [obj+0xac]、shape = [bound+0x0c]、null チェックなし (bound が null なら正典はクラッシュ = バグ級経路、後継では bound 必須の継ぎ目としてモデル化)
- キャストヘルパ 0xc0050a を target 0xf4bd54 / 0xf4bd74 で 2 回無条件呼出
- SetCenter は shape の vtable+0xb8、UpdateBound は vtable+0xbc、IsNode は vtable+0x0c
- 子数 word [obj+0xa8] をループ条件で毎回再読 (jbe = unsigned)
- 新 OBB: 0x48 バイト確保 (0x89eb90) → コンストラクタ 0xa9f4e0 → 軸は obj+0x68 から 9 dword コピー (obb+0x24) → 取付呼出 0x824c90。その前に aabb 局所変数を 0 にする
- 中心: 子が 1 つだけなら children[0] の +0x20 (ワールドバウンド) → その先頭 3 float、無ければ共有既定点 0x108edc8
- スケールは [obj+0x98]、extent への f32 乗算は x,y,z の順に格納

## 定数 (.rdata/.data ファイルオフセット + LE デコードで裏付け)
- 0xdce6c0 (file 0x9cd0c0): f64 1e-5 — rotated 判定と比較第1項の閾値 (fcomp QWORD)
- 0xdc0760 (file 0x9bf160): f64 6.2831854820251465 (fadd)
- 0xdce6b8 (file 0x9cd0b8): f64 1.5707963705062866 (fsub QWORD)
- 0xdce6b0 (file 0x9cd0b0): f64 4.71238899230957 (fsub QWORD)
- 0xdce6a8 (file 0x9cd0a8): f64 0.0001 (fcomp QWORD)
- 0xdbe0e0 (file 0x9bcae0): f32 9.999999747378752e-06 (fcomp DWORD — 第2項だけ単精度閾値)
- 演算形: 角度は fld f32 → fsub/fadd f64 定数 (x87 80bit) → fstp f32 で格納、fabs も fstp f32 経由

## 精度主張の判定 (VV-189 の主張 (2) について)
- 3 つの角度定数は f64 格納だが、その値は正確に f32 値と一致する (f64 == f32 からの昇格値、検証済)。
  よって加減算は「f32 値同士の正確な差/和を f32 へ丸める」ことと等しく、下書きの f32 演算と一致する。
- 閾値 1e-5 / 0.0001 は真に f64 だが、到達可能な差分は格子点に限られる:
  π/2 付近の差は 2^-23 の倍数 (83·2^-23=9.894e-6 < 両閾値 < 84·2^-23=1.00136e-5)、
  2π 付近の差は 2^-21 の倍数 (209·2^-21=9.9659e-5 < 両閾値 < 210·2^-21=1.00136e-4)、
  rotated 判定の |angle| も f32(1e-5) と 1e-5(f64) の間に f32 が存在しない。
  → どの f32 入力でも f32 形と f64 形の結果は変わらない (Python で対象近傍 ±200〜3000 ulp 走査 + 200 万件ランダム走査でも差分 0 件)。
- x87 80bit vs f64 近似: 上記の格子議論により、正確な差が f32 中点から 0 でない限り
  2^-50 以上離れており、f64 の丸め誤差 (半 ulp ≤ 2^-51) では中点を跨がない。
  中点ちょうどの場合は f64 でも正確に表せる。よって f64 経由で十分、64bit 仮数の真モデルは不要。
- それでも後継は正典形 (f64 定数・f64 比較・格納点で f32 化) で実装した (形の一致)。
  mutantP (f32 形へ差し戻し) は全 18 件合格 = 精度差が観測不能であることの実測裏付け。

## 差異 (確定)
1. snapshot 化 (VV-189 主張 (1)、裏付け済): 下書きは is_kind/angle/shape/extents/
   single_child_center/scale/is_node を入力として事前に読む。正典は各位置で呼ぶ。
   特に: 型判定 (仮想 GetRTTI + 連鎖走査)、角度ヘルパ、GetMultiBound/GetShape、
   キャスト 2 回、GetHalfExtents、中心決定 (個数==1 のときだけ GetAt→GetBoundCenter)、
   GetScale、IsNode はすべて正典位置の呼出。後継は BoundScene 継ぎ目で再現。
2. 子走査ループ: 正典は個数を毎反復読み直す。下書きは Vec の反復 (snapshot)。
   後継は while i < array_count(parent) の形に修正。
3. null 子: 正典は null 子でも再帰呼出する (入口で false)。下書きは flatten で読み飛ばす。
   後継は Option のまま再帰する。
4. 精度形 (主張 (2)): 観測不能と判定 (上記)。ただし後継は正典形に統一。
- その他の要素 (条件順序、入れ替え、OBB 生成時の aabb 無効化、中心→スケール→
  SetHalfExtents→UpdateBound の順序、found の意味論、早期 return true) は一致を確認。

## テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済)
- 修正形: cargo test 18 passed / 0 failed (tests/fix_bounds.rs)
- mutantB (snapshot 読み・cast_obb 短絡・個数キャッシュへ差し戻し): 13 passed / 5 failed
  (kind_via_rtti_base_chain, not_kind_only_probes_kind_and_node,
   not_rotated_aabb_full_call_order, rotated_creates_obb_in_canon_order,
   recursion_visits_null_child_and_stops_at_first_true) → 呼出列の差異は弁別可能
- mutantP (角度演算を下書き f32 形へ差し戻し): 18 passed / 0 failed
  → 精度差は観測不能 (格子証明と整合)

## hold
- なし。ただし bound が null の場合は正典自体がクラッシュする経路であり、
  後継では「kind なオブジェクトは bound を持つ」前提の継ぎ目とした (バグ級経路として記録)。
- 台帳フリップなし。再照合は RA レーン担当。
