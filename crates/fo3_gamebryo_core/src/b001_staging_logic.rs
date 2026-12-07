//! B001 ドラフト: ステージング領域のモデル付きロジック行 (前半)。
//!
//! リスト操作・文字列操作・振り分けなど、トレースが完全に追える行を
//! モデル構造の上で実装する。外部呼び出しはイベントで記録する。

/// 追加データリストの要素 (モデル)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraDataNode {
    /// 種別バイト
    pub kind: u8,
    /// 次要素のインデックス
    pub next: Option<usize>,
    /// 破棄されたか
    pub deleted: bool,
}

/// 保持対象の種別集合: これらは除去されない。
pub const EXTRA_KEEP_KINDS: [u8; 9] = [0x2e, 0x38, 0x4f, 0x52, 0x54, 0x58, 0x65, 0x7b, 0x84];

/// 既定要素の全除去: ロックシームを取り、リスト整形シームを呼んだ後、
/// 先頭から辿って保持種別以外を外す。外す際は前要素 (または先頭) を
/// 繋ぎ替え、delete_flag が立っていれば破棄し、種別の存在ビット
/// (index = kind >> 3 が 0x12 未満のとき presence[index] の
/// ビット kind % 8) を落とす。最後にロックを解放する。
pub fn remove_all_default_extra(
    nodes: &mut [ExtraDataNode],
    head: &mut Option<usize>,
    presence: &mut [u32; 0x12],
    delete_flag: bool,
    events: &mut Vec<&'static str>,
) {
    events.push("lock");
    events.push("reshape");
    let mut extra = *head;
    let mut prev: Option<usize> = None;
    while let Some(index) = extra {
        let kind = nodes[index].kind;
        let remove = !EXTRA_KEEP_KINDS.contains(&kind);
        let next = nodes[index].next;
        if remove {
            match prev {
                Some(p) => nodes[p].next = next,
                None => *head = next,
            }
            if delete_flag {
                nodes[index].deleted = true;
            }
            let presence_index = (kind >> 3) as usize;
            if presence_index < 0x12 {
                presence[presence_index] &= !(1u32 << (kind % 8));
            }
        } else {
            prev = Some(index);
        }
        extra = next;
    }
    events.push("unlock");
}

/// 破棄対象のオーナー (モデル): 種別バイトとオフセット 0x18 のメンバハンドルを持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DestroyOwner {
    /// 種別バイト (オフセット 4)
    pub form_type: u8,
    /// オフセット 0x18 のメンバハンドル
    pub member: u32,
}

/// 破棄振り分け: 種別 0x11, 0x3a..0x40, 0x42, 0x43, 0x49 は何もせず即時復帰。
/// 0x39 はメンバ破棄シームをオーナー付きで 1 回呼ぶ。それ以外は一時オブジェクト
/// 経由で、オーナーを渡す第 1 シームと引数なしの第 2 シームをこの順に呼ぶ。
pub fn destroy_by_type<MemberDestroy, TemporaryFirst, TemporarySecond>(
    owner: DestroyOwner,
    destroy_member: &mut MemberDestroy,
    temporary_first: &mut TemporaryFirst,
    temporary_second: &mut TemporarySecond,
) where
    MemberDestroy: FnMut(DestroyOwner),
    TemporaryFirst: FnMut(DestroyOwner),
    TemporarySecond: FnMut(),
{
    match owner.form_type {
        0x11 | 0x3a | 0x3b | 0x3c | 0x3d | 0x3e | 0x3f | 0x40 | 0x42 | 0x43 | 0x49 => {}
        0x39 => destroy_member(owner),
        _ => {
            temporary_first(owner);
            temporary_second();
        }
    }
}

