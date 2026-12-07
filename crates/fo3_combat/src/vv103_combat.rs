//! VV-103 下書き: 0x00580000 台ブロックのうち B118 で保留され下書きが
//! 存在しなかった戦闘計算群。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。未モデル化の callee・設定値は名前つきシーム
//! (構造体フィールド・クロージャ) として分離し、計算順序・型変換の
//! 位置・副作用の順序はトレースどおりに再現する。下書き段階であり
//! 検証は後段。

/// 原典 0x005819b0 の対象: 仮想スロット 3 で値を引く所有者と設定値。
pub struct SelectorValueSource {
    /// selector 0x38 のときだけ使う乗数設定 (原典の float グローバル)
    pub multiplier: f32,
    /// selector 0x38 のときだけ使う加算設定 (原典の float グローバル)
    pub addend: f32,
}

/// 原典 0x005819b0: selector が 0x38 のときだけ
/// `slot3(0x2d) * multiplier + addend` を返し、それ以外は 0.0。
/// 演算は float のまま (乗算してから加算)。
pub fn selector_scaled_value(
    selector: u32,
    slot3: &mut dyn FnMut(i32) -> f32,
    settings: &SelectorValueSource,
) -> f32 {
    let mut result = 0.0f32;
    if selector == 0x38 {
        result = slot3(0x2d) * settings.multiplier + settings.addend;
    }
    result
}

/// 原典 0x005814d0 の入力: 所有者と行為者の状態。
pub struct ScoreAdjustment {
    /// 第1条件 (仮想スロット 134)
    pub first: bool,
    /// 第2条件 (仮想スロット 215)
    pub second: bool,
    /// 追加条件 (非仮想の判定関数)
    pub extra_condition: bool,
    /// 所有者のレベル (仮想スロット 10、符号なし 16bit)
    pub owner_level: u16,
    /// 基礎値の取得結果 (基礎オブジェクトの関数、引数 0)
    pub base_rating: u32,
    /// (第2条件側) 加算設定
    pub second_add: f32,
    /// (第2条件側) 乗算設定
    pub second_mul: f32,
    /// (第1条件側) 加算設定
    pub first_add: f32,
    /// (第1条件側) 乗算設定
    pub first_mul: f32,
    /// レベル項の乗算設定
    pub level_mul: f32,
}

/// 原典 0x005814d0: 条件の評価順は first → second の順に両方を先に読み、
/// second なら第2式、そうでなく first なら第1式で result を作る。
/// その後 `extra && first && !second` なら基礎値で result を置き換え、
/// そうでなく second かつ level>0 なら `(level-1) * level_mul` を加える。
/// 置き換え分岐では基礎値の符号なし整数を float 化する。
pub fn adjusted_score(score: f32, input: &ScoreAdjustment) -> f32 {
    let mut result = 0.0f32;
    let first = input.first;
    let second = input.second;
    if second {
        result = (input.second_add + score) * input.second_mul;
    } else if first {
        result = (input.first_add + score) * input.first_mul;
    }
    if input.extra_condition && first && !second {
        result = input.base_rating as f32;
    } else if second && input.owner_level > 0 {
        result += (input.owner_level - 1) as f32 * input.level_mul;
    }
    result
}

/// 原典 0x005827f0 の設定値群 (全て float グローバル)。
pub struct RepairChanceSettings {
    /// base 割合の閾値
    pub base_pct_threshold: f32,
    /// 現在割合の閾値
    pub cur_pct_threshold: f32,
    /// chance 上限 (到達時は別設定の指す値で置換)
    pub chance_cap: f32,
    /// chance 上限到達時の置換値 (設定オブジェクトの Float() が指す値)
    pub chance_cap_value: f32,
    /// 分母の定数項
    pub denom_const: f32,
    /// 分母の value 係数
    pub denom_value_coeff: f32,
    /// 分子の定数項
    pub numer_const: f32,
    /// 分子の skill 係数
    pub numer_skill_coeff: f32,
}

