//! ターミナルハッキング (HackingMenu) の挙動モデル。
//!
//! 根拠 (Fallout3.exe v1.7.0.3):
//! - 難易度ティア (TERM のベースティア + leveled 上乗せ)
//! - 単語長: `min(12, 2*tier + 4 + flag)`
//! - 単語数: ハッキングメニュー生成処理の内挿式 (スキルとティア最低
//!   スキルから float で計算する)
//! - 単語選択: 辞書 `Data\Menus\FalloutDict.txt` を行単位で読み、
//!   likeness 制約つき選択を行い、パスワードは一様抽選
//! - likeness (同位置一致数)
//! - 試行回数: likeness 行列上の distinct-count 再帰 (下限 4 の
//!   クランプは呼び出し側=単語選択の層)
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

/// 単語数計算の定数値の供給口 (seam)。
///
/// - `divisor_zero_ratio`: ティア最低スキルが 100 に達して除数が 0 に
///   なったときの ratio。バイナリ内の double 定数を実測し **0.5** と
///   確定した (被呼出側の小数部閾値と同じ定数)。供給口の形は残すが
///   既定値は実証済み。
/// - `input_interval_base`: 入力間隔の分子 (ms 相当)。バイナリ内の
///   double 定数を実測し **1000.0** と確定した。既定値は実証済み。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WordCountSeams {
    pub divisor_zero_ratio: f64,
    pub input_interval_base: f64,
}

impl Default for WordCountSeams {
    fn default() -> Self {
        Self {
            divisor_zero_ratio: 0.5,
            input_interval_base: 1000.0,
        }
    }
}

/// 表示される単語数。ハッキングメニュー生成処理の単語数計算:
///
/// ```text
/// high = min(iHackingMaxWords, 20);  low = iHackingMinWords (high<low なら low=high)
/// current = clamp(ティア最低スキル, 0, 100)   (float、二段クランプ)
/// remaining = max(0, skill - current)
/// divisor = 100 - current
/// ratio = divisor != 0 ? 1 - remaining/divisor : (double 定数 0.5、実測)
/// count = low + (unsigned)round_mul((float)(high-low) * ratio, 1.0)
/// count > 20 なら 20 (下限クランプは無い)
/// ```
///
/// 計算精度はバイナリの格納幅どおり: skill / current / remaining /
/// divisor / ratio / 積はいずれも単精度 (f32) に丸めて保持される
/// (倍精度のメモリ格納は無く、double が現れるのは上限比較と
/// フォールバック定数のロードのみ)。ただし ratio の除算と減算だけは
/// 拡張精度で続けて計算され、最後に 1 回だけ f32 へ丸められる
/// (バイナリの格納位置で確認)。そのため ratio は f64 で割って引いて
/// から f32 化する。判別値: science=90, A=0 → 7、science=120, A=0 → 2、
/// science=120, A=50 → 20 (ratio が -0.40000000596… となり積が
/// -6.0 に着地する)、science=150, A=0 → 20。
/// ratio が負になる場合 (skill > 100)、丸め結果の符号なし変換で
/// 巨大値になり、>20 クランプで 20 になることがある。
/// `science` は呼び出し側でスキル書換えフック (対象スキル値への
/// 効果適用) を通した後の値を渡すこと (seam: 書換え自体は供給側)。
///
/// ティア最低スキルは INI [Hacking] の fHackingMinSkill* が実行時
/// グローバルに入ったもので、実在 INI に [Hacking] 節が無い環境では 0。
pub fn word_count(science: f32, tier_min_skill: f32, settings: &UiSettings) -> u32 {
    word_count_with_seams(science, tier_min_skill, settings, WordCountSeams::default())
}

/// seam 供給版の単語数計算 (本体は `word_count` を参照)。
pub fn word_count_with_seams(
    science: f32,
    tier_min_skill: f32,
    settings: &UiSettings,
    seams: WordCountSeams,
) -> u32 {
    let mut high = settings.get_int("iHackingMaxWords") as u32;
    if high > 20 {
        high = 20;
    }
    let mut low = settings.get_int("iHackingMinWords") as u32;
    if high < low {
        low = high;
    }
    // current は max(0, ·) の後、100.0 < current なら 100.0 にする二段。
    // 上限比較は double 定数との比較 (値は f32 のまま保持)。
    let mut current = tier_min_skill.max(0.0);
    if 100.0 < current as f64 {
        current = 100.0;
    }
    // 以降の中間値は全て f32 で保持する (バイナリの格納幅どおり)。
    let remaining = (science - current).max(0.0);
    let divisor = 100.0f32 - current;
    let ratio = if divisor != 0.0 {
        // 除算と減算は拡張精度で続けて計算し、最後に f32 へ 1 回丸める。
        (1.0 - remaining as f64 / divisor as f64) as f32
    } else {
        seams.divisor_zero_ratio as f32
    };
    // 丸めは被呼出側の手続きそのもの (f32 の round_mul)。
    let rounded = conv::round_half_up((high - low) as f32 * ratio);
    // (unsigned) 変換: 負値は符号付きへ落としてから符号なしへ読み替える
    // (x86 の float→unsigned 変換の振る舞い)。
    let add = rounded as u32;
    let mut count = low.wrapping_add(add);
    if count > 20 {
        count = 20;
    }
    count
}

/// 2 単語の likeness (同位置で一致する文字数)。
/// 比較は短い方の長さまで。辞書は ASCII 前提でバイト単位に比較する。
pub fn likeness(a: &str, b: &str) -> u32 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let n = a.len().min(b.len());
    (0..n).filter(|&i| a[i] == b[i]).count() as u32
}

