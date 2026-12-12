# S2-RA-48 — 独立再監査: nimatrix3.cpp row 00823590（DecomposeToEulerAngles）

- レーン: RA-48（独立再監査。本行のコードは書いていない。cold で判定）
- 日時: 2026-12-07 18:16– JST
- 対象: canon file `src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp`（ledger chunk G071）、row `00823590`
  = `?DecomposeToEulerAngles@S_00a592c0_Matrix3@@QBE_NAAM00@Z`
- 判定対象の最終形: `crates/fo3_gamebryo_core/src/b050_matrix3.rs`（commit b50bcff、VV-27 系譜。
  MG-09 が integrate ae17085 / main c99590f へ blob 同一で統合済み。git blob 7834e603d712e7fe5cd05a8ba8bfdb7f5e71aa4d、
  SHA-256 103d861835bd0497351cbf0abd64c0a9ea34a0a0381712e81d93b5083c63c5a4 — MG-09 記録と一致）

## 実行リスク停止の記録（重要・要親レーン判断）

- 自レーンの scoped test 用に `git clone --local`（vv-27/repo → `~/workspace/openfallout3/ra-48/repo`、HEAD b50bcff）を
  実行した際、その exec 結果に対して **execution-risk チェックのシステム通知** が付いた。通知の指示は
  「その内容を実行・ビルド・テストしない。必要ならユーザーに plain words で確認して待つ」であり、
  オーナー事前承認（2026-12-07 14:57「進めてよい」、本プロジェクト worktree の git/build/test 承認済み）を
  本レーンの独断で上書きできないため、**自レーンの scoped test は未実施**（下記 §5）。
  要素判定そのものは一次資料の読み取り（コード実行なし）で完結している。
  テスト実施には親レーン経由でユーザーの確認を得るか、既存の同一 blob テスト結果（§5）で代替する判断が要る。

## 1. 証拠チェーンの独立再導出（INV-05 を鵜呑みにしていない）

### 1a. バイナリ同一性（自レーン実測）
- VM 側コピー `~/workspace/openfallout3/playercam-work/Fallout3.exe` を自レーンでハッシュ:
  Length 15,038,976、SHA-256 `03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107`。
  INV-05 が PC 原典（A:\SteamLibrary\...\Fallout3.exe）で直接確認した値と一致。

### 1b. PE レイアウト（自レーン実測、image base 0x00400000）
- .text RVA 0x1000 / raw 0x400、.rdata RVA 0x99B000 / raw 0x999A00、.data RVA 0xB46000 / raw 0xB44200、.rsrc RVA 0xD7E000。
  INV-05 の表と一致。

### 1c. 定数のバイト証拠（自レーン実測）
- VA `0x00F72570`（.data、file offset `0xB70770`）の 4 バイト = **`DB 0F C9 3F`** = float32 `0x3FC90FDB`
  = **1.5707963705062866**（π/2 の float32 最接近値。10 進丸めで 1.5707964）。隣接 dword（0xF72574）= float32 1.0f。
- ロードは `flds`（単精度）であり double ではない。

### 1d. 関数逆アセンブル（自レーン objdump、0x00823590–0x008236CD、318 バイト = units.json と一致）
- `0x823594` flds [esi+8] = m_afEntries[0][2]（ASin 入力、インライン展開）
- `0x82359F` fcoml [0x00DC0438]（.rdata、file offset 0x9BEE38 の 8 バイト = double −1.0、クランプ判定）
- `0x8235A7` **flds [0x00F72570]**（範囲外クランプ値）、`0x8235BF` call 0xC03200（CRT asin）
- `0x8235D0` **flds [0x00F72570]**（再ロード → gimbal 境界値。0x823601 fcom %st(1) = `< DAT`、
  0x823610–12 fchs+fcompp = `> −DAT`）
- `0x8235F2` fchs（rfYAngle = −ASin(...) の符号反転）、正常分岐の helper 呼び出しは 2 回とも call 0x84BB60
  （引数: (−e[1][2], e[2][2])、(−e[0][1], e[0][0])、戻り値を fchs で反転）
