//! m05: 0x00470c20, 0x0047e280, 0x0047f930, 0x0046a9a0, 0x00478bb0 の下書き。

// ---------- 0x00470c20 ----------

/// 名前付きスロット。
#[derive(Default, Clone, Copy)]
pub struct NamedSlot {
    /// フラグ（bit0 が格納済み）。
    pub flags: u8,
    /// オブジェクトトークン。
    pub object: Option<usize>,
}

/// 入力オブジェクト。
pub struct NamedInput {
    /// トークン。
    pub token: usize,
    /// 名前。
    pub name: String,
}

/// 検索する名前の集合（文字列定数は未同定のため引数で受ける）。
pub struct SlotNames {
    /// ルートの名前。
    pub root: String,
    /// スロットの名前（5件）。
    pub slots: [String; 5],
}

/// 0x00470c20 の seam 群。
pub struct NamedSeams {
    /// 名前で検索する（対象, 名前, 再帰）。
    pub find: Box<dyn FnMut(usize, &str, bool) -> Option<usize>>,
    /// ノード化できるか。
    pub as_node: Box<dyn FnMut(usize) -> bool>,
    /// 参照の取得（スマート参照の構築相当）。
    pub acquire: Box<dyn FnMut(usize)>,
    /// 参照の解放（スマート参照の破棄相当）。
    pub release: Box<dyn FnMut(usize)>,
    /// 警告ログ（スロット名, 入力名）。
    pub log: Box<dyn FnMut(&str, &str)>,
}

/// 0x00470c20 の所有者。
#[derive(Default)]
pub struct NamedObjectSet {
    /// ルート。
    pub root: Option<usize>,
    /// スロット（5件）。
    pub slots: [NamedSlot; 5],
}

impl NamedObjectSet {
    /// 0x00470c20: ルートを検索し、5スロットを順に検索して、ノード化できる
    /// オブジェクトを格納しフラグを立てる。できなければログを出す。
    pub fn fill(&mut self, input: &NamedInput, names: &SlotNames, seams: &mut NamedSeams) {
        self.root = (seams.find)(input.token, &names.root, true);
        for i in 0..5 {
            let object = (seams.find)(input.token, &names.slots[i], true);
            if let Some(o) = object {
                (seams.acquire)(o);
            }
            if object.is_some() && (seams.as_node)(object.unwrap()) {
                self.slots[i].flags |= 1;
                self.slots[i].object = object;
            } else {
                (seams.log)(&names.slots[i], &input.name);
            }
            if let Some(o) = object {
                (seams.release)(o);
            }
        }
    }
}

// ---------- 0x0047e280 ----------

/// 検索エントリ。
pub struct SearchEntry {
    /// 使用可能判定（引数 0 で呼ばれる）。
    pub usable: Box<dyn Fn(i32) -> bool>,
    /// 空き判定。
    pub available: Box<dyn Fn() -> bool>,
    /// 有効化（引数 1, 0 で呼ばれる）。
    pub activate: Box<dyn Fn(i32, i32)>,
}

/// 検索グループ。
pub struct SearchGroup {
    /// キー。
    pub key: i32,
    /// エントリインデックスのノード列（None で走査停止）。
    pub entries: Vec<Option<usize>>,
}

/// 0x0047e280 のリスト。
pub struct SearchList {
    /// グループのノード列（末尾の None はセンチネル）。
    pub groups: Vec<Option<SearchGroup>>,
    /// エントリ表。
    pub entries: Vec<SearchEntry>,
}

/// 0x0047e280: キー一致グループ内で usable なエントリを探し、なければ
/// available かつ flag のときに activate して返す。見つからなければ None。
pub fn find_entry(list: &SearchList, key: i32, flag: bool) -> Option<usize> {
    let mut group: Option<&SearchGroup> = None;
    for g in &list.groups {
        match g {
            Some(gr) if gr.key == key => {
                group = Some(gr);
                break;
            }
            _ => continue,
        }
    }
    if let Some(group) = group {
        for node in &group.entries {
            let idx = match node {
                Some(i) => *i,
                None => break,
            };
            let e = &list.entries[idx];
            if (e.usable)(0) {
                return Some(idx);
            }
            if (e.available)() && flag {
                (e.activate)(1, 0);
                return Some(idx);
            }
        }
    }
    None
}