/// アイコン/名前文字列の設定: 引数ペアが両方あり、対象バッファへの
/// ポインタが非 null の場合のみ処理する。
/// バッファ文字列が空でなく先頭が '\\' なら、先頭文字を除去する
/// (1文字ずつ前へ詰める)。その後、設定シームへ渡す。
/// それ以外の場合は既存ポインタを解放し、3フィールドを 0 にする。
/// 戻り値は設定シームへ渡された文字列 (処理しなかった場合は None)。
pub fn set_icon_or_name(
    has_arg_pair: bool,
    buffer: Option<String>,
    existing_ptr: &mut Option<u32>,
    field_a: &mut u32,
    field_b: &mut u32,
    events: &mut Vec<&'static str>,
) -> Option<String> {
    if !has_arg_pair {
        return None;
    }
    match buffer {
        Some(mut text) => {
            if !text.is_empty() && text.starts_with('\\') {
                // 原典は strlen を毎回評価しながら 1 文字ずつ詰める
                let bytes: Vec<char> = text.chars().collect();
                let mut out = String::new();
                for i in 0..bytes.len() - 1 {
                    out.push(bytes[i + 1]);
                }
                text = out;
            }
            events.push("set_string");
            Some(text)
        }
        None => {
            if existing_ptr.is_some() {
                events.push("deallocate");
            }
            *existing_ptr = None;
            *field_a = 0;
            *field_b = 0;
            None
        }
    }
}

/// 6つの文字列フィールドへの振り分け設定イベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StringFieldEvent {
    /// セレクタに対応するフィールドへ文字列を設定した (フィールド番号)
    SetField(usize),
}

/// セレクタ 0..5 でフィールド (0x0c, 0x18, 0x30, 0x3c, 0x48, 0x24) へ
/// 文字列を設定する。それ以外は何もしない。
pub fn set_string_by_selector(selector: u32, _text: &str, events: &mut Vec<StringFieldEvent>) {
    let field = match selector {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 5,
        _ => return,
    };
    events.push(StringFieldEvent::SetField(field));
}

/// 統計設定の振り分けイベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatEvent {
    /// 統計ブロック B8 へ (番号, 値, 1)
    StatsB8(u32, i32),
    /// 統計ブロック 90 の setter へ (番号, 値)
    Stats90(u32, i32),
    /// 統計ブロック 30 へ (番号, 値; 浮動小数変換の有無)
    Stats30(u32, i32, bool),
    /// フィールド B4 へ値を代入した
    AssignFieldB4(i32),
}

/// 統計設定: セレクタ 5..11 は B8 へ同番号で、16 はフィールド代入、
/// 0..4 は 90 の各 setter、21 は 30 の整数版、23 は 30 の浮動小数版。
pub fn set_stat_by_selector(selector: i32, value: i32, events: &mut Vec<StatEvent>) {
    match selector {
        5 | 6 | 7 | 8 | 9 | 10 | 11 => events.push(StatEvent::StatsB8(selector as u32, value)),
        16 => events.push(StatEvent::AssignFieldB4(value)),
        0 | 1 | 2 | 3 => events.push(StatEvent::Stats90(selector as u32, value)),
        4 => events.push(StatEvent::Stats90(4, value)),
        21 => events.push(StatEvent::Stats30(21, value, false)),
        23 => events.push(StatEvent::Stats30(23, value, true)),
        _ => {}
    }
}

/// 名前設定: 大文字小文字を無視した比較で現在の名前と一致すれば
/// false を返して何もしない。一致しなければ新しい名前を設定し true。
/// 原典は作業コピーを作ってから比較する (副作用順序まで同一)。
pub fn set_name_if_changed(current: &str, new_value: &str) -> (bool, String) {
    let copy = new_value.to_string();
    if current.eq_ignore_ascii_case(&copy) {
        (false, current.to_string())
    } else {
        (true, copy)
    }
}

