//! ターミナルハッキング (HackingMenu) の挙動モデル。
//!
//! 根拠 (Fallout3.exe v1.7.0.3):
//! - 難易度ティア (TERM のベースティア + leveled 上乗せ)
//! - 単語長: `min(12, 2*tier + 4 + flag)`
//! - 単語数 `FUN_00642440` (スキルとティア最低スキルからの内挿)
//! - 単語選択 `FUN_00640d70` (辞書 `Data\Menus\FalloutDict.txt`、
//!   likeness 制約つき選択、パスワードは一様抽選)
//! - likeness `FUN_0063f7b0` (同位置一致数)
//! - 試行回数 `FUN_006404e0` (likeness 行列上の minimax、下限 4)
//!
//! 画面の文字グリッド描画やクリック処理そのものはビューア側の領分で、
//! ここではデータ/ロジック層のみを扱う。

use crate::conv;
use crate::rng::UiRng;
use crate::settings::UiSettings;

/// 端末の難易度ティア (0=Very Easy .. 4=Very Hard)。
///
/// ベースティアは符号付き char: 対象端末がない場合、または対象の
/// ティア取得値が負の場合は、自端末の保持値 (フォールバック) を使う。
/// 合計は符号付き値を符号なしへ変換したものが起点になる。
/// leveled フラグ (保持フラグ bit0) が立っている場合だけ上乗せがあり、
/// 上乗せ量は `(unsigned)((float)modifier * 0.25)` の切り捨て変換で、
/// modifier の出所は対象の有無で切り替わる (対象あり: 対象側の値、
/// 対象なし: 大域側の値)。上限 4 への丸めも leveled 分岐の中だけにあり、
/// それ以外のクランプは存在しない。
pub fn difficulty_tier(
    target_tier: Option<i8>,
    fallback_tier: i8,
    leveled: bool,
    target_modifier: u32,
    global_modifier: u32,
) -> u32 {
    let val: i8 = match target_tier {
        Some(v) if v >= 0 => v,
        _ => fallback_tier,
    };
    let mut total: u32 = val as i32 as u32;
    if leveled {
        let modifier = if target_tier.is_some() {
            target_modifier
        } else {
            global_modifier
        };
        let bump = ((modifier as f32) * 0.25f32) as u32;
        total = total.wrapping_add(bump);
        if total > 4 {
            total = 4;
        }
    }
    total
}

/// パスワードの単語長:
/// `min(12, tier*2 + 4 + (端末フラグ bit0))`。
pub fn word_length(tier: u8, terminal_flag_bit0: bool) -> u32 {
    let n = tier as u32 * 2 + 4 + u32::from(terminal_flag_bit0);
    n.min(12)
}

/// 表示される単語数。`FUN_00642440` の単語数計算:
///
/// ```text
/// maxW = min(iHackingMaxWords, 20);  minW = min(iHackingMinWords, maxW)
/// A = clamp(ティア最低スキル, 0, 100)
/// t = (100 - A == 0) ? 0.5 : 1 - max(science - A, 0) / (100 - A)
/// count = min(20, minW + round_half_up((maxW - minW) * t))
/// ```
///
/// ティア最低スキルは INI [Hacking] の fHackingMinSkill* が実行時
/// グローバルに入ったもので、実在 INI に [Hacking] 節が無い環境では 0。
pub fn word_count(science: f32, tier_min_skill: f32, settings: &UiSettings) -> u32 {
    let max_w = settings.get_int("iHackingMaxWords").min(20);
    let min_w = settings.get_int("iHackingMinWords").min(max_w);
    // 原典は float10 (80 ビット) で計算する。f32 で計算すると
    // 0.9 の丸めで境界が反転するため f64 で再現する。
    let a = (tier_min_skill as f64).clamp(0.0, 100.0);
    let excess = ((science as f64) - a).max(0.0);
    let span = 100.0 - a;
    let t = if span == 0.0 {
        0.5
    } else {
        1.0 - excess / span
    };
    let count = conv::round_half_up_f64((max_w - min_w) as f64 * t) + min_w;
    // 原典は t をクランプしないため Science > 100 では負にもなり得るが、
    // その場合の選択ループは 0 語に退化するので下限は 0 に丸める。
    count.clamp(0, 20) as u32
}

/// 2 単語の likeness (同位置で一致する文字数)。`FUN_0063f7b0`。
/// 比較は短い方の長さまで。辞書は ASCII 前提でバイト単位に比較する。
pub fn likeness(a: &str, b: &str) -> u32 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let n = a.len().min(b.len());
    (0..n).filter(|&i| a[i] == b[i]).count() as u32
}

