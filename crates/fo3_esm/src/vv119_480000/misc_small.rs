//! 小さな生成・コピー・走査関数群。正典根拠: vv-117/canon/0049e9e0.txt,
//! 0049ea60.txt, 0049f5b0.txt, 0049e050.txt, 0049dfc0.txt,
//! 0049ec80.txt, 0049f7c0.txt。子オブジェクトのコンストラクタ本体は
//! 正典ブロック外のため、生成時の既定状態 (ゼロ初期化と渡された引数の
//! 保持) としてモデル化し、対象関数自身の文は正典どおりに実装する。

/// 汎用アイテム (5 ワード)。生成引数を保持する。
pub struct GenericItem {
    /// 生成引数。
    pub arg: i32,
    /// フィールド a。
    pub a: i32,
    /// フィールド b。
    pub b: i32,
    /// フィールド c。
    pub c: i32,
    /// フィールド d。
    pub d: i32,
    /// フィールド e。
    pub e: i32,
}

/// アイテムを保持する基底オブジェクト (0049e9e0 の対象型)。
pub struct ItemHolder {
    /// 保持アイテム。
    pub item: GenericItem,
}

/// 正典 0049e9e0: コンストラクタ。引数 1 でアイテムを生成して保持する。
pub fn item_holder_new() -> ItemHolder {
    ItemHolder { item: GenericItem { arg: 1, a: 0, b: 0, c: 0, d: 0, e: 0 } }
}

/// 複製可能なアイテム (複製メソッドは引数を取る)。
pub struct CloneableItem {
    /// 複製時に渡された引数の記録。
    pub clone_args: Vec<i32>,
    /// 識別値。
    pub id: i32,
}

impl CloneableItem {
    /// 引数付き複製 (正典の複製メソッド)。
    pub fn clone_with(&self, arg: i32) -> CloneableItem {
        CloneableItem { clone_args: vec![arg], id: self.id }
    }
}

/// コピー元オブジェクト (基底部のコピーを伴う)。
pub struct CopyableHolder {
    /// 基底部の値。
    pub base_value: i32,
    /// 保持アイテム。
    pub item: CloneableItem,
    /// vtable が設定されたか (コピー構築で設定される)。
    pub vtable_set: bool,
}

/// 正典 0049ea60: コピーコンストラクタ。基底をコピーし、vtable を
/// 設定し、アイテムを引数 0 で複製する。
pub fn copyable_holder_copy(other: &CopyableHolder) -> CopyableHolder {
    CopyableHolder {
        base_value: other.base_value,
        item: other.item.clone_with(0),
        vtable_set: true,
    }
}

/// テキストを持つ子オブジェクト。
pub struct TextChild {
    /// 先頭ワード。
    pub unk00: i32,
    /// テキスト。
    pub text: String,
}

/// 子を保持するオブジェクト (0049f5b0 の対象型)。
pub struct TextHolder {
    /// 基底部の値。
    pub base_value: i32,
    /// 保持する子。
    pub child: TextChild,
}

/// 正典 0049f5b0: コンストラクタ。子を生成し、子のテキストへ
/// グローバル文字列を (上限引数 0 で) 設定する。グローバル文字列の
/// 実値は引数で受ける。
pub fn text_holder_new(global_text: &str) -> TextHolder {
    let mut child = TextChild { unk00: 0, text: String::new() };
    child.text = global_text.to_string();
    TextHolder { base_value: 0, child }
}

/// リストエントリの部品 (値取得メソッドを持つ)。
pub struct EntryPart {
    /// 取得される値。
    pub value: u32,
}

/// リストエントリ。
pub struct ListEntry {
    /// 先頭ワード。
    pub unk00: i32,
    /// 第 2 ワード。
    pub unk04: i32,
    /// 部品。
    pub part: EntryPart,
}

/// 型付きリストのモデル (添字取得と型キャストを担う)。
pub trait TypedList {
    /// 添字のエントリを型キャストして返す (失敗は None)。
    fn get_cast(&mut self, index: i32) -> Option<&ListEntry>;
}

/// 所有者 (値フィールドとリストを持つ)。
pub struct RefreshOwner {
    /// リスト (無い場合もある)。
    pub list: Option<Box<dyn TypedList>>,
    /// 値。
    pub value: u32,
}

/// 正典 0049e050: 値を 0 に戻し、リストがあれば添字 3 のエントリを
/// 型キャストで取得し、エントリがあればその部品の値を value へ入れる。
pub fn owner_refresh_value(owner: &mut RefreshOwner) {
    owner.value = 0;
    if let Some(list) = owner.list.as_mut() {
        if let Some(entry) = list.get_cast(3) {
            owner.value = entry.part.value;
        }
    }
}

/// コントローラ (RTTI チェーンと次ポインタを持つ)。
pub struct Controller {
    /// 型チェーン (自身から親へ)。
    pub kinds: Vec<u32>,
    /// 次のコントローラ添字。
    pub next: Option<usize>,
    /// 第 1 対象メソッドの呼び出し記録。
    pub first_calls: Vec<i32>,
    /// 第 2 対象メソッドの呼び出し記録。
    pub second_calls: Vec<i32>,
}