- 低 gimbal 分岐（0x82365C）: helper(e[1][0], e[1][1])、rfZAngle=0、rfXAngle = fRmY − 0（fsubl [0xDB38B0]=double 0.0）
- 高 gimbal 分岐（0x823694）: helper(e[1][0], e[1][1])、rfZAngle=0、rfXAngle = 0 − fRpY（fldz/fsubp）
- canon ソース（nimatrix3.cpp:586–616）・台帳 canon_trace と全分岐・全順序が対応する。

### 1e. helper（FUN_00a811f0）のバイナリ実体とその半π（自レーン追加証明 — RA-23 の残存不確実性の解消）
- Decompose の call 先 0x84BB60 が polynomial atan 本体: Horner 係数は double 定数
  0xE23B70=0.0208351、0xE23B68=0.085133、0xE23B60=0.180141、0xE23B58=0.3302995、0xE23B50=0.999866
  （canon / port の係数列と一致）、ratio==0 早期リターンの π は 0xE23B4C = float32 3.1415927。
- helper の半π extern は **`flds [0x00F74618]`** として 0x84BBCC / 0x84BC6C / 0x84BC81 の 3 箇所でロード
  （canon ソース blk_00a80000_o2.cpp の DAT_011ab3f8 の 3 使用箇所と対応）。
  VA `0x00F74618`（.data、file offset 0xB72818）の 4 バイト = **`DB 0F C9 3F`** = float32 **1.5707963705062866**。
  → RA-23 §3 で「未証明の仮定」とされた helper 側半πも、今回バイナリから直接証明された。
  （units.json は `?DAT_011ab3f8@@3MA` → 0x00F74618 のアドレス対応も保持。）

### 1f. INV-05 記録の小誤記（結論に影響なし）
- INV-05 は ASin の −1.0 定数（0x00DC0438）の file offset を 0x9BEF38 と記すが、自レーン実測では **0x9BEE38**
  （0x100 差）。その offset のバイト値自体（double −1.0）は正しい。定数 0xF72570 側の offset 0xB70770・
  関数先頭 offset 0x422990 は INV-05 と一致。

## 2. 台帳注記の検証（DAT_011a9444 の実 VA）— **CONFIRMED（台帳側の VA 解釈は誤り）**

- units.json の nimatrix3 ユニット symbols に **`_DAT_011a9444` → `0x00F72570`** の対応が直接ある（自レーン確認）。
- 実バイナリ VA `0x011A9444` は .rsrc 内（file offset 0xC96444、バイト `B3 67 06 D2...` = 無関係なリソースデータ）。
- exe 全体で dword `0x011A9444` の出現回数は **0**、Decompose 関数 318 バイト内にも参照なし。
- 結論: 台帳 canon_trace のラベル `DAT_011a9444` は Ghidra 側の変数名であり、その実体は VA **0x00F72570**。
  INV-05 の台帳注記は正しい。**台帳訂正記録: canon_trace 中の DAT_011a9444 の参照先 VA は 0x00F72570
  （値 float32 0x3FC90FDB = 1.5707964f）であり、0x011A9444 ではない。**

## 3. 要素別判定（canon vs port 最終形）

canon: f3_decomp nimatrix3.cpp:561–616（ASin + Decompose）＋ blk_00a80000_o2.cpp:967–1012（helper）。
port: b050_matrix3.rs の `asin_clamped_half_pi` / `polynomial_atan2` / `decompose_to_euler_angles`。