/// 辞書テキストを原典の読込手続きどおりにトークン化する。
/// 原典の読込は 32 バイトのバッファへ、区切り文字 (空白 0x20) までを
/// 1 バイトずつ読む方式で、行という概念は無い (改行やタブは通常の
/// バイトとして数えられる)。区切り文字自体は消費されるが格納され
/// ず、1 回の読込で格納できるのは最大 31 バイトまでで、それを超える
/// トークンは 31 バイト単位に分割されて次回の読込が続きから再開する。
/// 空の読込結果 (連続する区切りなど) と、先頭バイトが 0 の結果は
/// 保持しない。文字列は最初の NUL バイトで打ち切られる (strlen 相当)。
/// (長さによる候補の絞り込みは `candidates_of_length` の層。)
pub fn parse_dictionary(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        // 1 回の読込: 区切り (空白) を消費して止まるか、格納上限
        // 31 バイトに達するか、入力末尾に達するまでバイトを格納する。
        let start = pos;
        let mut stored = 0usize;
        let mut consumed = 0usize;
        while stored < 31 {
            let Some(&b) = bytes.get(pos) else { break };
            pos += 1;
            consumed += 1;
            if b == b' ' {
                break;
            }
            stored += 1;
        }
        // 入力末尾で 1 バイトも読めなかったら終了。
        if consumed == 0 {
            break;
        }
        // 格納バイトは区切りを含まない連続区間 [start, start+stored)。
        let token = &bytes[start..start + stored];
        // strlen 相当: 最初の NUL で打ち切り、先頭 0 (空) は保持しない。
        let end = token.iter().position(|&b| b == 0).unwrap_or(token.len());
        if end == 0 {
            continue;
        }
        out.push(String::from_utf8_lossy(&token[..end]).into_owned());
    }
    out
}

/// 候補 (バイト長 = strlen が単語長と一致する辞書行) を返す。
pub fn candidates_of_length<'a>(dictionary: &'a [String], word_len: usize) -> Vec<&'a str> {
    dictionary
        .iter()
        .filter(|w| w.len() == word_len)
        .map(|w| w.as_str())
        .collect()
}

/// 単語選択の結果。選択リスト、パスワード位置、試行回数の次元
/// (dimension) と容量 (capacity = dimension) をまとめて返す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordSelection {
    pub words: Vec<String>,
    /// パスワードの添字 (選択が空なら 0 で無効)。
    pub password_index: usize,
    pub dimension: u32,
    pub capacity: u32,
}

/// リストのシャッフル (原典のリスト並べ替え手続きそのもの)。
///
/// 原典の手続きは、リストを走査順に配列へ集め、シェルソートで
/// 並べ替えてからリストを再構築する。再構築後の走査順はソート後の
/// 配列順と一致するため、モデル側では走査順に保持したスライスを
/// そのまま並べ替えることで等価になる。
///
/// シェルソートの gap 列: gap = 1 から始め、gap <= (count - 1) / 9 の
/// 間 gap = 3 * gap + 1 と拡大し (拡大を抜けた gap が最初の挿入
/// パスの gap)、以後 gap /= 3 ずつ縮小して挿入パスを繰り返す。
/// 比較はランダム比較子: 引数を無視して同じ RNG から below(2) を
/// 比較 1 回につき 1 回だけ引き、2 * draw - 1 を返す (< 0 になるのは
/// draw == 0 のときだけ)。j < gap では短絡で比較子を呼ばない。
/// 抽選回数はデータ依存に変動し、count が 0/1 では抽選 0 回。
/// 呼び出し回数と対象は原典どおり (呼び出し側で合わせる)。
fn shuffle_list<T>(list: &mut [T], rng: &mut impl UiRng) {
    let count = list.len() as i32;
    let last = count - 1;
    // 符号付き除算 (切り捨て) は原典の int 除算と同じ向き。
    let limit = last / 9;
    let mut gap: i32 = 1;
    while gap <= limit {
        gap = 3 * gap + 1;
    }
    while gap > 0 {
        let g = gap as usize;
        let mut i = g;
        while (i as i32) <= last {
            // 挿入: value = list[i] を gap ずつ手前へずらす。原典は
            // シフト代入で要素を後ろへ送るが、swap の連鎖でも最終
            // 配置は同一で、比較 (抽選) の回数と順序も変わらない。
            let mut j = i;
            while j >= g {
                if rng.below(2) != 0 {
                    break;
                }
                list.swap(j, j - g);
                j -= g;
            }
            i += 1;
        }
        gap /= 3;
    }
}