impl Controller {
    /// 型チェーンに t が含まれるか。
    pub fn is_kind_of(&self, t: u32) -> bool {
        self.kinds.iter().any(|k| *k == t)
    }
}

/// 正典 0049dfc0: コントローラ列を先頭から辿り、各コントローラに
/// ついて第 1 の型に合えば第 1 メソッドを、第 2 の型に合えば
/// 第 2 メソッドを、それぞれ独立に value で呼ぶ。
pub fn controllers_apply_value(
    controllers: &mut [Controller],
    first_head: Option<usize>,
    type_a: u32,
    type_b: u32,
    value: i32,
) {
    let mut cur = first_head;
    while let Some(idx) = cur {
        let next = controllers[idx].next;
        if controllers[idx].is_kind_of(type_a) {
            controllers[idx].first_calls.push(value);
        }
        if controllers[idx].is_kind_of(type_b) {
            controllers[idx].second_calls.push(value);
        }
        cur = next;
    }
}

/// 親オブジェクト (0049ec80 の対象型)。
pub struct FactoryParent {
    /// 識別子。
    pub id: u32,
}

/// 子オブジェクト (親への参照を持つ)。
pub struct FactoryChild {
    /// vtable (モデルでは識別子)。
    pub vtbl: u32,
    /// フィールド 04。
    pub m04: i32,
    /// フィールド 08。
    pub m08: i32,
    /// 親の識別子。
    pub parent_id: u32,
}

/// 正典 0049ec80: 親が子を生成する。子は親への参照を持って作られる。
pub fn parent_create_child(parent: &FactoryParent) -> FactoryChild {
    FactoryChild { vtbl: 0, m04: 0, m08: 0, parent_id: parent.id }
}

/// 生成元 (0049f7c0 の対象型)。
pub struct ChildSource {
    /// 識別子。
    pub id: u32,
}

/// 生成される子 (3 ワード)。
pub struct SourcedChild {
    /// 生成元の識別子。
    pub source_id: u32,
    /// ワード 0。
    pub unk00: i32,
    /// ワード 1。
    pub unk04: i32,
    /// ワード 2。
    pub unk08: i32,
}

/// 正典 0049f7c0: 生成元が子を生成する。子は生成元への参照を持って
/// 作られる。
pub fn source_create_child(source: &ChildSource) -> SourcedChild {
    SourcedChild { source_id: source.id, unk00: 0, unk04: 0, unk08: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holder_and_copy() {
        let h = item_holder_new();
        assert_eq!(h.item.arg, 1);
        let src = CopyableHolder {
            base_value: 9,
            item: CloneableItem { clone_args: vec![], id: 3 },
            vtable_set: false,
        };
        let copied = copyable_holder_copy(&src);
        assert_eq!(copied.base_value, 9);
        assert!(copied.vtable_set);
        assert_eq!(copied.item.clone_args, vec![0]);
        assert_eq!(copied.item.id, 3);
    }

    #[test]
    fn text_holder_sets_global() {
        let h = text_holder_new("RegionData");
        assert_eq!(h.child.text, "RegionData");
    }

    struct FakeList {
        entry: Option<ListEntry>,
        seen_index: i32,
    }
    impl TypedList for FakeList {
        fn get_cast(&mut self, index: i32) -> Option<&ListEntry> {
            self.seen_index = index;
            self.entry.as_ref()
        }
    }

    #[test]
    fn refresh_reads_index3() {
        let mut owner = RefreshOwner {
            list: Some(Box::new(FakeList {
                entry: Some(ListEntry {
                    unk00: 0,
                    unk04: 0,
                    part: EntryPart { value: 55 },
                }),
                seen_index: -1,
            })),
            value: 99,
        };
        owner_refresh_value(&mut owner);
        assert_eq!(owner.value, 55);
        let mut owner2 = RefreshOwner { list: None, value: 99 };
        owner_refresh_value(&mut owner2);
        assert_eq!(owner2.value, 0);
    }

    #[test]
    fn controllers_fan_out() {
        let mut cs = vec![
            Controller { kinds: vec![10, 1], next: Some(1), first_calls: vec![], second_calls: vec![] },
            Controller { kinds: vec![20], next: Some(2), first_calls: vec![], second_calls: vec![] },
            Controller { kinds: vec![10, 20], next: None, first_calls: vec![], second_calls: vec![] },
        ];
        controllers_apply_value(&mut cs, Some(0), 10, 20, 7);
        assert_eq!(cs[0].first_calls, vec![7]);
        assert!(cs[0].second_calls.is_empty());
        assert_eq!(cs[1].second_calls, vec![7]);
        assert_eq!(cs[2].first_calls, vec![7]);
        assert_eq!(cs[2].second_calls, vec![7]);
    }

    #[test]
    fn factories_link_parent() {
        let p = FactoryParent { id: 4 };
        assert_eq!(parent_create_child(&p).parent_id, 4);
        let s = ChildSource { id: 8 };
        assert_eq!(source_create_child(&s).source_id, 8);
    }
}