/// UI サウンド種別からサウンド名への対応 (原典の switch):
/// -1 は無音 (None)。36→UIMenuMode, 4→UIMenuFocus,
/// 10/19→UIPopUpMessageGeneral, 3→UIMenuPrevNext, 1→UIMenuOK,
/// 8→UIPopUpQuestNew, 2/20→UIMenuCancel, 21→UILevelUp。
/// 再生時は常に第2引数 0x121 で取得し、再生引数 0。
pub fn ui_sound_name(kind: i32) -> Option<&'static str> {
    match kind {
        -1 => None,
        36 => Some("UIMenuMode"),
        4 => Some("UIMenuFocus"),
        10 | 19 => Some("UIPopUpMessageGeneral"),
        3 => Some("UIMenuPrevNext"),
        1 => Some("UIMenuOK"),
        8 => Some("UIPopUpQuestNew"),
        2 | 20 => Some("UIMenuCancel"),
        21 => Some("UILevelUp"),
        _ => None,
    }
}

/// メッセージ処理イベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageEvent {
    /// 専用ハンドラへ委譲した
    DelegateToHandler,
    /// オブジェクトを解決して適用した
    ResolveAndApply,
}

/// メッセージ処理: タグが期待値と一致しない、または null なら false。
/// アクション 0 は専用ハンドラの結果、1..6 は false、
/// 7 はオブジェクト解決が成功した場合のみ適用結果を返す。
pub fn handle_tagged_message(
    tag_matches: bool,
    action: u32,
    handler_result: bool,
    resolved: Option<bool>,
) -> (bool, Option<MessageEvent>) {
    if !tag_matches {
        return (false, None);
    }
    match action {
        0 => (handler_result, Some(MessageEvent::DelegateToHandler)),
        1 | 2 | 3 | 4 | 5 | 6 => (false, None),
        7 => match resolved {
            Some(applied) => (applied, Some(MessageEvent::ResolveAndApply)),
            None => (false, None),
        },
        _ => (false, None),
    }
}

/// スクリプトトークン列の検証状態機械。
/// kind 16 はブロック開始、17 は終了、その他 (18,19,20,29,31 は素通り、
/// それ以外はエラー対象) を active 状態で判定する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenVerdict {
    /// 全トークンを通過した
    Ok,
    /// エラー: (トークン ID, エラー種別番号 0=二重開始, 1=未開始で終了, 2=ブロック外トークン)
    Error(u32, u8),
}