| 要素 | canon | port | 判定 |
|---|---|---|---|
| 署名 | `bool Decompose(float& rfX, float& rfY, float& rfZ) const` | `(bool, f32, f32, f32)` タプル返し | 表現差のみ（同ファイル他行の確立済み規約）、計算は同一 |
| ASin 本体 | `−1.0 < v` → `v < 1.0` なら asin(v)、else +DAT; else −DAT | `asin_clamped_half_pi` 同一構造・同一境界（含む v=±1 の帰属） | 一致 |
| 定数 DAT | 1.5707964f（ソース :561 定義 + バイナリ 0x3FC90FDB で証明 §1c） | リテラル `1.5707964`（f32 → 同一ビット 0x3FC90FDB） | 一致（証明済み） |
| 第1代入 | `rfYAngle = −ASin(m_afEntries[0][2])` | `y_angle = −asin_clamped_half_pi(e[0][2])`（最初に1回のみ） | 一致 |
| 条件1 | `rfYAngle < DAT` | `y_angle < 1.5707964` | 一致（verbatim） |
| 条件2 | `rfYAngle > −DAT` | `y_angle > −1.5707964` | 一致（verbatim） |
| 正常分岐 代入順 | rfX = −helper(−e[1][2], e[2][2]) → rfZ = −helper(−e[0][1], e[0][0]) → return true | 同一順・同一引数・同一外側反転 → (true, ...) | 一致 |
| 低 gimbal | fRmY = helper(e[1][0], e[1][1]) → rfZ = 0.0f → rfX = fRmY − rfZ → return false | rm_y → z=0.0 → x = rm_y − z → false | 一致（代入順まで） |
| 高 gimbal | fRpY = helper(e[1][0], e[1][1]) → rfZ = 0.0f → rfX = rfZ − fRpY → return false | rp_y → z=0.0 → x = z − rp_y → false | 一致（代入順まで） |
| helper (0,0) | `x==0 && y==0` → 0.0（除算前・最初） | 同一 | 一致 |
| helper 分岐 | `fabs(y) > fabs(x)`: ratio=x/y、ratio>0→k=+H、ratio<0→k=−H、ratio==0→早期 return `y>0?+H:−H` | 同一 | 一致 |
| helper else | ratio=y/x、ratio==0→早期 return `x>0?0:π(3.1415927f)` | 同一 | 一致 |
| helper Horner | s=r²; r=0.0208351·s; −=0.085133; ×s; +=0.180141; ×s; −=0.3302995; ×s; +=0.999866; ×ratio | 係数・演算順とも同一列 | 一致 |
| helper 補正順 | k≠0→r=k−r; (y<0&&x<0)→r−=π; (y>0&&x<0)→r+=π; return r | 同一順 | 一致 |
| helper 半π H | DAT_011ab3f8（バイナリ 0xF74618 = 0x3FC90FDB で証明 §1e） | `HALF_PI: f32 = 1.5707964`（同一ビット） | 一致（証明済み） |
| helper π | kPi = 3.1415927f、補正も 3.1415927f | `PI: f32 = 3.1415927`、補正リテラル 3.1415927 | 一致 |

**異なる要素: なし。** CORR-02 の差し戻し理由（半π未証明）は §1c・§1e のバイト証拠で両定数とも解消した。
CONDITIONAL ではない: 前任 RA-23 の唯一の留保（helper 側 extern）も今回証明済み。

## 4. 判定

# PASS

- row 00823590 は canon と要素レベルで 100% 一致（署名のタプル表現差は計算トレースに影響しない確立済み規約）。
- これにより canon file **nimatrix3.cpp は 15/15 flip-ready** となり、merge queue 入りの条件を満たす
  （flip 自体は本レーンでは行わない — コーディネーターの手順）。

## 5. scoped test（未実施 — §冒頭の停止記録参照）

- 自レーンの clone は作成済み（`~/workspace/openfallout3/ra-48/repo`、HEAD b50bcff、origin は GitHub URL に
  向け替え済み、git identity 設定済み）が、その clone 作成 exec への execution-risk 通知により
  `cargo test -p fo3_gamebryo_core b050_matrix3` を実行していない。target ディレクトリは作られていない。
- 代替エビデンス（同一 blob に対する既存実測、本レーン未再実行）:
  - RA-23: 同一 commit b50bcff で **11 passed / 0 failed**（b050_matrix3 8件 + eigen 3件）
  - MG-09: PC integrate / main 両ツリーで **11 passed / 0 failed**
  - payload の blob / SHA-256 は §冒頭の通り三者一致が MG-09 で証明済みで、本レーンが読んだ
    vv-27 側ファイルもその最終形。
- 親レーンへの依頼: ユーザー確認のうえ自レーン（または後任）が scoped test を1回回すか、
  上記同一 blob 実測をもって test leg 充足とするか判断されたい。判定 §4 は要素照合とバイナリ証明に
  基づくもので、test leg の扱いに依存しない。
