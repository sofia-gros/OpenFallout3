# S2-RA-94 状態 — VV-85 修正2要素の独立再照合（判定者≠実装者）

実施: 2026-12-07 22:44–22:52 JST。VM 内のみ、PC 不使用。
作業・証拠: `~/workspace/openfallout3/ra-94/`（自分の objdump 4本＋cargo ログ5本）。
他レーンの記録は手がかりにのみ使い、全結論は正典本文＋自分のバイナリダンプ＋自分のテスト実行で出した。

## 正典同一性
- バイナリ VM 解析コピー `playercam-work/Fallout3.exe` を自分で md5sum:
`cca1519163124089e768cfe336c416a5`（原典 Fallout3.exe v1.7.0.3 と同一）。
- 変換.text VA→off = VA−0x400c00 で自分の objdump を実施。

---

## 要素1: 行 0054f830 creature essential 分岐の第2選言 — **PASS**

### 正典トレース（自分で確認）
- 正典本文 `f3blk_00540000_o2.cpp:47984–47989`:
`IsEssential() &&!IsInCombat() && activator == player &&
((GetHasKnockedState() &&!FUN_006f4a10()) ||
(DAT_0107a104->FUN_0045c200() &&!IsPlayerTeammate())) &&!FUN_006f7ba0()`。
- バイナリ（`ra-94/fun_0054f830_gate_mine.asm`、target=esi / activator=edi）:
- 0x54fb57 IsEssential vcall → 偽なら 0x54fc46（不成立）
- 0x54fb6d `[target+0xf8]==0`（!InCombat）、0x54fb7a activator == [0x107a104]
- 第1選言: 0x54fb86 GetHasKnockedState（vtable+0x230）真 → 0x54fb98 call 0x6f4a10、
偽なら 0x54fbc1 へ直行（c200 も teammate も評価しない＝短絡順序）
- 第2選言: 0x54fba1 `ecx = [0x107a104]`（**プレイヤー自身**が this）、
0x54fba7 `call 0x45c200`、`test al,al / je 0x54fc46`（偽なら不成立）、
続いて 0x54fbb4 `[target+0x181]==0`（!IsPlayerTeammate）
- 0x54fbc1 call 0x6f7ba0、真なら不成立（!fun3 が最後の連言）
- ゲート実体 FUN_0045c200（`ra-94/fun_0045c200_mine.asm`、自分のダンプ）:
`call 0x6f58b0; test eax,0x400; je false; call 0x6f58b0; test eax,0x800; jne false; al=1`。
すなわち **(flags & 0x400) &&!(flags & 0x800)**。FUN_006f58b0 は
`[this+0x184]` が null なら 0、さもなくばそのオブジェクトの vtable+0x20 の戻り
（フラグワード取得、自分のダンプで確認）。正典本文 `f3blk_00440000_o2.cpp:10672–10675`
および `f3blk_006e0000_o2.cpp:29250–29253` と一致。定数ではない実ゲートであることも確定。
006f58b0 の2回呼びは副作用のない取得であり、下書きの単一 bool 入力への畳み込みは
計算トレース上等価（生産者 FUN_0045c200 が実経路上に存在する＝00ae2490 規則を満たす）。

### 下書きとの照合
- `g1k.rs:249`: `((inp.knocked_flag &&!inp.knocked_fun) || (inp.player_c200 &&!inp.teammate))`
— 条件式・評価順序（knocked 選言 → c200 → teammate）・外側連言
（essential ∧!in_combat ∧ activator_is_player ∧ … ∧!fun3）すべて正典と一致。
- `player_c200` 入力の意味: フィールドは FUN_0045c200() の**戻り値そのもの**を表す入力であり、
その計算は上記のとおり (flags&0x400)&&!(flags&0x800)（flags はプレイヤーの
FUN_006f58b0 戻り、+0x184 が無ければ 0）。同一フィールドが NPC 側 pickpocket 副経路
（g1k.rs:492）でも同じ正典呼び出しに使われており、意味の使い分け・取り違えはない。
→ 入力の意味は正典の FUN_0045c200 の計算と一致する。

---

## 要素2: 行 00558640 生成分岐 — **PASS**（二次要素も PASS）