/// 原典 0x005827f0: 修理可否の確率判定。
/// 評価順: 現在値(AV16)を読む → 0 以下なら false。
/// remaining = current - value が 0 以下なら false。
/// basePct = value / base(AV16) * 100.0 が閾値を超えれば true。
/// 超えなければ curPct = value / current * 100.0 を計算し、閾値を
/// 超えたときだけ chance 式と乱数ロールを行う。
/// chance = (denom_const + denom_value_coeff*value) /
///          (numer_const + numer_skill_coeff*(scaled(AV10)*10.0))、
/// cap 以上なら置換値にし、*1000.0 してから
/// `roll(-1) % 1000 < (int)chance` で判定する。
/// 割合の乗算は float の `* 100.0` (リテラルは double だが float へ丸まる)。
#[allow(clippy::too_many_arguments)]
pub fn repair_attempt_succeeds(
    value: i32,
    current_av: f32,
    base_av: f32,
    scaled_av: f32,
    settings: &RepairChanceSettings,
    roll: &mut dyn FnMut(i32) -> i32,
) -> bool {
    let mut result = false;
    let current = current_av;
    if current > 0.0 {
        let remaining = current - value as f32;
        if remaining > 0.0 {
            let mut base_pct = value as f32 / base_av;
            base_pct *= 100.0;
            if base_pct > settings.base_pct_threshold {
                result = true;
            } else {
                let mut cur_pct = value as f32 / current;
                cur_pct *= 100.0;
                if cur_pct > settings.cur_pct_threshold {
                    let skill = scaled_av * 10.0;
                    let denom = settings.denom_const + settings.denom_value_coeff * value as f32;
                    let numer = settings.numer_const + settings.numer_skill_coeff * skill;
                    let mut chance = denom / numer;
                    if chance >= settings.chance_cap {
                        chance = settings.chance_cap_value;
                    }
                    chance *= 1000.0;
                    let rolled = roll(-1) % 1000;
                    if rolled < chance as i32 {
                        result = true;
                    }
                }
            }
        }
    }
    result
}

/// 原典 0x00584210 の入力: フォーム種別と行為者・付属品の状態。
pub struct ExpectedDamageAdjust {
    /// フォーム種別 (42/43 で第1データ、他で第2データを使う)
    pub form_type: u8,
    /// 行為者が存在するか
    pub has_actor: bool,
    /// 行為者の抑制フラグ (flags の bit6)
    pub actor_suppressed: bool,
    /// 行為者のカテゴリが 3..=12 か
    pub actor_in_category: bool,
    /// 行為者の状態値 (状態関数の戻り)
    pub actor_state: i32,
    /// 付属品が既に渡されているか
    pub has_attachment: bool,
    /// 付属品のモード (0/1/2)
    pub attachment_mode: u8,
}

/// 原典 0x00584210: 期待ダメージの後段調整。
/// `expected` は原典の期待ダメージ関数 (第1/第2データで呼ぶ) の結果を
/// 呼び出し側シームが返す。評価順:
/// actor があり抑制されていれば 0.0 を即返す (期待値の呼出より前)。
/// 種別で期待値を取り、付属品が無ければ種別ごとの経路で取得する
/// (取得自体はシーム側、ここでは有無だけを受け取る)。
/// actor があれば状態 3 で 10.0 (double) 除算、状態 4 で 0.0 化する
/// (除算は float を double 化してから行い float へ戻す)。
/// 付属品モード 1: actor かつカテゴリ内なら 10000.0 (double) 除算して返す。
/// モード 2: actor かつカテゴリ内ならそのまま返し、そうでなければ
/// 10000.0 (double) 除算する。除数は units.json の実数シンボル
/// (10000.0) と原典の 10.0 で確定。
pub fn adjust_expected_damage(expected: f32, input: &ExpectedDamageAdjust) -> f32 {
    if input.has_actor && input.actor_suppressed {
        return 0.0;
    }
    let mut result = expected;
    if input.has_actor {
        let state = input.actor_state;
        if state == 3 {
            result = (result as f64 / 10.0) as f32;
        } else if state == 4 {
            result = 0.0;
        }
    }
    if input.has_attachment {
        let mode = input.attachment_mode;
        if mode == 1 {
            if input.has_actor && input.actor_in_category {
                return (result as f64 / 10000.0) as f32;
            }
        } else if mode == 2 {
            if input.has_actor && input.actor_in_category {
                return result;
            }
            result = (result as f64 / 10000.0) as f32;
        }
    }
    result
}