/// 辞書テキストを単語リストに分解する。
/// 実ファイル `Data\Menus\FalloutDict.txt` は改行区切りではなく
/// 空白区切りのトークン列 (ストーリー梗概のテキスト) で、原典は
/// ストリームから単語単位で読み、単語長と一致するものだけを候補にする。
pub fn parse_dictionary(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    text.split_whitespace().map(|w| w.to_string()).collect()
}

/// 候補 (単語長が一致する辞書単語) を返す。
pub fn candidates_of_length<'a>(dictionary: &'a [String], word_len: usize) -> Vec<&'a str> {
    dictionary
        .iter()
        .filter(|w| w.chars().count() == word_len)
        .map(|w| w.as_str())
        .collect()
}

/// 単語選択。原典 `FUN_00640d70` の制約系を再現する:
///
/// - 既選択単語と likeness == 単語長 になる単語は選ばない (重複排除)。
/// - 最後の 1 枠以外では、likeness 0 の単語は確率的に避けられる
///   (原典は rand(10) とリトライカウンタで判定する)。
/// - 最後の 1 枠では、各 likeness 値のヒストグラムが上限
///   `cap = (count-2)/word_len + 1` を超える単語を選ばない。
///   cap は失敗パスごとに +1 され、`count/2` まで上がる。
///
/// 候補の走査順そのもの (原典は辞書順 + リトライ) はモデルとして
/// シャッフル走査に置き換えた (seam S4)。
pub fn select_words(
    candidates: &[&str],
    count: usize,
    word_len: usize,
    rng: &mut impl UiRng,
) -> Vec<String> {
    if count == 0 || candidates.is_empty() {
        return Vec::new();
    }
    let mut order: Vec<&str> = candidates.to_vec();
    // Fisher-Yates
    for i in (1..order.len()).rev() {
        let j = rng.below((i + 1) as u32) as usize;
        order.swap(i, j);
    }
    let mut cap = ((count.saturating_sub(2)) / word_len.max(1) + 1) as u32;
    let cap_max = ((count / 2) as u32).max(cap);
    let mut selected: Vec<String> = Vec::new();
    let mut pass = 0u32;
    while selected.len() < count {
        let mut progressed = false;
        for cand in &order {
            if selected.len() >= count {
                break;
            }
            if selected.iter().any(|w| w == cand) {
                continue;
            }
            let likes: Vec<u32> = selected.iter().map(|w| likeness(cand, w)).collect();
            if likes.iter().any(|&l| l as usize == word_len) {
                continue; // 重複 (同一単語) は不可
            }
            let is_final_slot = selected.len() == count - 1;
            if is_final_slot {
                // likeness ヒストグラム上限
                let mut hist = vec![0u32; word_len];
                let mut ok = true;
                for &l in &likes {
                    if (l as usize) < word_len {
                        hist[l as usize] += 1;
                        if hist[l as usize] > cap {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    continue;
                }
            } else if likes.iter().any(|&l| l == 0) {
                // likeness 0 は確率的に回避 (原典: rand(10) < リトライ回数で棄却)
                if rng.below(10) > pass {
                    continue;
                }
            }
            selected.push(cand.to_string());
            progressed = true;
        }
        if selected.len() >= count {
            break;
        }
        if !progressed {
            pass += 1;
            if cap < cap_max {
                cap += 1;
            } else if selected.len() < count {
                // 原典も最終的には埋め切れない場合がある (辞書が小さい等)。
                // 残りは制約を緩めて埋める。
                for cand in &order {
                    if selected.len() >= count {
                        break;
                    }
                    if !selected.iter().any(|w| w == cand)
                        && !selected.iter().any(|w| likeness(cand, w) as usize == word_len)
                    {
                        selected.push(cand.to_string());
                    }
                }
                break;
            }
        }
    }
    selected
}

/// 試行回数 (アローワンス)。原典 `FUN_006404e0` は likeness 行列上の
/// minimax (最悪ケースの推測回数) を再帰計算し、呼び出し側で
/// `max(4, bound)` にクランプする。本モデルは標準的な minimax を実装する
/// (原典の再帰の細部は seam S4)。
pub fn attempts_for(words: &[String]) -> u32 {
    let n = words.len();
    if n <= 1 {
        return 4;
    }
    // likeness 行列
    let likes: Vec<Vec<u32>> = words
        .iter()
        .map(|a| words.iter().map(|b| likeness(a, b)).collect())
        .collect();
    let full: u32 = (1u32 << n) - 1;
    let mut memo = std::collections::HashMap::new();
    let cost = minimax_cost(&likes, full, n, &mut memo, 100_000);
    cost.max(4)
}

/// 単語集合 (ビットマスク) を同定するのに必要な最悪推測回数。
fn minimax_cost(
    likes: &[Vec<u32>],
    set: u32,
    word_len: usize,
    memo: &mut std::collections::HashMap<u32, u32>,
    budget: usize,
) -> u32 {
    let members: Vec<usize> = (0..likes.len()).filter(|&i| set & (1 << i) != 0).collect();
    if members.len() <= 1 {
        return 0;
    }
    if let Some(&v) = memo.get(&set) {
        return v;
    }
    if budget == 0 {
        // 予算切れは上限で打ち切る (呼び出し側で 4 以上にクランプされる)
        return members.len() as u32;
    }
    let mut best = u32::MAX;
    for &g in &members {
        // 推測 g に対する応答 (likeness) で分割する。正解クラスは終了。
        let mut worst = 0u32;
        let mut classes: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
        for &w in &members {
            if w == g {
                continue;
            }
            let l = likes[g][w];
            if (l as usize) < word_len {
                *classes.entry(l).or_insert(0) |= 1 << w;
            }
        }
        for (_, class) in classes {
            let c = minimax_cost(likes, class, word_len, memo, budget - 1) + 1;
            if c > worst {
                worst = c;
            }
        }
        if worst < best {
            best = worst;
        }
        if best <= 1 {
            break;
        }
    }
    let result = if best == u32::MAX { 0 } else { best };
    memo.insert(set, result);
    result
}

/// ハッキングのスキルゲートに使うティア最低スキル (INI [Hacking] 由来)。
/// 実在 INI に [Hacking] 節が無い環境では全て 0 (= ゲートは実質無効)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HackingSkillGate {
    pub min_skill: [f32; 5],
}

impl HackingSkillGate {
    /// Science スキルがティアの最低スキルを満たすか。
    /// (設定名 fHackingMinSkill* からの推定ゲート。単語数計算への
    /// 使用は原典確定だが、ゲートとしての使用は seam として明示する。)
    pub fn allows(&self, science: f32, tier: u8) -> bool {
        science >= self.min_skill[(tier as usize).min(4)]
    }
}

/// ハッキングセッションの状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HackState {
    Active,
    Solved,
    LockedOut,
}