/// 単語選択。原典の選択手続きを要素単位で再現する:
///
/// - リストは原典ではヘッド挿入で作られるため、走査順は挿入の逆順
///   になる。不変条件: 本関数内の Vec は常に「リストの走査順」で
///   保持する。候補リストの走査順は候補の逆順 (ファイル逆順)、
///   選択済みリストの走査順は受入の逆順であり、内側の受入走査・
///   最終シャッフルの入力・likeness 行列・パスワード抽選の対象順は
///   全てこの走査順で決まる。
/// - 候補リストを 3 回シャッフルしてから試行に入る。
/// - `qty = (requestedCount - 2) / wordLength + 1` が初期上限。
/// - 試行は 100ms の時間窓つきループ。各試行で選択を空にし、候補を
///   1 回シャッフルし直して先頭から走査する。
/// - 受入判定は選択済み単語ごとの逐次代入 (途中で false になれば
///   その候補の走査は止まる): likeness == wordLength は棄却。
///   最終枠以外は `accepted = similarity > 0 || rng(10) < ahead`
///   (ahead は 0 始まり。rng は similarity == 0 のときだけ引く)。
///   最終枠は `accepted = similarity >= 8 || ++hist[similarity] <= qty`
///   (hist は 8 要素で候補ごとに 0 初期化。>=8 は短絡で加算なし)。
/// - 窓が失敗するごとに ahead++、ahead == 10 で ahead = 0 かつ qty++、
///   qty > requestedCount/2 で打ち切り (語数が埋まらないまま終わる)。
/// - 最後に選択リストを 4 回シャッフルし、パスワードを選択件数から
///   一様抽選、likeness 行列 (対角 0xff) を作り、
///   dimension = max(4, 試行回数再帰(行列))、capacity = dimension。
///
/// `tick_ms` はミリ秒ティックの供給口 (原典の GetTickCount 相当)。
pub fn select_words(
    candidates: &[&str],
    count: usize,
    word_len: usize,
    rng: &mut impl UiRng,
    tick_ms: &mut impl FnMut() -> u32,
) -> WordSelection {
    // ヘッド挿入で作られる候補リストの走査順 = 候補の逆順。
    let mut available: Vec<String> = candidates.iter().rev().map(|s| s.to_string()).collect();
    for _ in 0..3 {
        shuffle_list(&mut available, rng);
    }
    let mut qty: u32 = if word_len == 0 {
        1
    } else {
        (count.saturating_sub(2) / word_len + 1) as u32
    };
    let mut ahead: u32 = 0;
    let mut attacker: u32 = 0;
    let mut selected: Vec<String> = Vec::new();
    if count > 0 && word_len > 0 {
        'outer: loop {
            let limit = tick_ms().wrapping_add(100);
            while tick_ms() < limit {
                attacker = attacker.wrapping_add(1);
                if attacker == 0 {
                    break;
                }
                selected.clear();
                shuffle_list(&mut available, rng);
                for cand in &available {
                    if selected.len() >= count {
                        break;
                    }
                    let mut accepted = true;
                    let mut similarities = [0u8; 8];
                    for chosen in &selected {
                        let similarity = likeness(cand, chosen);
                        if similarity as usize == word_len {
                            accepted = false;
                        } else if selected.len() < count - 1 {
                            accepted = similarity > 0 || rng.below(10) < ahead;
                        } else {
                            accepted = similarity >= 8 || {
                                similarities[similarity as usize] += 1;
                                similarities[similarity as usize] as u32 <= qty
                            };
                        }
                        if !accepted {
                            break;
                        }
                    }
                    if accepted {
                        // ヘッド挿入: 選択済みリストの走査順は受入の
                        // 逆順になる (Vec 先頭への挿入で保持する)。
                        selected.insert(0, cand.clone());
                    }
                }
                if selected.len() == count {
                    break;
                }
            }
            if selected.len() == count {
                break 'outer;
            }
            ahead += 1;
            if ahead == 10 {
                ahead = 0;
                qty += 1;
                if qty > (count / 2) as u32 {
                    break 'outer;
                }
            }
        }
    }
    for _ in 0..4 {
        shuffle_list(&mut selected, rng);
    }
    let password_index = if selected.is_empty() {
        0
    } else {
        rng.below(selected.len() as u32) as usize
    };
    let matrix = likeness_matrix(&selected);
    let dimension = attempts_for_matrix(&matrix).max(4);
    WordSelection {
        words: selected,
        password_index,
        dimension,
        capacity: dimension,
    }
}

/// likeness 行列 (対角は 0xff、それ以外は同位置一致数)。
pub fn likeness_matrix(words: &[String]) -> Vec<Vec<u8>> {
    words
        .iter()
        .enumerate()
        .map(|(i, a)| {
            words
                .iter()
                .enumerate()
                .map(|(j, b)| if i == j { 0xff } else { likeness(a, b) as u8 })
                .collect()
        })
        .collect()
}

/// 行列の 1 行について、値 < 32 の相異なる値の個数を数える。
fn row_distinct(row: &[u8]) -> u8 {
    let mut seen = [false; 32];
    let mut distinct = 0u8;
    for &v in row {
        if v < 32 && !seen[v as usize] {
            seen[v as usize] = true;
            distinct += 1;
        }
    }
    distinct
}

/// 部分行列: dest[i][j] = src[order[i]][order[j]]。
fn submatrix(matrix: &[Vec<u8>], order: &[u8]) -> Vec<Vec<u8>> {
    order
        .iter()
        .map(|&oi| {
            order
                .iter()
                .map(|&oj| matrix[oi as usize][oj as usize])
                .collect()
        })
        .collect()
}

/// 試行回数 (アローワンス) の再帰そのもの。下限 4 のクランプは
/// 本関数には無く、呼び出し側 (単語選択) の層で行う。
///
/// - 各行の distinct 数 (値 < 32 のみ) の最小値 lowest を取る。
/// - lowest == 0xff (行なし) なら 0、lowest <= 2 なら lowest + 1。
/// - それ以外は distinct == lowest の行ごとに全列 c について
///   data[k] == c となる添字群を集め、群サイズ == lowest のときだけ
///   部分行列で再帰する。best は列ごとの再帰結果の最大
///   (best <= res で更新)、q は行ごとの best の最小
///   (best != 0 かつ q >= best で更新、初期値は行数)。
///   q <= 2 なら早期に q + 1、最終も q + 1。
pub fn attempts_for_matrix(matrix: &[Vec<u8>]) -> u32 {
    let n = matrix.len();
    let mut lowest: u8 = 0xff;
    for row in matrix {
        let v = row_distinct(row);
        if v < lowest {
            lowest = v;
        }
    }
    if lowest == 0xff {
        return 0;
    }
    if lowest <= 2 {
        return lowest as u32 + 1;
    }
    let mut q = n as u32;
    for row in matrix {
        if row_distinct(row) != lowest {
            continue;
        }
        let mut best: u32 = 0;
        for c in 0..n {
            let group: Vec<u8> = (0..row.len())
                .filter(|&k| row[k] as usize == c)
                .map(|k| k as u8)
                .collect();
            if group.len() == lowest as usize {
                let sub = submatrix(matrix, &group);
                let res = attempts_for_matrix(&sub);
                if best <= res {
                    best = res;
                }
            }
        }
        if best != 0 && q >= best {
            q = best;
        }
        if q <= 2 {
            return q + 1;
        }
    }
    q + 1
}

