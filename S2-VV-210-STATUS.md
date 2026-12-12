# S2-VV-210 STATUS — 修正レーン f3blk_004e0000_o2.cpp 2行 (RA-202 MISMATCH)

- 開始: 2026-12-08 16:28 JST。実装者 VV-210 ≠ 判定者 RA-202。台帳フリップなし、PC未接触、鍵素材未接触。作業は事前承認済み (2026-11-26)。
- バイナリ md5 自ら確認: cca1519163124089e768cfe336c416a5 (playercam-work/Fallout3.exe および work/p3/Fallout3.exe) — 指定値と一致。
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp — 004e5c20 は行44770-44781、004fe240 は行26264-26385 で本文確認。
- バイナリ裏付け (自ら objdump):
  - 004e5c20: 0x4e5c24-0x4e5c43 flds×4 と積和が x87 拡張精度のまま進み f32 丸めは末尾 fstps (0x4e5c43) の1回のみ。0x4e5c5c call 0xbff9a0 (fstl で倍精度格納し CRT sqrt を呼ぶラッパ — 0xbff9a3 fstl / 0xbff9a6 call を確認)、結果は 0x4e5c61 fstps で f32 化してから 0x4e5c65 再ロード、0x4e5c69 fld1 / 0x4e5c6b fdivp で逆数、0x4e5c71 fstps で格納。成分乗算は x,y,z,w の順で各 fmuls+fstps。
  - 004fe240: 0x4fe27a cmp [esi+0x180],0 / 0x4fe281 jne 0x4fe34f (mov eax,[esi+0x180] を返す)。生成経路も 0x4fe346/0x4fe34f で同じ m180 を返す。0x4fe31a push 0xdcf7e0。ファイルオフセット 0x9CE1E0 の実バイト = "PlaceableAutoWater\0" を自ら読み取り確認。
- 手法: 下書きツリー (reatk-b1-e0000 の math.rs、reatk-b1-e0000b の m08.rs と各テスト) は読み取りのみ。後継は ~/workspace/openfallout3/vv-210/crate に自前で書き起こし (単独クレート、workspace 依存なし)。
- 精度モデルの選択: f64 累積が全入力で拡張精度と一致する証明はできない (二乗和は指数差が大きい項を含み得て、f64 の 53 ビットでは落ちるビットが x87 の 64 ビットでは残り、最終 f32 丸め境界で効き得る。ランダム 30 万件の探索では差は出なかったが証明にはならない)。よって指示どおり仮数 64 ビットの x87 モデル (演算ごとに ties-to-even、格納点でのみ f32 化) を crate/src/x87.rs に実装した。逆数の除算は、仮数 64 ビット ≥ 2*24+2 のため二重丸めが結果を変えず、f32 除算と一致する。
- 修正内容:
  - 004e5c20 normalize_quat: len を拡張精度で累積し 1 回だけ f32 化 (quat_len_squared として公開)。inv は sqrt(len) を f64 で求めて f32 へ格納した値の逆数に変更。len != 0 判定と x,y,z,w 順の乗算は不変。
  - 004fe240 get_water: 戻り値を Option<トークン> に変更し、既存時は保持トークンそのものを無イベントで返し、生成時も生成トークンを返す。イベント "set_name" を "name:PlaceableAutoWater" に変更し名前を保持。
- テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み):
  - 修正形: 7 件全て合格 (t210 6 件 + xcheck 1 件=独立モデル生成の 200 ケース)。ログ: vv-210/test-fixed2.log。
  - mutant (後継クレート内で下書き形へ書き換え): t210 は 5 件失敗 / 1 件合格、xcheck も失敗。弁別した差異は subnormal len・len 1 ulp・sqrt 格納 1 ulp・既存時戻り値・名前保持の全て。ログ: vv-210/test-mutant.log / test-mutant-xcheck.log。
- hold: なし。
- 段階: [x] 基礎確認 [x] 精度モデル選択・弁別入力探索 [x] 実装 [x] テスト実測 [x] mutant 確認 [x] 最終報告
