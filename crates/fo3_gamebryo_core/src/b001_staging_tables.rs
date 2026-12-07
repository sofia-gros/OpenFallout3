//! B001 ドラフト: ステージング領域の純粋な振り分け・表引きの行。
//!
//! いずれも原典の switch 表をそのまま写したもので、
//! 既定値とフォールスルーの有無まで含めて一致させる。

/// フォーム種別から内部値を読むオフセット先を選ぶ関数:
/// null なら -1。種別 0x28→+0xc8, 0x18→+0x158, 0x1a→+0x150,
/// 0x2f→+0xa0, 0x1d→+0x90 の値を返し、それ以外は -1。
/// fields はオブジェクトの i32 フィールド列 (バイトオフセット/4)。
pub fn form_type_field_value(fields: Option<&[i32]>, form_type: u8) -> i32 {
    let fields = match fields {
        Some(f) => f,
        None => return -1,
    };
    match form_type {
        0x28 => fields[0xc8 / 4],
        0x18 => fields[0x158 / 4],
        0x1a => fields[0x150 / 4],
        0x2f => fields[0xa0 / 4],
        0x1d => fields[0x90 / 4],
        _ => -1,
    }
}

/// オブジェクトの種別バイト (+4) からデータポインタのオフセットを返す:
/// 0x15→+0x70, 0x16→なし, 0x17→+0x70, 0x18/0x19/0x1a→なし,
/// 0x1c→+0x70, 0x1b→+0x84。それ以外と、前段の有効性チェックが
/// false の場合は 0 (None)。
pub fn object_data_offset(object: Option<&[u8]>, valid: bool) -> Option<usize> {
    let object = object?;
    if !valid {
        return None;
    }
    match object[4] {
        0x15 | 0x17 | 0x1c => Some(0x70),
        0x1b => Some(0x84),
        _ => None,
    }
}

/// 同種のオフセット振り分け (別関数): 種別 0x28→+0x94, 0x18→+0x68,
/// 0x2a/0x2b→+0xb0。null や不一致では 0 (None)。
pub fn object_data_offset_b(form_type: Option<u8>) -> Option<usize> {
    match form_type? {
        0x28 => Some(0x94),
        0x18 => Some(0x68),
        0x2a | 0x2b => Some(0xb0),
        _ => None,
    }
}

/// フォームフィルタ: フォーム種別と内部値 (form_type_field_value の結果) と
/// フラグから 1 ビットを取り出す。
/// 40/41→bit0, 24→bit1, 47→内部値 10→bit5, 11→bit6, 12→bit4, 13→bit2,
/// 25→bit3, 31/50→bit10、それ以外は 0。
pub fn form_filter_bit(form_type: u8, inner_value: i32, flags: u32) -> u8 {
    let bit = |n: u32| ((flags >> n) & 1) as u8;
    match form_type {
        40 | 41 => bit(0),
        24 => bit(1),
        47 => match inner_value {
            10 => bit(5),
            11 => bit(6),
            12 => bit(4),
            13 => bit(2),
            _ => 0,
        },
        25 => bit(3),
        31 | 50 => bit(10),
        _ => 0,
    }
}

/// 種別からカテゴリ番号への変換表: 既定は 4。
/// 0/10/19→0, 2/18→1, 4→2, 3/24→3, 16/17/22/23/25/28/29→9,
/// 9/12/30/31→5, 6/7→6, 8→8, 1→7, 5/11/13/14/15/20/21/26/27→4。
pub fn category_for_type(value: u32) -> u32 {
    match value {
        0 | 10 | 19 => 0,
        2 | 18 => 1,
        4 => 2,
        3 | 24 => 3,
        16 | 17 | 22 | 23 | 25 | 28 | 29 => 9,
        9 | 12 | 30 | 31 => 5,
        6 | 7 => 6,
        8 => 8,
        1 => 7,
        _ => 4,
    }
}

/// 種別から小さいカテゴリ番号への変換表: 既定は 16。
/// 引数が 12 を超えたら即 16。0→0, 1→1, 2→2, 3/4→3, 5/6/7→4,
/// 8→5, 9→6, 10→7, 11→8, 12→16 (switch の外)。
pub fn small_category_for_type(value: u32) -> u32 {
    if value > 12 {
        return 16;
    }
    match value {
        0 => 0,
        1 => 1,
        2 => 2,
        3 | 4 => 3,
        5 | 6 | 7 => 4,
        8 => 5,
        9 => 6,
        10 => 7,
        11 => 8,
        _ => 16,
    }
}

/// 値が集合 {18,19,20,52,58,59,60,61} に含まれるか。
pub fn is_in_special_set(value: u32) -> bool {
    matches!(value, 18 | 19 | 20 | 52 | 58 | 59 | 60 | 61)
}