/// 単語リストに対する試行回数 (likeness 行列を作って再帰する。
/// クランプなしの生値)。
pub fn attempts_for(words: &[String]) -> u32 {
    attempts_for_matrix(&likeness_matrix(words))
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

/// ブラケットトリックの結果。
/// ダッド除去の手続き自体は除去のみを行う (アローワンス回復は
/// 別のクリックハンドラの仕事で、本手続きには分岐が存在しない)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrickOutcome {
    /// ダッド (不正解単語) が 1 つ除去された。
    DudRemoved(String),
    /// アローワンスが全回復した (別ハンドラ側の結果。本手続きは返さない)。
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
    /// 表示位置テーブル (単語ごとの線形位置)。ダッド除去で左シフトされ、
    /// 末尾には 0x198 が入る。
    pub positions: Vec<u32>,
    /// タイル行テキスト (20 バイト行)。添字は行番号 (4 始まり)。
    /// ダッド除去で除去単語の文字が '.' に上書きされる。
    pub row_texts: Vec<String>,
    /// 次行継続フラグ (行ごとの特性値のモデル)。true の行は、単語が
    /// 行末を跨ぐとき次行へ '.' 上書きが続く。
    pub row_continue: Vec<bool>,
    /// アローワンス回復が既に発動したか (原典 `HackMenu::special` フラグ)。
    /// 1 セッションにつき最大 1 回のみ回復が発動する (`f3blk_00640000_o2.cpp:23588-23608`)。
    pub allowance_replenished: bool,
}

impl HackingSession {
    /// 単語リストとパスワード位置から開始する。
    /// 試行回数は単語選択の層の規則 (再帰の生値を max(4, ·) で丸めた
    /// dimension) で決まる。
    pub fn new(words: Vec<String>, password_index: usize) -> Self {
        let attempts = attempts_for(&words).max(4);
        Self {
            password_index,
            words,
            attempts_total: attempts,
            attempts_left: attempts,
            state: HackState::Active,
            removed: Vec::new(),
            positions: Vec::new(),
            row_texts: Vec::new(),
            row_continue: Vec::new(),
            allowance_replenished: false,
        }
    }

    /// パスワードを一様抽選して開始する (単語選択の末尾の抽選)。
    pub fn with_random_password(mut words: Vec<String>, rng: &mut impl UiRng) -> Self {
        if words.is_empty() {
            words.push(String::new());
        }
        let idx = rng.below(words.len() as u32) as usize;
        Self::new(words, idx)
    }

