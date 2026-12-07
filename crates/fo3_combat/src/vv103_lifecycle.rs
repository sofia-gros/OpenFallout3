//! VV-103 下書き: グローバル所有者の生成・破棄と遅延構築群。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。ヒープ確保/解放と参照カウントは基盤層とし、
//! 本体側の条件・代入順序・スコープタグの値を再現する。
//! グローバル実体は所有者構造体のフィールドとして表す。

/// 遅延構築される名前保持者などの所有スロット。
pub struct GlobalSlot<T> {
    /// 現在の保持物
    pub value: Option<T>,
}

/// 原典 0x0058ef20 / 0x0059b5f0 / 0x00597b50: グローバルを破棄する。
/// 保持物があれば破棄し (破棄の実体はシーム側)、スロットを空にする。
/// 0x00593d70 は無条件に破棄して空にする (保持物の有無を確認しない)。
/// ここでは「あれば破棄」を基本形とし、無条件版は呼び出し側が
/// 有無を true として渡すことで同じ形になるよう分離する。
pub fn destroy_global<T>(slot: &mut GlobalSlot<T>, destroy: &mut dyn FnMut(T)) {
    if let Some(value) = slot.value.take() {
        destroy(value);
    }
}

/// 原典 0x00593d70: 無条件の破棄。保持物を取り出して破棄し空にする
/// (原典は delete 後に 0 を代入する。空に対する delete は無害)。
pub fn destroy_global_unconditional<T>(slot: &mut GlobalSlot<T>, destroy: &mut dyn FnMut(Option<T>)) {
    let value = slot.value.take();
    destroy(value);
}

/// 原典 0x00585b40: 名前 "FAD" で保持者を生成しグローバルへ入れる。
/// 名前文字列は正典本文のリテラルそのもの。
/// 原典 0x00593380: 名前 "FMD" で保持者を生成しグローバルへ入れる。
/// 原典 0x005978a0: 既定名 (グローバル文字列を解決したもの) で
/// 所有者を生成しグローバルへ入れる。名前解決はシーム。
pub fn create_named_global<T>(
    slot: &mut GlobalSlot<T>,
    name: &str,
    create: &mut dyn FnMut(&str) -> T,
) {
    slot.value = Some(create(name));
}

/// 原典 0x00580ae0: 2つの参照先を順に片付ける。
/// 各参照先について: 引き当て (キー 3) → 型確認 (RTTI の親を辿り
/// 対象型と一致するか) を通ったものだけを片付け対象とする。
/// 片付けは、保持要素があれば参照を減らし 0 になれば破棄して
/// 保持要素を空にし、続けてリストの後片付け (基盤シーム) を行う。
/// 対象が無ければ何もしない。2つ目の参照先も同じ順序で処理する。
pub struct ClearableObject {
    /// 保持要素があるか
    pub has_held: bool,
    /// 保持要素の参照数 (減算後の判定に使う)
    pub held_refs_after_decrement: i64,
}

/// 原典 0x00580ae0 本体 (上記コメント参照)。
/// events へ "clear-held" / "destroy-held" / "clear-list" を順に記録する。
pub fn clear_two_lookups(
    lookup: &mut dyn FnMut(i32) -> Option<ClearableObject>,
    type_matches: &mut dyn FnMut(&ClearableObject) -> bool,
    events: &mut Vec<&'static str>,
) {
    for _ in 0..2 {
        if let Some(mut object) = lookup(3) {
            if type_matches(&object) {
                if object.has_held {
                    events.push("clear-held");
                    if object.held_refs_after_decrement == 0 {
                        events.push("destroy-held");
                    }
                    object.has_held = false;
                }
                events.push("clear-list");
            }
        }
    }
}

/// 原典 0x00594ff0 / 0x00595c60 の構築子: ファイル名から
/// テキスト (パス) を作り、読み込み関数へ (テキスト, 自分,
/// 第1ブロック, 第2ブロック) の順で渡す。2 関数の差は読み込み
/// 関数の向かう先だけなのでシームで受ける。
pub fn construct_block_reader(
    filename: &str,
    read: &mut dyn FnMut(&str, u32, u32),
) {
    read(filename, 0, 1);
}

/// 原典 0x005950c0: 引数付きで対象オブジェクトを新規生成して返す。
/// 生成の実体はシーム (構築子は別行の責務)。
pub fn create_with_arg<T>(arg: u32, create: &mut dyn FnMut(u32) -> T) -> T {
    create(arg)
}

/// テキストの遅延構築状態 (0x005957f0 / 0x00596530 共通の形)。
pub struct LazyText {
    /// テキストがあるか
    pub has_text: bool,
    /// 構築済みキャッシュがあるか
    pub has_cache: bool,
    /// テキストの長さ (長さフィールドが 0xffff のときは実文字列長)
    pub length: u32,
}