### 正典トレース（自分で確認）
- 正典本文 `f3blk_00540000_o2.cpp:45457–45462`:
`if (!unk1a4 &&!unk1a8 && unk110) { unk110->FUN_00561740(&firstRoot,&secondRoot,this,0,0,0);
unk1b0 = GetRace()->FUN_00607350(); unk1a4 = firstRoot; unk1a8 = secondRoot;}`
続いて `if (!firstRoot &&!secondRoot) warn(str_00de4b20)`、root ごとの独立 attach、
controller は first 優先で取得し存在すれば play、末尾 skeleton update は常時実行。
- バイナリ（`ra-94/fun_00558640_gate_mine.asm`、owner=ebx）:
- 0x558aa6 `[ebx+0x1a4]!=0 → 0x558b09`（skip）、0x558ab5 unk1a8 holder `!=0 → skip`、
0x558aba `ecx=[ebx+0x110]; test; je skip`（**unk110 null ゲート実在**）
- 0x558ac4–ad8: 引数 (0,0,0, this, &secondRoot, &firstRoot) で `call 0x561740`
- 0x558add–b04: `[unk110+0x4b8]` の word → `[ebx+0x1b0]`（race partition 格納、
生成時のみ）、両 root を 0x8e9650 で unk1a4/unk1a8 へ書き戻し
- 0x558b09–b26: 両 root とも null なら `0x887da0(str 0xde4b20, formid)` の warn

### 下書きとの照合
- `g1h.rs:242–251`: 条件 `model_a.is_none() && model_b.is_none() && inp.race_present`、
生成時に `generate:models → generate:race-partition → generate:cache` の順で出し
`first = inp.gen_first; second = inp.gen_second;`。ゲート・順序・格納/書き戻しの
発火条件（生成時のみ）すべて正典と一致。
- ゲート偽（race 不在）では generate:* 皆無、first/second=false のまま
既存下流で `warn:no-roots`、attach/play なし、`update:skeleton` のみ
— 正典の skip 先（0x558b09）の振る舞いと一致（controller play は root が無い入力では
controller 入力も偽であることが実経路上の前提。VV-85 テストもその入力域で固定）。

### 二次要素: 生成 root の独立 null 性 — **PASS**
- FUN_00561740 バイナリ（`ra-94/fun_00561740_mine.asm`、自分のダンプ）:
入口で `*pA = 0; *pB = 0`。その後 root A は確保 (0x89eb90, サイズ 0xf0) の結果で
独立に決まる: 確保が 0 なら `*pA = 0` のまま、非 0 なら ctor (0x599780) 後に格納
（0x5617e9–0x561818）。root B も別の確保呼び出し＋別の null 分岐で独立に決まる
（0x561880–0x5618b4）。biped 確保 (0x1c0) も独立に null 分岐を持つ。
すなわち **各 root の有無は互いに独立**であり、下書きの `gen_first`/`gen_second` を
独立 bool 入力とするモデル化は FUN_00561740 の出力の性質と合っている。
（正典本文 `f3blk_00560000_o2.cpp:17772–17807` の無条件 `new` 表記だけでは読み取れない
性質であり、バイナリの確保 null 分岐が根拠。呼び出し側の warn／root 別 attach の
前提とも整合する。）

---

## テスト脚（自分の手で再実行、ログ裏付け）

実行方法: スクラッチのコピーを `ra-94/crate` に作り（原本は無変更、復元後は原本と
diff 一致を確認）、`flock -w 1800 ~/workspace/.cargo-build.lock` ＋ CARGO_BUILD_JOBS=2 ＋
専用 CARGO_TARGET_DIR（`ra-94/target`、終了後削除済み）で `cargo test`。

| 実行 | ログ | 結果（実読） |
|---|---|---|
| 修正版フルスイート | `ra-94/cargo-test-fixed.log` / `cargo-test-final.log` | **67 passed; 0 failed**（exit 0）。vv85 新規3件・更新済み vv80 生成テスト含め全 ok |
| 判別1: g1k 第2選言を旧形 `(!inp.teammate)` に復元（492行は正形に戻し creature 要素のみ単離） | `ra-94/cargo-test-revert-g1k.log` | `vv85_creature_essential_second_disjunct_needs_player_gate` **FAILED**（tests3.rs:284、exit 101）→ 判別力あり |
| 判別2a: g1h 生成条件から `race_present` を除去 | `ra-94/cargo-test-revert-g1h-gate.log` | `vv85_head_generate_requires_race_present` **FAILED**（tests3.rs:231）。独立性テストは ok のまま（ゲート復元だけでは落ちない＝要素分離も確認） |
| 判別2b: 生成結果を `first=true; second=true` 固定に復元 | `ra-94/cargo-test-revert-g1h-truefix.log` | `vv85_head_generated_roots_are_independent` **FAILED**（tests3.rs:250）。race ゲートテストは ok のまま |

## 結論
- 要素1（0054f830 第2選言＋player_c200 の意味）: **PASS**
- 要素2（00558640 生成ゲート＋生成結果の独立 null モデル化）: **PASS**
- 両行とも本2要素については全要素が正典と要素単位で一致する。RA-89 の PASS 分と合わせ、
両行はフリップ可能な状態にあると判定する（台帳フリップ自体は本レーンの担当外）。
- MISMATCH・保留: なし。証明できない点: なし（両要素とも正典本文＋バイナリ機械語＋
自分のテスト実行の3点で確定）。