/// トークン列を先頭から辿る。リスト終端の「次がなく要素もない」
/// ノードで打ち切る (has_item が false の末尾ノード)。
/// kind 16: active なら現在トークンを記録してエラー 0、そうでなければ active 化。
/// kind 17: 非 active なら記録してエラー 1、そうでなければ非 active 化。
/// 18,19,20,29,31: 素通り。それ以外: 非 active なら記録してエラー 2。
pub fn validate_token_stream(tokens: &[(u32, u32)], last_node_has_item: bool) -> TokenVerdict {
    let mut active = false;
    for (index, &(token, kind)) in tokens.iter().enumerate() {
        let is_last = index + 1 == tokens.len();
        if is_last && !last_node_has_item {
            break;
        }
        match kind {
            16 => {
                if active {
                    return TokenVerdict::Error(token, 0);
                }
                active = true;
            }
            17 => {
                if !active {
                    return TokenVerdict::Error(token, 1);
                }
                active = false;
            }
            18 | 19 | 20 | 29 | 31 => {}
            _ => {
                if !active {
                    return TokenVerdict::Error(token, 2);
                }
            }
        }
    }
    TokenVerdict::Ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_all_default_keeps_listed_kinds() {
        let mut nodes = vec![
            ExtraDataNode { kind: 0x2e, next: Some(1), deleted: false },
            ExtraDataNode { kind: 0x10, next: Some(2), deleted: false },
            ExtraDataNode { kind: 0x84, next: None, deleted: false },
        ];
        let mut head = Some(0);
        let mut presence = [0xffff_ffffu32; 0x12];
        let mut events = Vec::new();
        remove_all_default_extra(&mut nodes, &mut head, &mut presence, true, &mut events);
        assert_eq!(head, Some(0));
        assert_eq!(nodes[0].next, Some(2));
        assert!(nodes[1].deleted);
        // kind 0x10: index 2, bit 0
        assert_eq!(presence[2] & 1, 0);
        assert_eq!(events, vec!["lock", "reshape", "unlock"]);
    }

    #[test]
    fn destroy_dispatch() {
        // シーム呼び出しの順序とオペランドを記録して検証する。
        #[derive(Debug, PartialEq)]
        enum Call {
            Member(DestroyOwner),
            First(DestroyOwner),
            Second,
        }
        let run = |form_type: u8| {
            let owner = DestroyOwner { form_type, member: 9 };
            let calls = std::cell::RefCell::new(Vec::new());
            destroy_by_type(
                owner,
                &mut |o| calls.borrow_mut().push(Call::Member(o)),
                &mut |o| calls.borrow_mut().push(Call::First(o)),
                &mut || calls.borrow_mut().push(Call::Second),
            );
            calls.into_inner()
        };
        // 0x39: メンバ破棄のみ (オーナー付き)、一時経由は呼ばない。
        assert_eq!(run(0x39), vec![Call::Member(DestroyOwner { form_type: 0x39, member: 9 })]);
        // 即時復帰の種別群: どのシームも呼ばない。
        assert!(run(0x42).is_empty());
        assert!(run(0x11).is_empty());
        assert!(run(0x49).is_empty());
        // 既定: オーナーを渡す第 1 呼び出し → 引数なしの第 2 呼び出しの順。
        assert_eq!(
            run(0x00),
            vec![Call::First(DestroyOwner { form_type: 0x00, member: 9 }), Call::Second]
        );
    }

    #[test]
    fn icon_name_strips_one_leading_backslash() {
        let mut ptr = Some(5);
        let (mut a, mut b) = (1, 2);
        let mut events = Vec::new();
        let out = set_icon_or_name(true, Some("\\abc".to_string()), &mut ptr, &mut a, &mut b, &mut events);
        assert_eq!(out, Some("abc".to_string()));
        let out2 = set_icon_or_name(true, None, &mut ptr, &mut a, &mut b, &mut events);
        assert_eq!(out2, None);
        assert_eq!(ptr, None);
        assert_eq!((a, b), (0, 0));
    }

    #[test]
    fn selector_dispatches() {
        let mut e = Vec::new();
        set_string_by_selector(5, "x", &mut e);
        assert_eq!(e, vec![StringFieldEvent::SetField(5)]);
        let mut s = Vec::new();
        set_stat_by_selector(23, 7, &mut s);
        assert_eq!(s, vec![StatEvent::Stats30(23, 7, true)]);
        set_stat_by_selector(16, 9, &mut s);
        assert_eq!(s[1], StatEvent::AssignFieldB4(9));
    }

    #[test]
    fn name_change_case_insensitive() {
        assert_eq!(set_name_if_changed("Foo", "foo"), (false, "Foo".to_string()));
        assert_eq!(set_name_if_changed("Foo", "bar"), (true, "bar".to_string()));
    }

    #[test]
    fn ui_sounds() {
        assert_eq!(ui_sound_name(-1), None);
        assert_eq!(ui_sound_name(19), Some("UIPopUpMessageGeneral"));
        assert_eq!(ui_sound_name(20), Some("UIMenuCancel"));
        assert_eq!(ui_sound_name(99), None);
    }

    #[test]
    fn token_stream_validation() {
        assert_eq!(validate_token_stream(&[(1, 16), (2, 18), (3, 17)], true), TokenVerdict::Ok);
        assert_eq!(validate_token_stream(&[(1, 16), (2, 16)], true), TokenVerdict::Error(2, 0));
        assert_eq!(validate_token_stream(&[(1, 17)], true), TokenVerdict::Error(1, 1));
        assert_eq!(validate_token_stream(&[(1, 5)], true), TokenVerdict::Error(1, 2));
        // 末尾ノードが要素を持たない場合はそのトークンで打ち切る
        assert_eq!(validate_token_stream(&[(1, 16), (2, 16)], false), TokenVerdict::Ok);
    }
}