/// 推測結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuessOutcome {
    /// 正解。
    Correct,
    /// 不正解。likeness を返す。
    Likeness(u32),
    /// 試行回数切れでロックアウトした。
    LockedOut,
    /// 既に終了している。
    AlreadyFinished,
}

/// ブラケットトリックの結果 (原典文字列 sHackingDudRemoved /
/// sHackingToleranceReset* が示す 2 結果)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrickOutcome {
    /// ダッド (不正解単語) が 1 つ除去された。
    DudRemoved(String),
    /// アローワンスが全回復した。
    AllowanceReplenished,
    /// 除去できるダッドが無い。
    NoDuds,
}

/// 1 回のハッキング試行。
#[derive(Clone, Debug)]
pub struct HackingSession {
    pub words: Vec<String>,
    password_index: usize,
    pub attempts_total: u32,
    pub attempts_left: u32,
    pub state: HackState,
    removed: Vec<bool>,
}

impl HackingSession {
    /// 単語リストとパスワード位置から開始する。
    /// 試行回数は `attempts_for` で決まる。
    pub fn new(words: Vec<String>, password_index: usize) -> Self {
        let attempts = attempts_for(&words);
        Self {
            password_index,
            words,
            attempts_total: attempts,
            attempts_left: attempts,
            state: HackState::Active,
            removed: Vec::new(),
        }
    }

    /// パスワードを一様抽選して開始する (原典 `FUN_00640d70` の末尾)。
    pub fn with_random_password(mut words: Vec<String>, rng: &mut impl UiRng) -> Self {
        if words.is_empty() {
            words.push(String::new());
        }
        let idx = rng.below(words.len() as u32) as usize;
        Self::new(words, idx)
    }

    /// パスワードそのもの (検証用)。
    pub fn password(&self) -> &str {
        &self.words[self.password_index]
    }

    /// 単語を推測する。
    pub fn guess(&mut self, index: usize) -> GuessOutcome {
        if self.state != HackState::Active {
            return GuessOutcome::AlreadyFinished;
        }
        if index >= self.words.len() || self.is_removed(index) {
            return GuessOutcome::Likeness(0);
        }
        if index == self.password_index {
            self.state = HackState::Solved;
            return GuessOutcome::Correct;
        }
        let like = likeness(&self.words[index], &self.words[self.password_index]);
        self.attempts_left = self.attempts_left.saturating_sub(1);
        if self.attempts_left == 0 {
            self.state = HackState::LockedOut;
            return GuessOutcome::LockedOut;
        }
        GuessOutcome::Likeness(like)
    }

