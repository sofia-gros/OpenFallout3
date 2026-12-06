//! テキストキー追加データの下書き。
//!
//! 時刻と文字列値の組の列を保持する追加データの本体群。読み込みは
//! 基底の読み込みが成功したときだけ要素数ぶん要素読み込みを回し、
//! 等値判定は基底の等値・要素数・各要素の時刻と値の順に比べる。
//! キー列の破棄は末尾から先頭へ逆順に各要素の文字列を解放し、
//! その後ブロック自体を解放して基底の破棄を呼ぶ。

/// 空文字列を指す名前ハンドルのシーム値。実データ表の値は未解決の
/// ため、名前つき定数として切り出す。
pub const EMPTY_NAME_HANDLE: i32 = 0;

/// テキストキー 1 要素（時刻と値）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextKeyEntry {
    /// キーの時刻。
    pub time: f32,
    /// キーの値（文字列ハンドル相当）。
    pub value: i32,
}

/// 文字列実体を持つテキストキー 1 要素。
#[derive(Clone, Debug, PartialEq)]
pub struct TextKeyTextEntry {
    /// キーの時刻。
    pub time: f32,
    /// キーの文字列。
    pub text: String,
}

/// テキストキー追加データの状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextKeyExtraDataState {
    /// 名前ハンドル相当の語（初期化で空ハンドルが入る）。
    pub name_handle: i32,
    /// 要素数。
    pub num_keys: u32,
    /// 要素列。
    pub keys: Vec<TextKeyEntry>,
}

/// ストリーム読み込み本体。基底読み込みが false を返したら即座に
/// false を返し、要素数ぶん要素読み込みフックを順に呼んで true。
pub fn text_key_load_from_stream(
    state: &TextKeyExtraDataState,
    base_load: &mut dyn FnMut() -> bool,
    key_load: &mut dyn FnMut(usize),
) -> bool {
    if !base_load() {
        return false;
    }
    for i in 0..(state.num_keys as usize) {
        key_load(i);
    }
    true
}

/// 初期化本体。名前ハンドルの語へ空ハンドルを代入し、自身を返す。
pub fn text_key_init_name(state: &mut TextKeyExtraDataState) {
    state.name_handle = EMPTY_NAME_HANDLE;
}

/// 生成本体。確保フックが成功したときだけ、基底初期化済みで
/// 要素数 0・要素列なしの状態を返す。失敗時は None。
pub fn create_text_key_extra_data(
    allocated: bool,
    base_init: &mut dyn FnMut(&mut TextKeyExtraDataState),
) -> Option<TextKeyExtraDataState> {
    if !allocated {
        return None;
    }
    let mut state = TextKeyExtraDataState::default();
    base_init(&mut state);
    state.num_keys = 0;
    state.keys = Vec::new();
    Some(state)
}

/// 等値判定本体。対象が無い、基底等値でない、要素数が違う、各要素
/// の時刻または値が違う、のいずれかで false。全て一致で true。
pub fn text_key_is_equal(
    base_equal: bool,
    state: &TextKeyExtraDataState,
    other: Option<&TextKeyExtraDataState>,
) -> bool {
    let other = match other {
        None => return false,
        Some(o) => o,
    };
    if !base_equal {
        return false;
    }
    if state.num_keys != other.num_keys {
        return false;
    }
    for i in 0..(state.num_keys as usize) {
        if state.keys[i].time != other.keys[i].time || state.keys[i].value != other.keys[i].value {
            return false;
        }
    }
    true
}

/// バイナリ読み込み本体。基底読み込み、要素数の読み取り、要素数
/// ぶんの要素読み込みの順に進む。
pub fn text_key_load_binary(
    state: &mut TextKeyExtraDataState,
    base_load: &mut dyn FnMut(),
    read_count: &mut dyn FnMut() -> u32,
    entry_load: &mut dyn FnMut(usize),
) {
    base_load();
    state.num_keys = read_count();
    for i in 0..(state.num_keys as usize) {
        entry_load(i);
    }
}

/// キー列破棄本体。要素を末尾から先頭へ逆順に文字列解放フックへ
/// 渡し、ブロック解放フック、基底破棄フックの順に呼ぶ。要素列が
/// 無い場合はブロック解放を省き基底破棄だけを呼ぶ。
pub fn destroy_text_key_list(
    keys: &[TextKeyTextEntry],
    has_block: bool,
    release_string: &mut dyn FnMut(&TextKeyTextEntry),
    deallocate_block: &mut dyn FnMut(),
    base_destroy: &mut dyn FnMut(),
) {
    if has_block {
        for entry in keys.iter().rev() {
            release_string(entry);
        }
        deallocate_block();
    }
    base_destroy();
}