// ---------- 0x0047f930 ----------

/// グループ保存先ストリーム（フィールドは原典オフセット由来）。
pub struct GroupStream {
    /// 仮想関数で得られる現在のモード値。
    pub mode: i32,
    /// フィールド 0x24。
    pub field24: i32,
    /// フィールド 0x17。
    pub field17: u32,
    /// フィールド 0x2c。
    pub field2c: i32,
}

/// 保存グループ。
pub struct SaveGroup {
    /// アイテムトークンのノード列。
    pub items: Vec<Option<usize>>,
    /// グループの値。
    pub value: i32,
}

/// 0x0047f930: ストリームの3フィールドを退避し (0, 0x400, 0) に設定して
/// 全グループ・全アイテムを書き込み、最後に復元する。
pub fn save_groups(
    groups: &[Option<SaveGroup>],
    stream: &mut GroupStream,
    write: &mut dyn FnMut(&GroupStream, usize, i32),
) {
    let saved24 = stream.mode;
    let saved17 = stream.field17;
    let saved2c = stream.field2c;
    stream.field24 = 0;
    stream.field17 = 0x400;
    stream.field2c = 0;
    for group in groups {
        if let Some(group) = group {
            for item in &group.items {
                if let Some(item) = item {
                    write(stream, *item, group.value);
                }
            }
        }
    }
    stream.field24 = saved24;
    stream.field17 = saved17;
    stream.field2c = saved2c;
}

// ---------- 0x0046a9a0 ----------

/// 0x0046a9a0 の seam 群。
pub struct DestroySeams {
    /// 基底の破棄（先頭で呼ばれる関数）。
    pub base_destroy: Box<dyn FnMut()>,
    /// 参照の解放。
    pub release: Box<dyn FnMut(usize)>,
    /// メモリバリア。
    pub barrier: Box<dyn FnMut()>,
    /// 部分オブジェクトの破棄（名前で識別）。
    pub destroy_part: Box<dyn FnMut(&str)>,
}

/// 0x0046a9a0 の所有者（デストラクタ相当）。
pub struct DestroyOwner {
    /// 参照スロット a20。
    pub a20: Option<usize>,
    /// 参照スロット a24。
    pub a24: Option<usize>,
}

impl DestroyOwner {
    /// 0x0046a9a0 のデストラクタ相当: 基底破棄→グローバル解放とクリア→
    /// バリア→a8 破棄→a14 破棄→a20/a24 のリセット、の順に行う。
    pub fn destroy(&mut self, global: &mut Option<usize>, seams: &mut DestroySeams) {
        (seams.base_destroy)();
        if let Some(g) = global.take() {
            (seams.release)(g);
        }
        (seams.barrier)();
        (seams.destroy_part)("a8");
        (seams.destroy_part)("a14");
        if let Some(o) = self.a20.take() {
            (seams.release)(o);
        }
        if let Some(o) = self.a24.take() {
            (seams.release)(o);
        }
    }
}

// ---------- 0x00478bb0 ----------

/// コントローラ探索のオブジェクト。
pub struct CtrlObj {
    /// 葉かどうか。
    pub is_leaf: bool,
    /// 種別3コントローラ（トークン, 種別）。
    pub ctrl: Option<(usize, i32)>,
    /// 子オブジェクト列（子リストが無い場合は None）。
    pub children: Option<Vec<usize>>,
}

/// 0x00478bb0 の世界。
pub struct CtrlWorld {
    /// オブジェクト群。
    pub objects: Vec<CtrlObj>,
    /// コントローラ登録 seam。
    pub register: Box<dyn FnMut(usize)>,
}

/// 0x00478bb0: 葉なら種別 1..=11 のコントローラを登録し（種別10でも他でも
/// 登録自体は同じ）、非葉なら子を順に再帰する。
pub fn register_controllers(world: &mut CtrlWorld, obj: Option<usize>) {
    if let Some(idx) = obj {
        let (is_leaf, ctrl, children) = {
            let o = &world.objects[idx];
            (o.is_leaf, o.ctrl, o.children.clone())
        };
        if is_leaf {
            if let Some((token, kind)) = ctrl {
                if (1..=11).contains(&kind) {
                    (world.register)(token);
                }
            }
        } else if let Some(children) = children {
            for child in children {
                register_controllers(world, Some(child));
            }
        }
    }
}
