# S2-INV-01 STATUS — 色調（緑→茶）の分離確認（読み取り専用診断）

- 対象ツリー: PC `A:\Project\openfo3-int6`, branch `port/int-20261205` @ `417d80b`（実測で一致確認）
- 枠組み: オーナー改訂 2026-12-07 16:50 / 16:52。(A) ビューア由来コードは最終形に一切残らない
  （完成 exe の本体処理が正、ビューア的機能は --debug として新規に付ける）。本調査の仕事は
  (A)/(B) 分離確認と、本体側が原典の緑色調を出せる構成かどうかの確認のみ。修正は行わない。
- 手法: 全てコード実測（file:line）。exe は起動していない。

## 結論（先に）

- 現在の画面の茶色は **(A) ビューア由来レンダリングコードがフレーム経路を占有している** ため。
  検証済み本体部品 `ImageSpaceManager` は実行ツリー内のどこからも呼ばれていない（単体テスト内のみ）。
- 本体側 (B) は、**検証済み ImageSpaceManager ＋ 完全なデータ入力（IMGS/IMAD/WTHR/CLMT/WRLD/CELL）**
  が揃っており、本体経路で駆動されれば原典の緑色調を出せる構成にある。
- ただし本体側に **欠けている部品が2つ** ある: ① Sky（天候選択・供給系）、
  ② IMGS レコード → ImageSpaceManager のパラメータブロックへの橋渡し。いずれも手順③④の確認項目。

---

## 1. (A)/(B) 分離表 — フレーム経路の全要素

凡例: (A) = ビューア由来（最終形で不使用） / (B) = 本体部品（検証済み・最終形に残る） /
(データ) = ゲームデータ入力部品（fo3_esm、(B) 側の入力として残る）