/// 文字コード変換: コード 0→+5, 1→+12, 2→+32, 3→+0, 4→+25, 5→+46。
/// それ以外は 0。引数の文字は符号付きバイトとして扱う。
pub fn char_code_offset(code: i32, ch: i8) -> i32 {
    match code {
        0 => ch as i32 + 5,
        1 => ch as i32 + 12,
        2 => ch as i32 + 32,
        3 => ch as i32,
        4 => ch as i32 + 25,
        5 => ch as i32 + 46,
        _ => 0,
    }
}

/// 状態値が集合 {18..36 のうち 26, 30 を除く} に含まれるか。
/// 対象: 18,19,20,21,22,23,24,25,27,28,29,31,32,33,34,35,36。
pub fn state_in_range_set(value: u32) -> bool {
    matches!(value, 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 27 | 28 | 29 | 31 | 32 | 33 | 34 | 35 | 36)
}

/// 参照ノードのカテゴリ判定: ノードが null、または解決したフォームが
/// null なら 0。フォームの基底種別で 0x15/0x1c/0x20/0x21→1,
/// 0x1b/0x27→2, 0x2a/0x2b→3, 0x18/0x1a/0x28/0x29→4,
/// 0x1d/0x1f/0x2e/0x32→5、それ以外→6。
pub fn reference_node_category(has_node: bool, base_form_type: Option<u8>) -> i32 {
    if !has_node {
        return 0;
    }
    match base_form_type {
        None => 0,
        Some(t) => match t {
            0x15 | 0x1c | 0x20 | 0x21 => 1,
            0x1b | 0x27 => 2,
            0x2a | 0x2b => 3,
            0x18 | 0x1a | 0x28 | 0x29 => 4,
            0x1d | 0x1f | 0x2e | 0x32 => 5,
            _ => 6,
        },
    }
}

/// 条件関数 (戦闘状態系): 結果は先に 0.0 へ初期化される。
/// 対象が存在しチェックが通れば、状態値のフォールスルーで加算する:
/// 10→+1, 9→+1, 8/7→(合流して) +1, 6→+1。
/// つまり状態 10 は +4、9 は +3、8/7 は +2、6 は +1、それ以外は +0。
/// 条件を満たし、かつ表示フラグが立っていれば true を返す。
pub fn condition_state_score(state: Option<u32>, passes_check: bool, print_flag: bool, result: &mut f64) -> bool {
    // 原典の double* 出力引数は入口で無条件に 0 へ初期化される
    *result = 0.0;
    if let Some(state) = state {
        if passes_check {
            // 原典は switch のフォールスルーで加算する (表示経路でなくても書かれる)
            match state {
                10 => *result += 4.0,
                9 => *result += 3.0,
                8 | 7 => *result += 2.0,
                6 => *result += 1.0,
                _ => {}
            }
            if print_flag {
                return true;
            }
        }
    }
    false
}

/// 条件関数 (アクター状態系): 状態 5→+4 相当のフォールスルー加算
/// (5→+1, 4→+1, 3/2→+1, 1→+1)。構造は condition_state_score と同一で
/// 状態表だけが異なる (別関数であることはバイナリの別エントリで確認済み)。
pub fn condition_actor_state_score(state: Option<u32>, is_actor: bool, print_flag: bool, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some(state) = state {
        if is_actor {
            match state {
                5 => *result += 4.0,
                4 => *result += 3.0,
                3 | 2 => *result += 2.0,
                1 => *result += 1.0,
                _ => {}
            }
            if print_flag {
                return true;
            }
        }
    }
    false
}

/// 条件関数 (プロセスモード系): 結果は先に 0。
/// アクターであり、プロセスへのキャストが成功した場合のみ
/// モード 0/5/6→0、3/4→1 を設定する。
/// 表示フラグが立っていれば (キャスト成否に関わらず) true。
pub fn condition_process_mode(mode: Option<u32>, is_actor: bool, print_flag: bool, result: &mut f64) -> bool {
    *result = 0.0;
    if is_actor {
        if let Some(mode) = mode {
            match mode {
                0 | 5 | 6 => *result = 0.0,
                3 | 4 => *result = 1.0,
                _ => {}
            }
        }
        if print_flag {
            return true;
        }
    }
    false
}