/// 複製本体。生成フックで複製先を作り、メンバコピーフックへ
/// 処理文脈を渡して複製先を返す。
pub fn clone_text_key_owner<T>(
    create: &mut dyn FnMut() -> T,
    copy_members: &mut dyn FnMut(&mut T),
) -> T {
    let mut clone = create();
    copy_members(&mut clone);
    clone
}

/// 閲覧文字列への書き出し本体。基底書き出し、見出し文字列の追加、
/// 要素数の名前つき値の追加の後、各キーについて時刻文字列と
/// テキスト文字列を作り、`"%s : %s"` 形式で結合したものを
/// テキストキーとして追加する。作業文字列は要素ごとに解放する。
pub fn text_key_write_to_strings(
    keys: &[TextKeyTextEntry],
    num_keys: u32,
    strings: &mut Vec<String>,
    base_write: &mut dyn FnMut(&mut Vec<String>),
    format_header: &mut dyn FnMut() -> String,
    format_count: &mut dyn FnMut(u32) -> String,
    format_time: &mut dyn FnMut(f32) -> String,
    format_text: &mut dyn FnMut(&str) -> String,
    format_entry: &mut dyn FnMut(&str) -> String,
) {
    base_write(strings);
    let header = format_header();
    strings.push(header);
    let count = format_count(num_keys);
    strings.push(count);
    for key in keys.iter() {
        let time_string = format_time(key.time);
        let text_string = format_text(&key.text);
        // 結合バッファの大きさは両文字列長 + 4 で確保される。
        let _buffer_size = time_string.len() + text_string.len() + 4;
        let combined = format!("{} : {}", time_string, text_string);
        let entry = format_entry(&combined);
        strings.push(entry);
        // ここで time_string / text_string / combined は解放される。
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(time: f32, value: i32) -> TextKeyEntry {
        TextKeyEntry { time, value }
    }

    #[test]
    fn load_from_stream_stops_on_base_failure() {
        let state = TextKeyExtraDataState {
            name_handle: 0,
            num_keys: 3,
            keys: vec![entry(0.0, 1), entry(1.0, 2), entry(2.0, 3)],
        };
        let mut calls = 0usize;
        let ok = text_key_load_from_stream(&state, &mut || false, &mut |_| calls += 1);
        assert!(!ok);
        assert_eq!(calls, 0);
        let ok = text_key_load_from_stream(&state, &mut || true, &mut |_| calls += 1);
        assert!(ok);
        assert_eq!(calls, 3);
    }

    #[test]
    fn is_equal_compares_each_key_in_order() {
        let a = TextKeyExtraDataState {
            name_handle: 0,
            num_keys: 2,
            keys: vec![entry(0.5, 7), entry(1.5, 8)],
        };
        let mut b = a.clone();
        assert!(text_key_is_equal(true, &a, Some(&b)));
        b.keys[1].value = 9;
        assert!(!text_key_is_equal(true, &a, Some(&b)));
        assert!(!text_key_is_equal(false, &a, Some(&a)));
        assert!(!text_key_is_equal(true, &a, None));
    }

    #[test]
    fn destroy_releases_strings_in_reverse_order() {
        let keys = vec![
            TextKeyTextEntry { time: 0.0, text: "a".into() },
            TextKeyTextEntry { time: 1.0, text: "b".into() },
            TextKeyTextEntry { time: 2.0, text: "c".into() },
        ];
        let mut order: Vec<String> = Vec::new();
        let mut dealloc = false;
        let mut base = false;
        destroy_text_key_list(
            &keys,
            true,
            &mut |e| order.push(e.text.clone()),
            &mut || dealloc = true,
            &mut || base = true,
        );
        assert_eq!(order, vec!["c".to_string(), "b".to_string(), "a".to_string()]);
        assert!(dealloc && base);
    }

    #[test]
    fn write_to_strings_joins_time_and_text() {
        let keys = vec![TextKeyTextEntry { time: 2.0, text: "hello".into() }];
        let mut out: Vec<String> = Vec::new();
        text_key_write_to_strings(
            &keys,
            1,
            &mut out,
            &mut |_| {},
            &mut || "HDR".to_string(),
            &mut |n| format!("count={}", n),
            &mut |t| format!("Time={}", t),
            &mut |s| format!("Text={}", s),
            &mut |s| format!("TextKey={}", s),
        );
        assert_eq!(
            out,
            vec![
                "HDR".to_string(),
                "count=1".to_string(),
                "TextKey=Time=2 : Text=hello".to_string()
            ]
        );
    }
}