| # | 要素 | 実体 (file:line) | 区分 | 根拠 |
|---|------|------------------|------|------|
| 1 | フレームループ | `crates/fo3_viewer/src/app/handler.rs:56-58` RedrawRequested → `state.update()` → `state.render()` | (A) | fo3_viewer の winit ハンドラ |
| 2 | フレーム描画本体 | `crates/fo3_viewer/src/app/render.rs:10-314` `ViewerState::render` | (A) | ビューアのパス構成そのもの |
| 3 | HDR ポストチェーン | `crates/fo3_render/src/post.rs` `PostChain`（render.rs:24-36 で生成、:152-155 で composite） | (A) のロジック＋現代化層の基盤 | post.rs 冒頭コメント自体が「Phase 10c」ビューア期の実装と明記 |
| 4 | ImageSpace 評価（現行） | `crates/fo3_render/src/post.rs:72-176` `ImageSpaceState::{new,push_imad,update,evaluate}` | (A) | 正典 imagespacemanager.cpp の移植ではない（下記 #12 が本物）。露出目標は `post.rs:111` `(strength * 0.18).clamp(0.25, 2.5)` という近似（コメント自身が「輝度リードバックを行わないため近似」と認める） |
| 5 | 合成シェーダ | `post.rs:244-277` COMPOSITE_FS: 拡張 Reinhard（white）→ brightness → contrast → saturation → tint/fade mix → clamp | (A) | 正典の HDR エフェクト連鎖（canon `src/bsshader/imagespaceeffecthdr.cpp` 等）とは別物。ガンマはシェーダ内になく、サーフェス形式依存（init.rs:103-108 で sRGB 形式を選択） |
| 6 | IMGS 選択（現行） | セル XCIM のみ: `crates/fo3_viewer/src/loader/cell.rs:149-151`（ロードしたセル群のうち最初に XCIM を持つセルが勝つ）→ `app/init.rs:321-323, 373-377`（起動時 base 設定）→ `app/update.rs:228-232`（後続ロードで上書き、無い場合は据え置き＝クリアされない） | (A) の配線（入力データ自体は (データ)） | 天候経由の選択は存在しない（#13 参照）。屋外セルは通常 XCIM を持たないため、屋外では base が None のまま or 前セルの残留 → #4 の既定値（saturation/brightness/contrast 各 1.0、tint 0、bloom_scale 0.7: `post.rs:44-61`）で描かれる |
| 7 | IMAD 適用（現行） | `app/update.rs:722-746`: スクリプト VM の `active_imods` (EDID) → `imad_edid_map` → `image_space.push_imad` (:742) + `update(dt)` (:746) | (A) の配線（入力は (データ)） | 適用側 post.rs:152-154 の IAD スロット対応はコメント自認の「仮説」マッピング |
| 8 | ライティング／フォグ | `crates/fo3_render/src/lighting.rs` `LightingUniform::from_cell_lighting_with_focus` (:81-172)、フォグ適用は `crates/fo3_render/src/shader.wgsl:244-255` | (A) | lighting.rs ヘッダ (:1-8) の参照は OpenMW / Gamebryo 資料であり正典ファイル移植ではない。入力はセル XCLL（ambient/directional/fog: lighting.rs:89-128）。セル照明が無い場合は既定値 ambient 0.35 灰・dir 0.65 灰・dir方向 [0.5,0.5,0.8]（:50-60）。太陽方向の初期値も `app/init.rs:378` で `(0.5, 0.5, 0.8)` ハードコード |
| 9 | クリア色（背景） | `loader/cell.rs:595-618`: fog_color×0.25 / ambient×0.4、どちらも無ければ固定値 (0.12, 0.14, 0.18) | (A) | render.rs:68 でメイン・パスのクリアに使用 |
| 10 | 空・太陽・時刻 | **レンダ経路に存在しない** | (A) に欠落（= 本体部品の欠品 #A） | fo3_viewer 全体で weather/WTHR/weather_map への参照は 0 件。GameHour は AI 条件判定のみ（`ai.rs:41`） |
| 11 | シーン描画基盤 | `fo3_render` の scene/pipeline/shader.wgsl 等 wgpu 基盤 | 現代化層（基盤）＋その上の色ロジックは (A) | 描画基盤自体は現代化層として正典一致対象外。ただし #5/#8 の色計算ロジックは基盤ではなくビューア期の近似実装 |
| 12 | **検証済み ImageSpaceManager** | `crates/fo3_render/src/image_space_manager.rs`（1839 行）= 正典 `src/bsshader/imagespacemanager.cpp` の移植 | **(B)** | 台帳 ELEMENT-COMPLETE（AUDIT-STATUS.md:1107）。独立再照合 PASS（S2-V-IMAGESPACE-STATUS.md: 全50行＋compiled-in defaults データ行）。天候チャネルも内蔵: `apply_tint_color_param_modifier_weather` (:1085)、`apply_fade_color_param_modifier_weather` (:1111)、`add_weather_blur_radius` (:1127)、`blend_weather_into_parameters` (:1297)、`load_base_parameter_block` (:983-999)、`compiled_in_defaults` (:113, :154) |
| 13 | IMGS レコード | `crates/fo3_esm/src/records/image_space.rs:57-136` ImgsRecord（DNAM 33 float 全量＋アクセサ、tint は fields 29-32）; 読込 `reader.rs:1039` read_image_space_maps、`master.rs:249` imgs_map | (データ) (B) | 欠落なし |
| 14 | IMAD レコード | `records/image_space.rs:190-` ImadRecord; `master.rs` imad_map / imad_edid_map | (データ) (B) | 欠落なし |
| 15 | WTHR レコード | `records/weather.rs:166-191` WthrRecord: 時刻帯別 IMGS 参照 `image_spaces: [Option<FormId>; 4]` (:172、パース :267-270)、カテゴリ×時刻帯の色表 (:182)、フォグ (:184)、雲色 (:180); `master.rs:162` weather_map | (データ) (B) | パースは完全。**ただし weather_map の消費者は fo3_esm のテスト以外に存在しない**（全クレート検索で実測） |
| 16 | CLMT レコード | `records/climate.rs:35-60` ClmtRecord（WLST 天候リスト、TNAM 日出/日没位相）; `master.rs:164` climate_map | (データ) (B) | パースは完全。**climate_map の消費者も fo3_esm 外に存在しない**（実測） |
| 17 | WRLD レコード | `records/wrld.rs:20` climate 参照 | (データ) (B) | WRLD→CLMT の参照は保持されている |
| 18 | CELL XCIM | `records/cell.rs:127, 269-272` | (データ) (B) | 室内系の入力として正典通り存在 |

### (A) 側が茶色になる実測上の理由（記録のみ、修正対象ではない）

- 屋外では #6 により IMGS が事実上入らず、#4/#5 の中立既定値（彩度 1.0 等）で合成される。
  参考: 正典 compiled-in defaults では彩度・明度の既定は 1.5（S2-V-IMAGESPACE-STATUS.md の
  defaults データ行照合: first[11]=[12]=1.5）であり、現行 (A) の 1.0 とは別物。
- 屋外の ambient/指向光/フォグは正典では Sky/天候由来だが、現行は #8 のセル XCLL か
  灰色既定値で代用され、#9 のクリア色も fog 色を 0.25 倍に暗くしたもの。
- すなわち「緑色調を決める入力（天候 IMGS の tint/彩度、天候色表、天候フォグ）が
  画面に一度も届いていない」ことが実測で確定した。オーナー仮説（ビューア期の色処理が
  本来のゲームデータ駆動 ImageSpace の代わりに接続されている）は **正しい**。

---

## 2. 本体側 (B) の色調結論

**結論: 本体側は、原典の緑色調を出せる構成にある。不足は「部品の欠品2件」と「未配線」だけであり、
検証済み部品とデータ入力そのものに、本調査の範囲で欠陥は見つからなかった。**

根拠の連鎖:

1. 正典の色調決定連鎖は: Sky が現在天候（WRLD の climate → CLMT の WLST → WTHR）を選び・遷移
   ブレンドし（canon `src/fallout_shared/sky/sky.cpp:63-66, 104-107` の current/previous/queued/
   override/region weather と m_fWeatherBlend）、天候の IMGS を ImageSpaceModifierInstance として
   ImageSpaceManager の **天候チャネル** に流す（sky.cpp:2512-2707）。FO3 の緑色調はこの連鎖で
   届くゲームデータ値（WTHR の時刻帯別 IMGS の DNAM tint/彩度、天候色表、天候フォグ）にある。