/// 原典 0x005957f0: スコープタグ 0x39 (57) を設定した上で、
/// テキストが無ければ 0 を返す。キャッシュが無ければ、長さが
/// 0 なら 0 を返し、そうでなければテキストで構築する (0x005950c0
/// 相当、引数はテキスト文字列)。最後に 1 を返す (char)。
/// タグの設定/復元は基盤層だが値は 57 で確定。
pub fn ensure_compiled(text: &mut LazyText, build: &mut dyn FnMut()) -> i8 {
    if !text.has_text {
        return 0;
    }
    if !text.has_cache {
        if text.length == 0 {
            return 0;
        }
        build();
        text.has_cache = true;
    }
    1
}

/// 原典 0x00596530: スコープタグ 56 を設定した上で、
/// テキストが無ければ false。キャッシュが無ければ、長さが
/// 0 なら false、そうでなければテキストデータでキャッシュを
/// 構築して書き戻す (書き込みバリアは基盤層)。最後に true。
pub fn ensure_cached(text: &mut LazyText, build: &mut dyn FnMut()) -> bool {
    let has_text = text.has_text;
    if !has_text {
        return false;
    }
    if !text.has_cache {
        if text.length == 0 {
            return false;
        }
        build();
        text.has_cache = true;
    }
    true
}

/// 原典 0x0059cd10: 所有者の全要素を順に解放する。
/// 第1・第2配列 (あれば delete[] して空に) → ref1, ref2 のクリア →
/// 第3・第4配列 (あれば delete[] して空に) → ref3..ref6 のクリア。
/// クリアは「保持物があれば参照を減らし 0 で破棄、空にする」。
pub struct ReleasableOwner {
    /// 配列スロット (4つ)
    pub arrays: [bool; 4],
    /// 参照スロット (6つ)
    pub refs: [bool; 6],
}

/// 原典 0x0059cd10 本体 (上記コメント参照)。
/// events へ解放順序を記録する。
pub fn release_all(owner: &mut ReleasableOwner, events: &mut Vec<String>) {
    for idx in 0..2 {
        if owner.arrays[idx] {
            events.push(format!("delete-array:{idx}"));
            owner.arrays[idx] = false;
        }
    }
    for idx in 0..2 {
        if owner.refs[idx] {
            events.push(format!("clear-ref:{idx}"));
            owner.refs[idx] = false;
        }
    }
    for idx in 2..4 {
        if owner.arrays[idx] {
            events.push(format!("delete-array:{idx}"));
            owner.arrays[idx] = false;
        }
    }
    for idx in 2..6 {
        if owner.refs[idx] {
            events.push(format!("clear-ref:{idx}"));
            owner.refs[idx] = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroy_only_when_present() {
        let mut slot = GlobalSlot { value: Some(5i32) };
        let destroyed: std::rc::Rc<std::cell::RefCell<Vec<i32>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let destroyed2 = destroyed.clone();
        let mut d = move |v: i32| destroyed2.borrow_mut().push(v);
        destroy_global(&mut slot, &mut d);
        assert_eq!(*destroyed.borrow(), vec![5]);
        assert!(slot.value.is_none());
        destroy_global(&mut slot, &mut d);
        assert_eq!(*destroyed.borrow(), vec![5]);
    }

    #[test]
    fn named_global_literals() {
        let mut slot = GlobalSlot { value: None::<String> };
        let mut create = |name: &str| name.to_string();
        create_named_global(&mut slot, "FAD", &mut create);
        assert_eq!(slot.value.as_deref(), Some("FAD"));
        create_named_global(&mut slot, "FMD", &mut create);
        assert_eq!(slot.value.as_deref(), Some("FMD"));
    }

    #[test]
    fn ensure_paths() {
        let mut t = LazyText { has_text: false, has_cache: false, length: 3 };
        let mut build = || {};
        assert_eq!(ensure_compiled(&mut t, &mut build), 0);
        let mut t2 = LazyText { has_text: true, has_cache: false, length: 0 };
        assert!(!ensure_cached(&mut t2, &mut build));
        let mut t3 = LazyText { has_text: true, has_cache: false, length: 2 };
        assert!(ensure_cached(&mut t3, &mut build));
        assert!(t3.has_cache);
        assert_eq!(ensure_compiled(&mut t3, &mut build), 1);
    }

    #[test]
    fn release_order() {
        let mut owner = ReleasableOwner { arrays: [true, false, true, true], refs: [true, true, false, true, false, true] };
        let mut events = Vec::new();
        release_all(&mut owner, &mut events);
        assert_eq!(
            events,
            vec!["delete-array:0", "clear-ref:0", "clear-ref:1", "delete-array:2", "delete-array:3", "clear-ref:3", "clear-ref:5"]
        );
    }

    #[test]
    fn clear_two_lookup_order() {
        let mut events = Vec::new();
        let mut lookup = |_: i32| Some(ClearableObject { has_held: true, held_refs_after_decrement: 0 });
        let mut matches = |_: &ClearableObject| true;
        clear_two_lookups(&mut lookup, &mut matches, &mut events);
        assert_eq!(events, vec!["clear-held", "destroy-held", "clear-list", "clear-held", "destroy-held", "clear-list"]);
    }
}