    /// ブラケットトリックを使う。除去か回復かは RNG で選ぶ
    /// (原典のクリックハンドラは未分解のため確率は seam S5)。
    pub fn bracket_trick(&mut self, rng: &mut impl UiRng) -> TrickOutcome {
        if self.state != HackState::Active {
            return TrickOutcome::NoDuds;
        }
        let duds: Vec<usize> = (0..self.words.len())
            .filter(|&i| i != self.password_index && !self.is_removed(i))
            .collect();
        if rng.below(2) == 0 && !duds.is_empty() {
            let pick = duds[rng.below(duds.len() as u32) as usize];
            if self.removed.len() < self.words.len() {
                self.removed.resize(self.words.len(), false);
            }
            self.removed[pick] = true;
            TrickOutcome::DudRemoved(self.words[pick].clone())
        } else {
            self.attempts_left = self.attempts_total;
            TrickOutcome::AllowanceReplenished
        }
    }

    /// ダッド除去済みか。
    pub fn is_removed(&self, index: usize) -> bool {
        self.removed.get(index).copied().unwrap_or(false)
    }

    /// 解錠時の経験値 (iXPRewardHackComputer)。
    pub fn xp_reward(settings: &UiSettings) -> i32 {
        settings.get_int("iXPRewardHackComputer")
    }
}

/// 文字表示レート: 原典は `round(1000 / iHackingInputRate)` ms/文字で
/// 端末テキストを出す (FUN_00642440)。
pub fn input_char_ms(settings: &UiSettings) -> i32 {
    let rate = settings.get_int("iHackingInputRate");
    if rate == 0 {
        return 0;
    }
    conv::round_half_up(1000.0 / rate as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> UiSettings {
        UiSettings::with_static_defaults()
    }

    #[test]
    fn tier_and_length() {
        // 対象あり・非 leveled: ベースティアそのまま（クランプなし）
        assert_eq!(difficulty_tier(Some(2), 0, false, 0, 0), 2);
        assert_eq!(difficulty_tier(Some(7), 0, false, 0, 0), 7);
        // leveled 上乗せは切り捨て: 65535 * 0.25 = 16383.75 -> 16383 で上限 4
        assert_eq!(difficulty_tier(Some(4), 0, true, 65535, 0), 4);
        // 切り捨ての判別: modifier 6 -> 1.5 -> 1（旧 round では 2）
        assert_eq!(difficulty_tier(Some(0), 0, true, 6, 0), 1);
        // 対象なしはフォールバックと大域 modifier を使う
        assert_eq!(difficulty_tier(None, 3, false, 100, 0), 3);
        assert_eq!(difficulty_tier(None, 0, true, 100, 8), 2);
        // 対象ティアが負ならフォールバック（modifier は対象側のまま）
        assert_eq!(difficulty_tier(Some(-1), 2, true, 4, 0), 3);
        // フォールバックが負で非 leveled: 符号なし変換した合計が返る
        assert_eq!(difficulty_tier(None, -1, false, 0, 0), u32::MAX);
        assert_eq!(word_length(0, false), 4);
        assert_eq!(word_length(0, true), 5);
        assert_eq!(word_length(4, false), 12);
        assert_eq!(word_length(4, true), 12);
    }

    #[test]
    fn word_count_formula() {
        let s = settings();
        // A = 0: science 0 -> maxW (20), science 100 -> minW (5)
        assert_eq!(word_count(0.0, 0.0, &s), 20);
        assert_eq!(word_count(100.0, 0.0, &s), 5);
        assert_eq!(word_count(50.0, 0.0, &s), 13); // 5 + round(15 * 0.5) = 5 + 8
        // A = 100 -> t = 0.5
        assert_eq!(word_count(0.0, 100.0, &s), 13);
    }

    #[test]
    fn likeness_counts_positions() {
        assert_eq!(likeness("CRANE", "CRATE"), 4);
        assert_eq!(likeness("ABC", "ABC"), 3);
        assert_eq!(likeness("ABC", "DEF"), 0);
        assert_eq!(likeness("AAAA", "AA"), 2);
    }

    #[test]
    fn session_flow() {
        let words = vec!["ABLE".into(), "BAKE".into(), "CAKE".into(), "DALE".into()];
        let mut sess = HackingSession::new(words, 2);
        assert_eq!(sess.attempts_left, 4);
        assert_eq!(sess.guess(0), GuessOutcome::Likeness(1)); // ABLE vs CAKE: only E matches
        assert_eq!(sess.state, HackState::Active);
        assert_eq!(sess.guess(2), GuessOutcome::Correct);
        assert_eq!(sess.state, HackState::Solved);
    }

    #[test]
    fn dictionary_parse() {
        let words = parse_dictionary(b"ABLE BAKE\r\nCAKE  DALE\n");
        assert_eq!(words, vec!["ABLE", "BAKE", "CAKE", "DALE"]);
        assert_eq!(candidates_of_length(&words, 4).len(), 4);
        assert_eq!(candidates_of_length(&words, 5).len(), 0);
    }
}