/// 曜日条件: 現在曜日 (0..6) を取得し、previous なら 1 引いて
/// 負なら 6 へ巻き戻す。selector 0..6 は曜日一致、7 は平日 (日・土でない)、
/// 8 は週末、9 は月水金、10 は火木。それ以外は false。
pub fn weekday_condition(current_day: i8, previous: bool, selector: u32) -> bool {
    let mut day = current_day;
    if previous {
        day -= 1;
        if day < 0 {
            day = 6;
        }
    }
    match selector {
        0..=6 => day == selector as i8,
        7 => day != 0 && day != 6,
        8 => day == 0 || day == 6,
        9 => day == 1 || day == 3 || day == 5,
        10 => day == 2 || day == 4,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_type_field_offsets() {
        let mut fields = vec![0i32; 0x158 / 4 + 1];
        fields[0xc8 / 4] = 11;
        fields[0x158 / 4] = 22;
        fields[0x90 / 4] = 33;
        assert_eq!(form_type_field_value(Some(&fields), 0x28), 11);
        assert_eq!(form_type_field_value(Some(&fields), 0x18), 22);
        assert_eq!(form_type_field_value(Some(&fields), 0x1d), 33);
        assert_eq!(form_type_field_value(Some(&fields), 0x99), -1);
        assert_eq!(form_type_field_value(None, 0x28), -1);
    }

    #[test]
    fn object_offsets() {
        let mut obj = vec![0u8; 8];
        obj[4] = 0x1b;
        assert_eq!(object_data_offset(Some(&obj), true), Some(0x84));
        assert_eq!(object_data_offset(Some(&obj), false), None);
        obj[4] = 0x16;
        assert_eq!(object_data_offset(Some(&obj), true), None);
        assert_eq!(object_data_offset_b(Some(0x2a)), Some(0xb0));
        assert_eq!(object_data_offset_b(None), None);
    }

    #[test]
    fn filter_bits() {
        assert_eq!(form_filter_bit(40, 0, 0b1), 1);
        assert_eq!(form_filter_bit(24, 0, 0b10), 1);
        assert_eq!(form_filter_bit(47, 11, 1 << 6), 1);
        assert_eq!(form_filter_bit(47, 99, 0xffff), 0);
        assert_eq!(form_filter_bit(31, 0, 1 << 10), 1);
        assert_eq!(form_filter_bit(1, 0, 0xffff), 0);
    }

    #[test]
    fn category_tables() {
        assert_eq!(category_for_type(19), 0);
        assert_eq!(category_for_type(28), 9);
        assert_eq!(category_for_type(1), 7);
        assert_eq!(category_for_type(200), 4);
        assert_eq!(small_category_for_type(4), 3);
        assert_eq!(small_category_for_type(12), 16);
        assert_eq!(small_category_for_type(13), 16);
        assert_eq!(small_category_for_type(11), 8);
    }

    #[test]
    fn sets_and_char_codes() {
        assert!(is_in_special_set(52));
        assert!(!is_in_special_set(51));
        assert_eq!(char_code_offset(2, b'a' as i8), 97 + 32);
        assert_eq!(char_code_offset(9, b'a' as i8), 0);
        assert!(state_in_range_set(27));
        assert!(!state_in_range_set(26));
        assert!(!state_in_range_set(30));
    }

    #[test]
    fn reference_categories() {
        assert_eq!(reference_node_category(false, Some(0x15)), 0);
        assert_eq!(reference_node_category(true, None), 0);
        assert_eq!(reference_node_category(true, Some(0x2b)), 3);
        assert_eq!(reference_node_category(true, Some(0x00)), 6);
    }

    #[test]
    fn condition_fallthrough_scores() {
        let mut r = 99.0;
        assert!(condition_state_score(Some(10), true, true, &mut r));
        assert_eq!(r, 4.0);
        let mut r2 = 99.0;
        assert!(condition_state_score(Some(8), true, true, &mut r2));
        assert_eq!(r2, 2.0);
        let mut r3 = 99.0;
        assert!(!condition_state_score(Some(10), false, true, &mut r3));
        assert_eq!(r3, 0.0); // 入口で無条件に 0 初期化される
        let mut r4 = 99.0;
        assert!(condition_actor_state_score(Some(5), true, true, &mut r4));
        assert_eq!(r4, 4.0);
        let mut r5 = 99.0;
        assert!(condition_process_mode(Some(4), true, true, &mut r5));
        assert_eq!(r5, 1.0);
        let mut r6 = 99.0;
        assert!(!condition_process_mode(Some(4), false, true, &mut r6));
        assert_eq!(r6, 0.0);
    }

    #[test]
    fn condition_scores_written_on_non_print_path() {
        // 表示フラグが無くても double* 出力へスコアが書かれる (原典の無条件代入)
        let mut r = 99.0;
        assert!(!condition_state_score(Some(9), true, false, &mut r));
        assert_eq!(r, 3.0);
        let mut r2 = 99.0;
        assert!(!condition_actor_state_score(Some(3), true, false, &mut r2));
        assert_eq!(r2, 2.0);
        let mut r3 = 99.0;
        assert!(!condition_process_mode(Some(3), true, false, &mut r3));
        assert_eq!(r3, 1.0);
        // 対象が無くても 0 初期化だけは起きる
        let mut r4 = 99.0;
        assert!(!condition_state_score(None, true, false, &mut r4));
        assert_eq!(r4, 0.0);
    }

    #[test]
    fn weekday_rules() {
        assert!(weekday_condition(0, true, 6)); // 前日 = 土曜
        assert!(weekday_condition(3, false, 7));
        assert!(!weekday_condition(0, false, 7));
        assert!(weekday_condition(6, false, 8));
        assert!(weekday_condition(5, false, 9));
        assert!(weekday_condition(4, false, 10));
        assert!(!weekday_condition(4, false, 99));
    }
}