    /// 表示レイアウト (位置テーブルとタイル行テキスト) を差し込む。
    /// 供給は表示側の責務 (seam)。
    pub fn set_display_layout(
        &mut self,
        positions: Vec<u32>,
        row_texts: Vec<String>,
        row_continue: Vec<bool>,
    ) {
        self.positions = positions;
        self.row_texts = row_texts;
        self.row_continue = row_continue;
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

    /// ブラケットトリック (ダッド除去のみ。回復分岐は存在しない)。
    ///
    /// - 単語件数全体から抽選し、正解と一致する間は再抽選する。
    /// - 位置を 12 ずつ減算してタイル行 (4 始まり) を特定し、その行の
    ///   20 バイトテキストの pos+7 から単語長分 '.' を書く
    ///   (pos >= 12 で打ち切り)。
    /// - 次行タイルが存在し継続フラグが真で、まだ単語長に達して
    ///   いなければ、次行は text[7] から継続する。
    /// - 位置テーブルを添字から左シフトし末尾に 0x198 を入れ、
    ///   単語をリストから除去して件数を減らす。
    pub fn bracket_trick(&mut self, rng: &mut impl UiRng) -> TrickOutcome {
        if self.state != HackState::Active || self.words.len() <= 1 {
            return TrickOutcome::NoDuds;
        }
        let answer = self.words[self.password_index].clone();
        let mut index = rng.below(self.words.len() as u32) as usize;
        while self.words[index] == answer {
            index = rng.below(self.words.len() as u32) as usize;
        }
        let word_len = self.words[index].len();
        if self.positions.len() == self.words.len() {
            let mut pos = self.positions[index] as usize;
            let mut row = 4usize;
            while pos > 12 {
                pos -= 12;
                row += 1;
            }
            let mut k = 0usize;
            if row < self.row_texts.len() {
                let mut bytes = self.row_texts[row].clone().into_bytes();
                bytes.resize(20, b' ');
                while k < word_len {
                    if pos >= 12 {
                        break;
                    }
                    bytes[pos + 7] = b'.';
                    k += 1;
                    pos += 1;
                }
                self.row_texts[row] = String::from_utf8_lossy(&bytes).into_owned();
            }
            let next = row + 1;
            if next < self.row_texts.len()
                && self.row_continue.get(next).copied().unwrap_or(false)
                && k < word_len
            {
                let mut bytes = self.row_texts[next].clone().into_bytes();
                bytes.resize(20, b' ');
                let mut j = 7usize;
                while k < word_len {
                    bytes[j] = b'.';
                    k += 1;
                    j += 1;
                }
                self.row_texts[next] = String::from_utf8_lossy(&bytes).into_owned();
            }
            // 位置テーブルの左シフト + 末尾 0x198
            let n = self.positions.len();
            for i in index..n - 1 {
                self.positions[i] = self.positions[i + 1];
            }
            self.positions[n - 1] = 0x198;
        }
        let removed_word = self.words.remove(index);
        if index < self.password_index {
            self.password_index -= 1;
        }
        self.removed.clear();
        TrickOutcome::DudRemoved(removed_word)
    }

    /// ブラケット選択時の原典ハンドラ (`f3blk_00640000_o2.cpp:23588-23608`)。
    ///
    /// - 未回復 (`!allowance_replenished`) かつ `rng.below(4) == 0` (25%) で
    ///   試行回数を最大値へ回復し `allowance_replenished = true` にする。
    /// - それ以外は `bracket_trick` (`FUN_006407d0`) でダッド単語を 1 件除去する。
    pub fn activate_bracket(&mut self, rng: &mut impl UiRng) -> TrickOutcome {
        if self.state != HackState::Active {
            return TrickOutcome::NoDuds;
        }
        if !self.allowance_replenished && rng.below(4) == 0 {
            self.attempts_left = self.attempts_total;
            self.allowance_replenished = true;
            return TrickOutcome::AllowanceReplenished;
        }
        self.bracket_trick(rng)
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

/// 文字表示の入力間隔 (ms/文字)。ハッキングメニュー生成処理の規則:
/// レート設定が正のときだけ設定され、値は
/// `round_mul((float)(基準値 / (float)rate), 1.0)` を下限 1 で丸めたもの。
/// レートが 0 以下のときはフィールドを触らない (None)。
/// 基準値は未確定のバイナリ定数で seam 供給 (既定は未証明)。
pub fn input_char_ms(settings: &UiSettings) -> Option<u32> {
    input_char_ms_with_seams(settings, WordCountSeams::default())
}

/// seam 供給版の入力間隔。
pub fn input_char_ms_with_seams(settings: &UiSettings, seams: WordCountSeams) -> Option<u32> {
    let rate = settings.get_int("iHackingInputRate");
    if rate > 0 {
        let interval = conv::round_mul((seams.input_interval_base / rate as f64) as f32, 1.0);
        let interval = interval as u32;
        Some(if interval < 1 { 1 } else { interval })
    } else {
        None
    }
}

/// ハッキングメニュー生成のホスト側操作 (タイル・メニュー実体への
/// 作用)。生成シーケンスの順序と分岐は `build_hacking_menu` が持ち、
/// 実体への作用はこの trait 越しに行う (seam)。
pub trait HackingMenuHost {
    /// 旧メニュー (同種) があれば破棄する。
    fn destroy_previous_menu(&mut self);
    /// 大域の不透明度を取得する。
    fn global_opacity(&mut self) -> f32;
    /// 画面色を適用する (alternate = フォームフラグ bit2 による切替側)。
    fn apply_screen_color(&mut self, alternate: bool);
    /// 対象フォームのフラグ bit2。
    fn form_flag_bit2(&mut self) -> bool;
    /// ルートタイルからメニュー実体が得られたか。
    fn menu_present(&mut self) -> bool;
    /// メニュー種別がハッキングメニューと一致するか。
    fn menu_type_matches(&mut self) -> bool;
    /// 種別不一致時に参照が残っているか (破棄判定)。
    fn menu_refs_present(&mut self) -> bool;
    /// メニュー実体を破棄する。
    fn destroy_menu(&mut self);
    /// 8 タイル全てが非 null か。
    fn tiles_all_present(&mut self) -> bool;
    /// ルートタイルの不透明度特性値。
    fn root_opacity_trait(&mut self) -> f32;
    /// ルートタイルへ不透明度を設定する。
    fn set_root_opacity(&mut self, opacity: f32);
    /// タイル[6][7] へ見出しラベルを設定する。
    fn set_header_labels(&mut self);
    /// プレイヤー検査の結果 (2 で特殊分岐)。
    fn player_check(&mut self) -> i32;
    /// 大域ラベルポインタへラベル文字列を代入する (タイル取得の前に行う)。
    fn set_global_label_pointers(&mut self);
    /// 特殊分岐: ルートタイルへ特性 0x1006 = 1.0 を設定する。
    fn set_special_root_trait(&mut self);
    /// 特殊分岐: 件数フィールドへ 4 を代入する。
    fn set_special_word_count(&mut self);
    /// 特殊分岐: タイル[4] の表示特性を 0 にする。
    fn hide_special_tile(&mut self);
    /// 通常分岐: ルートタイルへ特性 0x1004 のラベルを設定する
    /// (単語選択の後、ラベル対抽出の前に行う)。
    fn set_root_input_label(&mut self);
    /// 対象からの単語長 (生値)。フォームが無い場合は呼ばれない。
    fn word_length_for_ref(&mut self) -> i32;
    /// 対象フォームが存在するか。
    fn form_present(&mut self) -> bool;
    /// 入力バインド結果 (bool フィールドへ格納)。
    fn input_binding(&mut self) -> bool;
    /// プレイヤーの対象スキル値 (AV 0x28)。
    fn player_skill(&mut self) -> f32;
    /// スキル書換えフック (効果 0x1e の適用後の値を返す)。
    fn rewrite_skill(&mut self, skill: f32) -> f32;
    /// ティア最低スキル (単語数式の current)。
    fn tier_min_skill(&mut self) -> f32;
    /// 単語選択を実行する (count は単語数式の結果)。
    fn run_word_selection(&mut self, count: u32);
    /// 入力ラベル対 (可視/ラベル) を設定する。
    fn set_input_label_pair(&mut self);
    /// 初期化オブジェクト生成の基底値と刻み幅。
    fn entry_base_step(&mut self) -> (i32, i32);
    /// 初期化オブジェクトを 1 個生成する (値とフラグ)。
    fn create_entry_object(&mut self, value: i32, flag: bool);
    /// refresh を呼ぶ。
    fn refresh(&mut self);
    /// 仕上げ手続きを呼ぶ。
    fn finish(&mut self);
}

/// メニュー生成の結果 (生成された場合のみ)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HackingMenuBuild {
    /// 単語長 (特殊分岐では未設定 = None)。
    pub word_length: Option<u32>,
    /// 入力間隔 (レートが正の場合のみ設定される)。
    pub input_interval_ms: Option<u32>,
    /// 入力バインド結果。
    pub input_bound: bool,
    /// 特殊分岐 (フォームあり、かつプレイヤー検査 == 2) だったか。
    pub special: bool,
}

/// ハッキングメニューの生成・初期化全体。原典の文順:
///
/// 旧メニュー破棄 → 不透明度取得 → 画面色 (フォームフラグ bit2 で切替)
/// → 大域ラベルポインタ代入 → ルートタイル/メニュー取得 → 種別検査
/// → 8 タイル検査 →
/// 不透明度特性が 6006.0 または 102.0 (double) のときだけ不透明度設定
/// → タイル[6][7] ラベル → フォームがあり、かつプレイヤー検査 == 2
/// なら特殊分岐 (ルートタイル特性 0x1006 = 1.0、件数フィールド = 4、
/// タイル[4] 非表示) → それ以外は
/// 単語長 (上限 12)・入力バインド・スキル書換え・単語数・単語選択・
/// ルートタイル特性 0x1004 ラベル・ラベル対・入力間隔・
/// 初期化オブジェクト 13 個 →
/// refresh → 仕上げ → ルートタイルを返す。
/// 種別不一致で参照があれば破棄して失敗 (None)。
pub fn build_hacking_menu(
    host: &mut impl HackingMenuHost,
    settings: &UiSettings,
    seams: WordCountSeams,
) -> Option<HackingMenuBuild> {
    host.destroy_previous_menu();
    let opacity = host.global_opacity();
    host.apply_screen_color(false);
    if host.form_flag_bit2() {
        host.apply_screen_color(true);
    }
    host.set_global_label_pointers();
    if !host.menu_present() {
        return None;
    }
    if !host.menu_type_matches() {
        if host.menu_refs_present() {
            host.destroy_menu();
        }
        return None;
    }
    if !host.tiles_all_present() {
        return None;
    }
    let trait_value = host.root_opacity_trait();
    if trait_value == 6006.0 || trait_value as f64 == 102.0 {
        host.set_root_opacity(opacity);
    }
    host.set_header_labels();
    let mut build = HackingMenuBuild {
        word_length: None,
        input_interval_ms: None,
        input_bound: false,
        special: false,
    };
    if host.form_present() && host.player_check() == 2 {
        build.special = true;
        host.set_special_root_trait();
        host.set_special_word_count();
        host.hide_special_tile();
    } else {
        let raw = if host.form_present() {
            host.word_length_for_ref() as u32
        } else {
            12
        };
        let word_length = if raw <= 12 { raw } else { 12 };
        build.word_length = Some(word_length);
        build.input_bound = host.input_binding();
        let raw_skill = host.player_skill();
        let skill = host.rewrite_skill(raw_skill);
        let count = word_count_with_seams(skill, host.tier_min_skill(), settings, seams);
        host.run_word_selection(count);
        host.set_root_input_label();
        host.set_input_label_pair();
        build.input_interval_ms = input_char_ms_with_seams(settings, seams);
        let (base, step) = host.entry_base_step();
        let offsets = [0, 2, 4, 6, 7, 9, 10, 11, 12, 13, 14, 15, 17];
        let flags = [
            false, true, false, true, true, false, false, false, false, false, false, false, true,
        ];
        for (off, flag) in offsets.iter().zip(flags.iter()) {
            host.create_entry_object(base + step * off, *flag);
        }
    }
    host.refresh();
    host.finish();
    Some(build)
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
        // A = 100 -> 除数 0 の ratio (double 定数 0.5、バイナリ実測で確定)
        assert_eq!(word_count(0.0, 100.0, &s), 13);
        // 精度判別 (バイナリの格納幅トレースで固定。旧 f64 形では
        // 90,0 -> 6 / 120,0 -> 3 になり落ちる):
        assert_eq!(word_count(90.0, 0.0, &s), 7);
        assert_eq!(word_count(120.0, 0.0, &s), 2);
        // ratio の拡張精度計算でのみ -6.0 に着地して 20 になる
        // (純 f32 形では 0、f64 形でも 0 になる判別ケース)
        assert_eq!(word_count(120.0, 50.0, &s), 20);
        // 判別: science=150, A=0 は符号なし変換 + >20 クランプで 20
        assert_eq!(word_count(150.0, 0.0, &s), 20);
    }

    #[test]
    fn attempts_matrix_recursion() {
        // 空行列 -> 0 (lowest == 0xff)
        assert_eq!(attempts_for_matrix(&[]), 0);
        // 1 単語: 行は [0xff] で distinct 0 -> lowest 0 -> 1
        assert_eq!(attempts_for(&["ABLE".to_string()]), 1);
        // 全行 distinct <= 2 の行列は lowest+1
        let words: Vec<String> = ["ABLE", "BAKE", "CAKE", "DALE"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let m = likeness_matrix(&words);
        assert_eq!(attempts_for_matrix(&m), attempts_for(&words));
        // セッションの試行回数は max(4, 生値) (呼び出し側クランプ)
        let sess = HackingSession::new(words, 0);
        assert_eq!(sess.attempts_total, 4);
    }

    #[test]
    fn select_words_canon_rules() {
        use crate::rng::ScriptedRng;
        // 全て likeness > 0 の候補なら初回窓 (ahead=0) で埋まる
        let cands = ["AAAA", "AAAB", "AABA", "ABAA", "BAAA"];
        let mut rng = ScriptedRng::new(&[0; 4096]);
        let mut t0 = 0u32;
        let mut tick = move || {
            t0 += 1;
            t0
        };
        let sel = select_words(&cands, 3, 4, &mut rng, &mut tick);
        assert_eq!(sel.words.len(), 3);
        assert!(sel.password_index < 3);
        assert_eq!(sel.dimension, sel.capacity);
        assert!(sel.dimension >= 4);
        // 候補が 1 件しかなければ埋まらず打ち切られる (強制埋めなし)。
        // 時間窓は tick が進むモックで有限にする。
        let mut rng = ScriptedRng::new(&[0; 65536]);
        let mut t = 0u32;
        let mut tick2 = move || {
            t += 60;
            t
        };
        let sel2 = select_words(&["AAAA"], 3, 4, &mut rng, &mut tick2);
        assert!(sel2.words.len() < 3);
    }

    #[test]
    fn shuffle_list_matches_canon_shell_sort() {
        use crate::rng::ScriptedRng;
        // golden は正典アルゴリズム (シェルソート + 引数を無視して
        // below(2) を引くランダム比較子) の独立シミュレーションから
        // 作った値で、実装の出力から逆算したものではない。
        // 固定流 v_k = (37k + 11) % 100、below(2) = v_k % 2。
        let stream: Vec<u32> = (0..128).map(|k| (37 * k + 11) % 100).collect();
        // 8 要素 (gap は 1 のみ): 正典形は 13 回抽選してこの置換になる。
        // 旧 Fisher-Yates 形では同じ流で [E,F,A,H,C,B,G,D] (7 回抽選)
        // となり、置換も抽選回数も一致しない。
        let mut items: Vec<&str> = vec!["A", "B", "C", "D", "E", "F", "G", "H"];
        let mut rng = ScriptedRng::new(&stream);
        shuffle_list(&mut items, &mut rng);
        assert_eq!(items, vec!["A", "C", "D", "E", "F", "G", "H", "B"]);
        // 12 要素 (limit = 1 で gap 列 4 -> 1): 正典形は 31 回抽選。
        // 旧形では [I,B,C,G,A,H,J,D,K,F,E,L] (11 回抽選) になる。
        let mut items12: Vec<&str> = (0..12)
            .map(|i| ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"][i])
            .collect();
        let mut rng = ScriptedRng::new(&stream);
        shuffle_list(&mut items12, &mut rng);
        assert_eq!(
            items12,
            vec!["F", "A", "H", "E", "J", "K", "L", "I", "B", "G", "D", "C"]
        );
        // 要素 0/1 では抽選 0 回 (RNG 流を消費しない)。
        let mut one: Vec<&str> = vec!["X"];
        let mut rng = ScriptedRng::new(&stream);
        shuffle_list(&mut one, &mut rng);
        assert_eq!(one, vec!["X"]);
        assert_eq!(rng.next_u32(), stream[0]);
        let mut none: Vec<&str> = Vec::new();
        let mut rng = ScriptedRng::new(&stream);
        shuffle_list(&mut none, &mut rng);
        assert!(none.is_empty());
        assert_eq!(rng.next_u32(), stream[0]);
    }

    #[test]
    fn select_words_canon_order_and_shuffle() {
        use crate::rng::ScriptedRng;
        // golden は正典形 (ヘッド挿入の逆順リスト + ランダム比較子つき
        // シェルソート) の独立シミュレーション由来。固定流
        // v_k = (53k + 7) % 251、tick は呼出ごとに +1。
        // 旧形 (正順リスト + Fisher-Yates) では同じ流・同じ tick で
        // words = [BAAA, AAAB, AAAA]、password_index = 1 となり、
        // 選択集合・順序・パスワード位置の全てが食い違う。
        let stream: Vec<u32> = (0..512).map(|k| (53 * k + 7) % 251).collect();
        let cands = ["AAAA", "AAAB", "AABA", "ABAA", "BAAA", "CCCC"];
        let mut rng = ScriptedRng::new(&stream);
        let mut t0 = 0u32;
        let mut tick = move || {
            t0 += 1;
            t0
        };
        let sel = select_words(&cands, 3, 4, &mut rng, &mut tick);
        assert_eq!(sel.words, vec!["AAAA", "ABAA", "BAAA"]);
        assert_eq!(sel.password_index, 0);
        assert_eq!(sel.words[sel.password_index], "AAAA");
    }

    #[test]
    fn bracket_trick_removes_dud_only() {
        use crate::rng::ScriptedRng;
        let words: Vec<String> = ["ABLE", "BAKE", "CAKE", "DALE"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut sess = HackingSession::new(words, 2);
        let mut row4 = String::from("0123456789ABCDEFGHIJ");
        row4.truncate(20);
        let mut rows = vec![String::new(); 8];
        rows[4] = row4.clone();
        rows[5] = row4;
        sess.set_display_layout(vec![0, 12, 24, 36], rows, vec![false, false, false, false, false, true, false, false]);
        // 抽選: 2 (=パスワード CAKE) を引いて再抽選、次に 1 (BAKE)
        let mut rng = ScriptedRng::new(&[2, 1]);
        let out = sess.bracket_trick(&mut rng);
        assert_eq!(out, TrickOutcome::DudRemoved("BAKE".to_string()));
        assert_eq!(sess.words.len(), 3);
        assert_eq!(sess.password(), "CAKE");
        // 位置テーブルは左シフト + 末尾 0x198
        assert_eq!(sess.positions, vec![0, 24, 36, 0x198]);
        // BAKE は位置 12 -> 行 4 のまま pos 12? (12>12 でないので pos=12)
        // pos+7=19 からは pos>=12 で即打ち切りのため行 4 は不変、
        // 次行継続も k=0 < 4 で text[7..11] が '.' になる
        assert_eq!(sess.row_texts[5].as_bytes()[7], b'.');
        assert_eq!(sess.attempts_left, sess.attempts_total);
    }

    #[test]
    fn input_interval_rules() {
        let s = settings();
        // rate = 20 (既定): round(1000/20) = 50
        assert_eq!(input_char_ms(&s), Some(50));
    }

    #[derive(Default)]
    struct FakeHost {
        log: Vec<String>,
        player_check_result: i32,
        form_absent: bool,
        opacity_trait: f32,
        selection_count: Option<u32>,
        entries: Vec<(i32, bool)>,
    }

    impl HackingMenuHost for FakeHost {
        fn destroy_previous_menu(&mut self) {
            self.log.push("destroy_prev".into());
        }
        fn global_opacity(&mut self) -> f32 {
            0.75
        }
        fn apply_screen_color(&mut self, alternate: bool) {
            self.log.push(format!("color:{alternate}"));
        }
        fn form_flag_bit2(&mut self) -> bool {
            true
        }
        fn menu_present(&mut self) -> bool {
            true
        }
        fn menu_type_matches(&mut self) -> bool {
            true
        }
        fn menu_refs_present(&mut self) -> bool {
            false
        }
        fn destroy_menu(&mut self) {
            self.log.push("destroy".into());
        }
        fn tiles_all_present(&mut self) -> bool {
            true
        }
        fn root_opacity_trait(&mut self) -> f32 {
            self.opacity_trait
        }
        fn set_root_opacity(&mut self, opacity: f32) {
            self.log.push(format!("opacity:{opacity}"));
        }
        fn set_header_labels(&mut self) {
            self.log.push("headers".into());
        }
        fn player_check(&mut self) -> i32 {
            self.player_check_result
        }
        fn set_global_label_pointers(&mut self) {
            self.log.push("globalptrs".into());
        }
        fn set_special_root_trait(&mut self) {
            self.log.push("specialtrait".into());
        }
        fn set_special_word_count(&mut self) {
            self.log.push("specialcount".into());
        }
        fn hide_special_tile(&mut self) {
            self.log.push("hide4".into());
        }
        fn set_root_input_label(&mut self) {
            self.log.push("rootlabel".into());
        }
        fn word_length_for_ref(&mut self) -> i32 {
            99
        }
        fn form_present(&mut self) -> bool {
            !self.form_absent
        }
        fn input_binding(&mut self) -> bool {
            true
        }
        fn player_skill(&mut self) -> f32 {
            150.0
        }
        fn rewrite_skill(&mut self, skill: f32) -> f32 {
            skill
        }
        fn tier_min_skill(&mut self) -> f32 {
            0.0
        }
        fn run_word_selection(&mut self, count: u32) {
            self.selection_count = Some(count);
        }
        fn set_input_label_pair(&mut self) {
            self.log.push("labelpair".into());
        }
        fn entry_base_step(&mut self) -> (i32, i32) {
            (0, 30)
        }
        fn create_entry_object(&mut self, value: i32, flag: bool) {
            self.entries.push((value, flag));
        }
        fn refresh(&mut self) {
            self.log.push("refresh".into());
        }
        fn finish(&mut self) {
            self.log.push("finish".into());
        }
    }

    #[test]
    fn menu_build_sequence() {
        let s = settings();
        let mut host = FakeHost {
            opacity_trait: 6006.0,
            ..Default::default()
        };
        let build = build_hacking_menu(&mut host, &s, WordCountSeams::default()).unwrap();
        // 単語長は上限 12、単語数は science=150 で 20 (判別ケース)
        assert_eq!(build.word_length, Some(12));
        assert_eq!(host.selection_count, Some(20));
        assert_eq!(build.input_interval_ms, Some(50));
        // 初期化オブジェクト 13 個: 刻み {0,2,4,6,7,9,10,11,12,13,14,15,17}
        assert_eq!(host.entries.len(), 13);
        assert_eq!(host.entries[0], (0, false));
        assert_eq!(host.entries[1], (60, true));
        assert_eq!(host.entries[12], (510, true));
        // 不透明度特性 6006.0 のため設定が走り、refresh→finish の順で終わる
        assert!(host.log.iter().any(|l| l == "opacity:0.75"));
        assert_eq!(host.log[host.log.len() - 2], "refresh");
        assert_eq!(host.log[host.log.len() - 1], "finish");
        // 大域ラベルポインタは色切替の後 (タイル取得前)、ルートラベルは
        // ラベル対の前に置かれる
        let pos = |log: &[String], name: &str| log.iter().position(|l| l == name).unwrap();
        assert!(pos(&host.log, "color:true") < pos(&host.log, "globalptrs"));
        assert!(pos(&host.log, "rootlabel") < pos(&host.log, "labelpair"));
        // 特殊分岐: 選択も初期化オブジェクトも無く、特性設定と件数代入が走る
        let mut host2 = FakeHost {
            player_check_result: 2,
            ..Default::default()
        };
        let build2 = build_hacking_menu(&mut host2, &s, WordCountSeams::default()).unwrap();
        assert!(build2.special);
        assert_eq!(host2.selection_count, None);
        assert!(host2.entries.is_empty());
        assert!(host2.log.iter().any(|l| l == "specialtrait"));
        assert!(host2.log.iter().any(|l| l == "specialcount"));
        assert!(host2.log.iter().any(|l| l == "hide4"));
        // フォームが無ければ検査結果が 2 でも特殊分岐に入らない
        let mut host3 = FakeHost {
            player_check_result: 2,
            form_absent: true,
            ..Default::default()
        };
        let build3 = build_hacking_menu(&mut host3, &s, WordCountSeams::default()).unwrap();
        assert!(!build3.special);
        assert_eq!(host3.selection_count, Some(20));
        assert!(!host3.log.iter().any(|l| l == "hide4"));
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
        // 空白区切りトークン単位で読む (行という概念は無い)
        let words = parse_dictionary(b"ABLE BAKE CAKE DALE");
        assert_eq!(words, vec!["ABLE", "BAKE", "CAKE", "DALE"]);
        assert_eq!(candidates_of_length(&words, 4).len(), 4);
        assert_eq!(candidates_of_length(&words, 5).len(), 0);
        // 末尾の空白でもトークンは確定し、連続する空白の空トークンは捨てる
        let words2 = parse_dictionary(b"ABLE  BAKE ");
        assert_eq!(words2, vec!["ABLE", "BAKE"]);
        // 改行は区切りではなく通常バイトとしてトークンに含まれる
        let words3 = parse_dictionary(b"ABLE\nBAKE CAKE");
        assert_eq!(words3.len(), 2);
        assert_eq!(candidates_of_length(&words3, 4), vec!["CAKE"]);
        // 31 バイトを超えるトークンは 31 バイト単位に分割される
        let long = format!("{} {}", "A".repeat(35), "BAKE");
        let words4 = parse_dictionary(long.as_bytes());
        assert_eq!(words4.len(), 3);
        assert_eq!(words4[0].len(), 31);
        assert_eq!(words4[1], "AAAA");
        assert_eq!(words4[2], "BAKE");
        // 空入力・区切りのみの入力は 0 件
        assert!(parse_dictionary(b"").is_empty());
        assert!(parse_dictionary(b" ").is_empty());
    }
}