/// 原典 0x00581bf0 の1要素: 追随者の距離エントリ。
pub struct FollowerDistanceEntry {
    /// 追随者の識別子 (対象との同一性判定に使う)
    pub follower_id: u32,
    /// 所有者との距離の二乗 (x,y,z の差の二乗和、float 演算)
    pub distance_squared: f32,
    /// 大きさ (パッケージ関数の結果で上書きされる)
    pub size: f32,
    /// 間隔 (追随者の関数結果)
    pub spacing: f32,
}

/// 原典 0x00581bf0: 追随者列の中での対象の前方オフセット。
/// 集合が無い、末尾判定 (head の next も follower も無い) で空、
/// 種別 1 のパッケージを持つ要素が 0 件なら 0.0。
/// 種別 1 の要素だけを集め、qsort 比較関数 (0x00581aa0) でソート
/// した後、先頭から
/// spacing = max(spacing + 前要素.spacing + 自要素.spacing + 間隔設定,
///               自要素.size) と積み上げ、対象に当たった時点で
/// `spacing - 自要素.size` を返す。対象が無ければ 0.0。
/// 比較関数はエントリの [2]=size が主キー・[1]=distanceSquared が
/// 次キー (昇順) で、実生産者 (b118 の比較関数) へ結線する。
/// エントリ構築 (距離・size 初期値=設定の int を float 化・spacing・
/// size 上書き) はシーム側で行い、ここは本体の積み上げを再現する。
pub fn follower_offset_in_line(
    entries: &mut [FollowerDistanceEntry],
    wanted_id: u32,
    spacing_setting: f32,
) -> f32 {
    if entries.is_empty() {
        return 0.0;
    }
    entries.sort_by(|a, b| {
        let ka = [0.0, a.distance_squared, a.size];
        let kb = [0.0, b.distance_squared, b.size];
        crate::b118_formulas_c::va_00581aa0_compare(&ka, &kb).cmp(&0)
    });
    let mut spacing = 0.0f32;
    for index in 0..entries.len() {
        if index > 0 {
            spacing += entries[index - 1].spacing + entries[index].spacing + spacing_setting;
        }
        let minimum = entries[index].size;
        spacing = if spacing > minimum { spacing } else { minimum };
        if entries[index].follower_id == wanted_id {
            return spacing - entries[index].size;
        }
    }
    0.0
}