2. その受け手である ImageSpaceManager 移植 (#12) は検証済みで、天候チャネル関数群
   （weather tint/fade/blur、weather blend、finalize）まで正典通りに揃っている。
3. 入力データ (#13-#18) は全てパース済みで MasterContext に載っている
   （imgs_map / imad_map / weather_map / climate_map）。
4. したがって、本体経路（Sky 相当 → 天候 IMGS → ImageSpaceManager → ポスト基盤）が組まれれば、
   緑色調はデータ通りに再現される見込みが立つ。現在それを遮っているのは (A) 層の占有と、
   下記欠品2件のみ。

### 未配線の実測（(B) 部品が画面に届いていない証拠）

- `ImageSpaceManager` の生成は `image_space_manager.rs` 自身の単体テスト内
  （:1698, :1714, :1731, :1741, :1764, :1776）だけ。全クレート検索で実運用の呼び出しは 0 件。
- `current_parameter_source` / `previous_parameter_source`（base ブロックの供給口、
  image_space_manager.rs:843-844）を設定するコードはツリー内のどこにもない。
  = ImgsRecord → ModifierParameterData への変換部品自体が存在しない。

---

## 3. 欠品・確認項目（手順③④向け）

| # | 欠品／確認項目 | 内容 | 属する正典ファイル |
|---|---------------|------|-------------------|
| A | **Sky 系（天候選択・供給）の本体部品が無い** | 現在天候の選択（WRLD climate → CLMT WLST 確率 → WTHR）、天候遷移ブレンド、時刻帯位相、天候 IMGS の modifier 供給、天候色/フォグ/太陽の供給が、実行ツリーの全クレートに存在しない（fo3_viewer に weather 参照 0 件、他クレートにも Sky 相当なし）。台帳側も sky.cpp は checklist 1 行のみ（G057、AUDIT-STATUS.md:715, 1704）で、60 件の @fnv 本体が未索引という照合債務が記録済み。下書き側にあった SkyState / WthrRecord::color 等は正典対応物でないと判定済み（同 G057）。→ 手順③で本体部品として新規に検証・実装する対象 | `src/fallout_shared/sky/sky.cpp`（3615 行） |
| B | **IMGS → ImageSpaceManager base ブロックの橋渡しが無い** | 選択された IMGS の DNAM（33 float）を ModifierParameterData 化し `current_parameter_source` / `previous_parameter_source` に供給する変換が無い。これが無いと検証済み Manager は compiled-in defaults でしか動けない | `src/bsshader/imagespacemanager.cpp` のパラメータソース取扱い＋その呼び出し側（canon `src/fallout/misc/main.cpp` が ImageSpaceManager を参照） |
| C | **ImageSpaceManager のフレーム経路への配線**（手順③の配線項目） | 毎フレーム load_base → modifier 蓄積 → weather blend → finalize を回し、その出力（blended_parameter_data）をポスト基盤へ渡す配線が無い。現行 (A) の post.rs evaluate/composite はこの配線の代用品であり最終形では使わない | `src/bsshader/imagespacemanager.cpp`（毎フレーム呼ばれること自体は確認済み・照合対象外） |
| D | **正典 HDR エフェクト連鎖と基盤の対応確認**（手順④の差分検証項目） | 現代化層の wgpu ポスト基盤が消費すべき色計算は、正典では imagespaceeffect 群（HDR/bloom/blur 等）。現行 COMPOSITE_FS（拡張 Reinhard 等）は (A) の近似であり、正典連鎖との対応付けは未実施。手順④で「Manager の出力値 → 画面」の差分検証項目として立てること | `src/bsshader/imagespaceeffecthdr.cpp`、`imagespaceeffectbloom.cpp`、`imagespaceeffectblur.cpp` 他 imagespaceeffect*.cpp |
| E | **屋外ライティングの供給源**（欠品 A の一部として確認） | 正典の屋外 ambient/指向光/フォグは Sky/天候由来。現行 (A) はセル XCLL と灰色既定値で代用している。本体側では欠品 A が供給する。天候フォグは WthrRecord.fog（パース済み）が入力になる | `src/fallout_shared/sky/sky.cpp` ＋ `src/bsshader/skyshader.cpp`（台帳 ELEMENT-COMPLETE、AUDIT-STATUS.md:1126） |

---

## 付記

- 本調査は読み取り専用。コード変更・ビルド・exe 起動は一切行っていない。
- (A) 側の色処理を直す検討は、オーナー方針（ビューア由来コードは最終形で不使用）により行わない。
  茶色の原因記録は「(A) 層の占有＋天候入力の未達」で完結する。
- 本書の (B) 判定は「部品と入力の存在・検証状態」の確認であり、実機での色一致の証明ではない。
  色一致の証明は欠品 A/B 解消後の手順④（原典との一括差分検証）に属する。
