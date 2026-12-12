# S2-RA-227-STATUS — 独立再照合 RA-227

- 対象: f3blk_004e0000_o2.cpp 行 004efb30 (update_linked)、VV-223 修正形 (~/workspace/openfallout3/vv-223/crate) の再照合
- 判定者≠実装者: VV-189/VV-192/VV-223 の記録は主張として扱い、正典とバイナリで自己裏付けした
- バイナリ md5: cca1519163124089e768cfe336c416a5 (自分で md5sum 確認、期待値一致)
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、プリアンブル 42341–42473、本体 42475–42535 を自分で切り出して読了
- バイナリ実体: objdump 0x4efb30–0x4efdae、述語 0x914730–0x91476c を自分で逆アセンブル確認

## 判定: PASS

## 要素トレース (正典 vs バイナリ vs 最終形)

- 冒頭: extra.FUN_0040cdd0 (this+0x40 を ecx に call 0x40cdd0 @4efb3d)、null→je 4efda8 で場面更新なし return。最終形 get_primitive seam・None で即 return、一致。
- baseForm 比較順 (バイナリ): DAT_01071650 → DAT_01071658 → DAT_01071654 → DAT_0107164c のポインタ等値 (cmp/je・jne のみ)。最終形は kind enum で呼出側が同定し、分岐内 getter 選択は A/B seam で再現。一致。
- bounds 選択: 50→call 0x412360 (FUN_00412360)、58→再確認後 call 0x412000 (FUN_00412000)、bounds null→場面更新へ。最終形 get_bounds_a/get_bounds_b を kind で選択、一致。
- GetDimensions: 正典は inline (position 読替) で2回。バイナリは primitive position (+0x18/+0x1c/+0x20) を2つの別スタック Point に複写し、extent.x (bounds+0x14) = 2回目の .x、extent.z (bounds+0x18) = 1回目の .z を自分で確認。最終形は get_dimensions を2回呼び (x_dimensions.0, z_dimensions.2) で SetExtents、一致。
- setter 順序と MarkDirty: バイナリは SetExtents→SetOrigin→SetRotation の各後に dirty byte bounds+0xe4=1, +0xe5=1 の両方を書く (4efd26/2c, 4efd50/56, 4efd6c/72)。SetOrigin は transform+0x8c から bounds+0x08 へ、SetRotation は rep movsl 9個 (transform+0x34→bounds+0x1c)。最終形 BoundsState の各 setter が mark_dirty で両フラグを立てる、一致。
- portal: call 0x4120f0、null→je 4efda7 で場面更新なし return、link = portal+0xac。direct: call 0x412270。link null / link->target (+0xc) null→場面更新へ。最終形 get_portal (None=即 return / Some(bool)=link 有無)、get_direct_link + target Option の2段ガード、一致。
- 述語 FUN_00914730: バイナリ 0x914730 は flds/fucompp で x→y→z の順に float 等値を短絡判定 (不一致で即 0、NaN は unordered で jp→0)。正典他ファイル定義 `x==p.x && y==p.y && z==p.z` とも一致。最終形 point_equals は x→y→z 短絡の完全等値で、Rust の f32 == は NaN・±0 の扱いも fucompp 等値と一致。一致。
- Type()/SetOrigin()/CreateAt: バイナリは Type = target vtable+0x8c、SetOrigin = vtable+0xb8、CreateAt = primitive vtable+0x14 (結果を ecx=link で call 0x824c90 へ)。最終形は target_type / target_set_origin / create_at / attach_geometry の各 seam を正典位置で各1回呼ぶ、一致。
- 分岐4象限: eq&Type==1 = target.position 格納+SetOrigin のみ (rotation なし)、eq&Type!=1 = CreateAt(&current=自己位置の再読コピー)、ne&Type==1 = CreateAt(&offset)、ne&Type!=1 = position+SetOrigin+rotation (rep movsl 9、target+0x24)。バイナリ・最終形とも一致 (rotation 複写の非対称を含む)。
- 末尾場面更新: バイナリは UpdateData を fldz で time=0、flag 5byte を全て 0 で構築し [0x116efb8] を ecx に call 0x8264c0。最終形は LinkedUpdateData::default() (time 0.0 / flags [0;5]) を scene_update seam へ渡す、一致。
- 早期 return は2箇所 (primitive 無し、portal 無し) のみで、どちらも場面更新を呼ばない。その他の全経路は場面更新へ落ちる。一致。

## 差異12件の確認 (VV-223 主張の裏付け)

12件すべて、正典本文とバイナリ実体の両方で裏付けられた (旧下書きの snapshot 化・呼出欠落・MarkDirty 欠落・UpdateData 受け渡し欠落)。最終形では12件すべてが解消されていることを要素単位で確認した。VV-223 の差異主張・修正主張は正確。

## sentinel 扱いの妥当性

- DAT_0108ec68 (0x108ec68) は PE のどのセクションにも属さない (.data 終端 0x106c800 と .tls 開始 0x117c000 の間の未初期化領域 = BSS)。ファイル内に初期値を持たないことを自分で確認した。
- バイナリの比較は push $0x108ec68 で大域アドレスを渡し、格納値との float 完全等値 (0x914730) を取る。値を固定せず sentinel 入力として扱う判断は妥当。

## 符号性

- 0x4efb30 本体と述語 0x914730 の双方に順序比較 (jg/ja/jl/jb 等) は存在しない。全て等値比較 (ポインタ cmp+je/jne、Type の cmp $1+je/jne、float は fucompp)。正典宣言も baseForm は Form* ポインタ、Type() は int だが ==1 の等値のみ。符号性による分岐差は生じ得ない。

## 訂正 (判定とは別)

- VV-223 記録の「DAT_0108ec68 は .data BSS 領域」は不正確。正確には .data セクション外 (.data 終端と .tls の間の、セクションヘッダに属さない未初期化領域) にある。「ファイル内初期値なし」という結論自体は正しい。

## 正典とバイナリの食い違い

なし (VV-223 の主張どおり、自分でも確認)。

## テスト再実行 (自分の実測)

- 修正形 (ra-227/scratch/final にコピー、flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR): **10 passed / 0 failed** (tests/vv223_linked.rs 10件、lib unit 0件、doc 0件)。VV-223 主張と一致。
- 独自 mutant (スクラッチ側コピーのみ、全て弁別成功):
  - mut1 extent 入替 (1回目.x, 2回目.z): bounds_a FAILED (9 passed / 1 failed)
  - mut2 述語から z 比較を除去: direct_unequal_offset_other_type FAILED (9 passed / 1 failed)
  - mut3 MarkDirty を position のみ化: bounds_a FAILED (9 passed / 1 failed)
- target ディレクトリは全て削除済み。判定根拠はテスト全緑ではなく上記要素トレースに置く。

- 台帳フリップなし。PC 未接触。鍵素材未接触。
- 段階: 完了 (PASS)