/// 原典 0x00581bf0 の距離二乗: 所有者位置 - 追随者位置の各成分差の
/// 二乗和 (float 演算、x→y→z の順に加算)。
pub fn distance_squared_between(owner: [f32; 3], follower: [f32; 3]) -> f32 {
    let dx = owner[0] - follower[0];
    let dy = owner[1] - follower[1];
    let dz = owner[2] - follower[2];
    dx * dx + dy * dy + dz * dz
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_only_0x38() {
        let s = SelectorValueSource { multiplier: 2.0, addend: 0.5 };
        let mut slot = |_: i32| 3.0f32;
        assert_eq!(selector_scaled_value(0x38, &mut slot, &s), 6.5);
        assert_eq!(selector_scaled_value(0x37, &mut slot, &s), 0.0);
    }

    #[test]
    fn score_second_and_level() {
        let input = ScoreAdjustment {
            first: true, second: true, extra_condition: true, owner_level: 3,
            base_rating: 99, second_add: 1.0, second_mul: 2.0, first_add: 0.0,
            first_mul: 0.0, level_mul: 0.25,
        };
        // second: (1+4)*2=10; extra は !second で不成立; level: += (3-1)*0.25=0.5
        assert_eq!(adjusted_score(4.0, &input), 10.5);
        let input2 = ScoreAdjustment { second: false, ..input };
        // extra && first && !second → 基礎値で置換
        assert_eq!(adjusted_score(4.0, &input2), 99.0);
    }

    #[test]
    fn repair_paths() {
        let s = RepairChanceSettings {
            base_pct_threshold: 50.0, cur_pct_threshold: 10.0, chance_cap: 0.9,
            chance_cap_value: 0.5, denom_const: 1.0, denom_value_coeff: 0.0,
            numer_const: 2.0, numer_skill_coeff: 0.0,
        };
        let mut roll = |_: i32| 0i32;
        // current<=0
        assert!(!repair_attempt_succeeds(1, 0.0, 10.0, 0.0, &s, &mut roll));
        // basePct = 6/10*100=60 > 50 → true
        assert!(repair_attempt_succeeds(6, 10.0, 10.0, 0.0, &s, &mut roll));
        // curPct = 1/10*100 = 10.0 は閾値 10.0 を超えない (厳密 >) → false
        assert!(!repair_attempt_succeeds(1, 10.0, 100.0, 0.0, &s, &mut roll));
        // curPct = 2/10*100 = 20 > 10、chance = 1/2 = 0.5 → *1000 = 500、roll 0 < 500 → true
        assert!(repair_attempt_succeeds(2, 10.0, 100.0, 0.0, &s, &mut roll));
    }

    #[test]
    fn expected_damage_modes() {
        let base = ExpectedDamageAdjust {
            form_type: 42, has_actor: true, actor_suppressed: false,
            actor_in_category: true, actor_state: 3, has_attachment: true,
            attachment_mode: 1,
        };
        // state3: 100/10=10 → mode1+category: 10/10000=0.001
        assert_eq!(adjust_expected_damage(100.0, &base), 0.001);
        let suppressed = ExpectedDamageAdjust { actor_suppressed: true, ..base };
        assert_eq!(adjust_expected_damage(100.0, &suppressed), 0.0);
        let mode2 = ExpectedDamageAdjust { actor_state: 0, attachment_mode: 2, ..base };
        assert_eq!(adjust_expected_damage(100.0, &mode2), 100.0);
    }

    #[test]
    fn follower_line_offset() {
        // ソートは size 主キー昇順: id2 (size1) が id1 (size2) より先。
        // idx0 (id2): spacing=max(0,1)=1 → 1-1=0
        // idx1 (id1): spacing=1+0.25+0.5+0.125=1.875 → max(1.875,2)=2 → 0
        let mut entries = vec![
            FollowerDistanceEntry { follower_id: 1, distance_squared: 1.0, size: 2.0, spacing: 0.5 },
            FollowerDistanceEntry { follower_id: 2, distance_squared: 4.0, size: 1.0, spacing: 0.25 },
        ];
        assert_eq!(follower_offset_in_line(&mut entries, 2, 0.125), 0.0);
        let mut entries = vec![
            FollowerDistanceEntry { follower_id: 1, distance_squared: 1.0, size: 2.0, spacing: 0.5 },
            FollowerDistanceEntry { follower_id: 2, distance_squared: 4.0, size: 1.0, spacing: 0.25 },
        ];
        assert_eq!(follower_offset_in_line(&mut entries, 1, 0.125), 0.0);
        assert_eq!(distance_squared_between([1.0, 2.0, 3.0], [0.0, 0.0, 0.0]), 14.0);
    }

    #[test]
    fn follower_sort_uses_size_primary_key() {
        // 距離順と size 順が逆の入力。正典の比較は size 主キーなので
        // id2 (size1, 距離100) が先、id1 (size5, 距離1) が後になる。
        // idx0 (id2): spacing=max(0,1)=1。idx1 (id1):
        // spacing=1+2+3+0.5=6.5 → 6.5-5=1.5 (無ソートの旧形では 0.0)
        let mut entries = vec![
            FollowerDistanceEntry { follower_id: 1, distance_squared: 1.0, size: 5.0, spacing: 3.0 },
            FollowerDistanceEntry { follower_id: 2, distance_squared: 100.0, size: 1.0, spacing: 2.0 },
        ];
        assert_eq!(follower_offset_in_line(&mut entries, 1, 0.5), 1.5);
    }
}
