# S2-VV-223 STATUS — f3blk_004e0000_o2.cpp 行 004efb30 (update_linked)
- 開始: 2026-12-08 16:44 JST / 担当: VV-223 (この1行のみ)
- バイナリ md5: cca1519163124089e768cfe336c416a5 (自分で確認、期待値一致)
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、namespace NativeLinkedGeometry、プリアンブル 42341-42473、本体 42475-42535 (Reference::FUN_004efb30)
- VV-189 主張: mismatch — FUN_0040cdd0/FUN_00412360/FUN_00412000/GetDimensions×2/FUN_004120f0/FUN_00412270 が primitive/bounds_present/portal 入力に snapshot 化
- 下書き実在確認: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m06.rs::update_linked (337行ファイル、75行目)
- バイナリ照合済 (0x4efb30 実体、objdump):
  - 冒頭 call 0x40cdd0、null→場面更新なしで return (je 4efda8)
  - baseForm 比較順: [0x1071650],[0x1071658],[0x1071654],[0x107164c] ポインタ等値
  - bounds: 50→call 0x412360、58→call 0x412000、null→場面更新へ
  - GetDimensions は inline (position 読替) で2回分の読込、SetExtents は extent.x=bounds+0x14 / .z=+0x18、続いて dirty byte +0xe4/+0xe5=1 を各 setter で設定 (MarkDirty)、SetOrigin は transform+0x8c から、SetRotation は rep movsl 9個 (transform+0x34→bounds+0x1c)
  - portal: call 0x4120f0、null→場面更新なしで return、geometry は +0xac
  - direct: call 0x412270、link null / link->target(+0xc) null → 場面更新へ
  - predicate: push 0x108ec68 (大域 Point、.data BSS 領域でファイル内初期値なし) で call 0x914730。意味論は同一ファイル群 f3blk_00600000_o2.cpp の定義 `x==p.x && y==p.y && z==p.z` (float 完全等値、x→y→z 短絡)
  - Type() は vtable+0x8c の仮想呼出、SetOrigin は vtable+0xb8 の仮想呼出、CreateAt は primitive vtable+0x14、結果を call 0x824c90 (link->FUN_00824c90) へ
  - eq&Type==1: position 格納+SetOrigin のみ (rotation なし)。eq&Type!=1: CreateAt(&current=自己位置の再読コピー)。ne&Type==1: CreateAt(&offset)。ne&Type!=1: position+SetOrigin+rotation (rep movsl 9, target+0x24)
  - 末尾: UpdateData 既定 (time=0.0 fldz、flag 5byte=0) で [0x116efb8] の call 0x8264c0
  - 正典本文とバイナリの食い違いなし
- 差異確定 (下書き vs 正典/バイナリ):
  1. FUN_0040cdd0 が primitive: Option 入力に snapshot 化 (冒頭呼出なし)
  2. FUN_00412360/FUN_00412000 の選択呼出が bounds_present: bool に snapshot 化 (baseForm 同一性による選択も enum に吸収)
  3. GetDimensions 呼出 2回→0回 (prim.position 直接読替;  extent は (2回目の .x, 1回目の .z) が正典)
  4. FUN_004120f0 が portal: Option<bool> に snapshot 化 (portal->geometry +0xac の辿りも入力側)
  5. FUN_00412270 呼出なし (link の有無が target: Option に吸収)
  6. link && link->target ガードが target Option 1段に圧縮
  7. FUN_00914730 述語が offset_eq: bool に snapshot 化 (sentinel 大域点との完全等値計算なし)
  8. Target::Type() 仮想呼出が type_: i32 フィールドに snapshot 化
  9. CreateAt (vtable+0x14) と FUN_00824c90 の呼出が "create_at" ログのみ (呼出 seam なし)
  10. Target::SetOrigin (vtable+0xb8 仮想呼出) が t.origin 直接代入に置換
  11. Bounds setter 群の MarkDirty (positionDirty/rotationDirty=true) が下書きに存在しない (bounds 状態自体なし)
  12. 場面更新 FUN_008264c0 は "scene_update" ログのみで、UpdateData 既定値 (time 0 / flags 0) の受け渡しなし
  - 上記以外 (分岐構造、setter 順序 extents→origin→rotation、早期 return の2箇所、rotation 複写の有無の非対称) は一致
- 後継: vv-223/crate (独立クレート vv223_linked、src/m06.rs が後継ファイル。他関数は下書きから無変更で転写、update_linked のみ修正)。下書きツリー無編集。
  - 修正内容: LinkedSeams を導入し get_primitive / get_bounds_a / get_bounds_b / get_dimensions / get_portal / get_direct_link / target_type / target_set_origin / create_at / attach_geometry / scene_update を正典位置・正典回数で呼ぶ。述語は sentinel 入力との point_equals (x→y→z 短絡の完全等値) として関数内で計算。BoundsState に setter + MarkDirty 意味論を実装。scene_update には LinkedUpdateData::default() (time 0 / flags 全0) を渡す。LinkedInput から primitive/bounds_present/portal/offset_eq/type_ の snapshot 入力を除去。
- テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済):
  - 修正形: tests/vv223_linked.rs 10件 全合格 (10 passed; 0 failed)
  - mutant A (GetDimensions を1回に削減し再利用): bounds_a テスト FAILED、他9件合格 → 弁別成功
  - mutant B (ポータル無しで return せず場面更新へ落とす): portal_missing テスト FAILED、他9件合格 → 弁別成功
  - mutant C (bounds getter A/B を入替): bounds_a / bounds_b 両テスト FAILED、他8件合格 → 弁別成功
  - mutant は vv-223/mutant-crate (スクラッチコピー) でのみ実施、成果物ツリー未適用
- hold: なし (全差異を seam 化で一致可能だった)。台帳フリップなし。PC 未接触。再照合は別 RA レーン担当。
- 段階: 完了
