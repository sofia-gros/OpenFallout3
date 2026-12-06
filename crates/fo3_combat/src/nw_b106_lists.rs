//! B106: リスト走査と小さな述語群 (台帳 G018)。
//! リンクリストは sentinel 方式 (末尾の item 無しノードで break)
//! が多いため、走査対象は `&[Option<T>]` で表し、末尾 None を
//! sentinel として扱う行と、None を素通りする行を区別する。
//! テストの期待値は台帳トレースだけから先に決めた。

/// sentinel 切り取り: 末尾の None (next 無し・item 無し) を除いた列。
pub fn sentinel_view<T>(list: &[Option<T>]) -> &[Option<T>] {
    match list.iter().rposition(|x| x.is_some()) {
        Some(last) => &list[..=last],
        None => &[],
    }
}

/// VA 007001e0 のノード。item は (item 自体, item の +0x60) の組。
#[derive(Clone, Copy, Debug)]
pub struct ChainNode {
    pub item: Option<(usize, Option<usize>)>,
}

/// VA 007001e0: 保持者のリストを走査し、種別バイト (+0x20) が 7 の
/// 要素へ通知する。保持者が無ければ即座に戻る。item が無いノードで
/// break する。種別取得は vtable 0x278、通知は vtable 0x280 のシーム。
pub fn chain_clear_kind7(
    holder_head: Option<&[Option<ChainNode>]>,
    kind_of: &dyn Fn(usize) -> Option<u8>,
    notify: &mut dyn FnMut(usize),
) {
    let Some(list) = holder_head else { return };
    for node in list {
        let Some(node) = node else { break };
        let Some((_, c)) = node.item else { break };
        if let Some(c) = c {
            if let Some(kind) = kind_of(c) {
                if kind == 7 {
                    notify(c);
                }
            }
        }
    }
}

/// VA 00700f10 の要素。form は (ID, 有効か) の組。
#[derive(Clone, Copy, Debug)]
pub struct EnabledItem {
    pub form_id: usize,
    pub form_enabled: bool,
}

/// VA 00700f10: 2 本のリストから有効な要素を探す。
/// 第 1 リストは found が立ったら次ノードで break し、第 2 リストは
/// item が無いか found で break する (非対称な原典の構造どおり)。
/// filter がある場合、filter に載る form は除外される。
pub fn any_enabled_item(
    first: &[Option<EnabledItem>],
    second: &[Option<EnabledItem>],
    has_filter: bool,
    filtered: &dyn Fn(usize) -> bool,
) -> bool {
    let mut found = false;
    for node in first {
        if found {
            break;
        }
        if let Some(item) = node {
            if (!has_filter || !filtered(item.form_id)) && item.form_enabled {
                found = true;
            }
        }
    }
    let mut iter = second.iter();
    loop {
        let Some(node) = iter.next() else { break };
        let Some(item) = node else { break };
        if found {
            break;
        }
        if (!has_filter || !filtered(item.form_id)) && item.form_enabled {
            found = true;
        }
    }
    found
}

/// 骨ノード (00703050 / 00702f60 共用)。
#[derive(Clone, Debug, Default)]
pub struct BoneNode {
    /// ノードの識別子 (ポインタ同値の代わり)。
    pub id: usize,
    /// ノードが実体を持つか (原典 node->Get())。
    pub present: bool,
    pub children: Vec<BoneNode>,
    /// 皮の骨 ID 列 (00702f60 の skin->bones)。
    pub skin_bones: Vec<usize>,
    /// 種別 (0 か否かで分岐)。
    pub kind: u32,
    /// 子ノード (00702f60 の node->child())。
    pub child: Option<Box<BoneNode>>,
    /// 他方参照 (00702f60 の node->other())。
    pub has_other: bool,
    /// 皮があるか。
    pub has_skin: bool,
}

/// VA 00703050: 骨レジストリ (最大 256)。preserve でなければ
/// 全消去してから登録する。再帰は preserve=true で子へ進む。
pub struct BoneRegistry {
    pub bones: [usize; 256],
    pub count: usize,
}

impl BoneRegistry {
    pub fn new() -> Self {
        BoneRegistry { bones: [0; 256], count: 0 }
    }

    /// VA 00703050 本体。
    pub fn collect(&mut self, node: Option<&BoneNode>, preserve: bool, warn: &mut dyn FnMut(usize)) {
        if !preserve {
            self.bones = [0; 256];
            self.count = 0;
        }
        if let Some(node) = node {
            if node.present {
                if self.count >= 256 {
                    warn(self.count);
                } else {
                    self.bones[self.count] = node.id;
                    self.count += 1;
                }
                for child in &node.children {
                    self.collect(Some(child), true, warn);
                }
            }
        }
    }
}

impl Default for BoneRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// VA 00702f60: レジストリに載る骨を持つノードがあるか (再帰)。
pub fn node_uses_registered_bone(node: Option<&BoneNode>, registry: &[usize]) -> bool {
    let Some(node) = node else { return false };
    if node.kind == 0 {
        if let Some(child) = &node.child {
            if !node.has_other {
                for grandchild in &child.children {
                    if node_uses_registered_bone(Some(grandchild), registry) {
                        return true;
                    }
                }
            }
        }
    } else if node.has_skin {
        for bone in &node.skin_bones {
            for g in registry {
                if g == bone {
                    return true;
                }
            }
        }
    }
    false
}

/// VA 00703a00: 二重リスト走査。外側は value が無ければ止まり、
/// 内側は (next があるか target がある) 間だけ通知する。
pub fn nested_list_notify(
    outer: &[Option<(usize, &[Option<(bool, Option<usize>)>])>],
    notify: &mut dyn FnMut(usize),
) {
    for node in outer {
        let Some((_, inner)) = node else { break };
        let mut i = 0;
        loop {
            let Some(entry) = inner.get(i) else { break };
            let Some((has_next, target)) = entry else { break };
            if !has_next && target.is_none() {
                break;
            }
            if let Some(t) = target {
                notify(*t);
            }
            i += 1;
        }
    }
}

/// VA 00703a50: subject の要素へ通知し、管理者へ渡す。
pub fn subject_notify_all(
    value: u32,
    head: &[Option<usize>],
    extra_add: &mut dyn FnMut(u32),
    notify: &mut dyn FnMut(usize),
    manager: &mut dyn FnMut(),
) {
    extra_add(value);
    for node in sentinel_view(head) {
        if let Some(item) = node {
            notify(*item);
        }
    }
    manager();
}

/// VA 00703ab0: 木を再帰し、葉の制御対象へ値を適用する。
pub struct ValueTree {
    pub leaf_skip: Option<bool>,
    pub leaf_target: Option<()>,
    pub children: Vec<ValueTree>,
}

pub fn apply_value_tree(
    tree: &ValueTree,
    value: f32,
    apply: &mut dyn FnMut(f32),
) {
    if let Some(skip) = tree.leaf_skip {
        if !skip && tree.leaf_target.is_some() {
            apply(value);
        }
    }
    for child in &tree.children {
        apply_value_tree(child, value, apply);
    }
}

/// VA 0070cf40: キー一致要素をリストから除く。
/// item が無いノードに当たったら除かずに戻る (原典は return)。
/// 戻り値は除去した位置 (None は未除去)。
pub fn list_remove_by_key(list: &[Option<i32>], key: i32, remove: &mut dyn FnMut(usize)) -> Option<usize> {
    for (i, node) in list.iter().enumerate() {
        let Some(p) = node else { return None };
        if *p == key {
            remove(i);
            return Some(i);
        }
    }
    None
}

/// VA 00702a40 の状態。
pub struct OwnedCleanup {
    pub has_extras: bool,
    pub extras_id: usize,
    pub owned: Option<usize>,
}

pub fn owned_cleanup(state: &mut OwnedCleanup, add_global: &mut dyn FnMut(usize), delete: &mut dyn FnMut(usize)) {
    if state.has_extras {
        add_global(state.extras_id);
    }
    if let Some(owned) = state.owned.take() {
        delete(owned);
    }
}

/// VA 00703ba0: 2 つの所有物を破棄する初期化。
pub struct PairCleanup {
    pub state0b8: u32,
    pub state11c: u32,
    pub first: Option<usize>,
    pub second: Option<usize>,
}

pub fn pair_cleanup(state: &mut PairCleanup, cleanup: &mut dyn FnMut(), delete: &mut dyn FnMut(usize)) {
    state.state0b8 = 0;
    cleanup();
    state.state11c = 0;
    if let Some(f) = state.first.take() {
        delete(f);
    }
    if let Some(s) = state.second.take() {
        delete(s);
    }
}

/// VA 0070c940: 状態コード述語。
pub fn state_is_active(fc: i32, flag: bool) -> bool {
    if flag {
        fc == 2 || fc == 1
    } else {
        fc == 2 || fc == 1 || fc == 6
    }
}

/// VA 0070c9a0 (PRED-EQRET): フィールドが 1 か。
pub fn field_is_one(fc: i32) -> bool {
    fc == 1
}

/// VA 0070c970: 子のテーブル取得が非空か。
pub fn child_table_present(has_child: bool, table_value: Option<usize>) -> bool {
    has_child && table_value.is_some()
}

/// VA 00703950: 有効かつリストに要素が載っているか。
pub fn list_contains(enabled: bool, has_list: bool, index: i32) -> bool {
    enabled && has_list && index != -1
}

/// VA 00703bf0: 集合にキーが載っているか。
pub fn set_contains(has_set: bool, index: i32) -> bool {
    has_set && index != -1
}

/// VA 00703990: アイテム使用可否。
pub fn item_usable(item_flags: u32, v218: bool, flag: bool, not_b7: bool, base_set: Option<bool>) -> bool {
    if item_flags & 1 != 0 {
        return false;
    }
    if v218 {
        if !flag && !not_b7 {
            return false;
        }
    } else {
        match base_set {
            Some(true) => {}
            _ => return false,
        }
    }
    true
}

/// VA 007033b0: 種別が 1/7/20 のいずれかか。
pub fn kind_is_special(
    has_actor: bool,
    flags: u32,
    alternate_kind: Option<i32>,
    normal_kind: Option<i32>,
    has_normal: bool,
) -> bool {
    let mut kind: i32 = -1;
    if has_actor {
        if ((flags & 0xdc) != 0 || (flags & 0x3d00) != 0) && alternate_kind.is_some() {
            kind = alternate_kind.unwrap();
        } else if has_normal {
            kind = normal_kind.unwrap_or(-1);
        }
    }
    matches!(kind, 1 | 7 | 20)
}

/// VA 00701f00: フォームが 2 つのリストのどちらかに載るか。
/// form_id はリンク (m_44) を辿った根の ID (辿りは呼び出し側)。
pub fn form_in_lists(root_id: usize, has_form: bool, list_a: &[usize], list_b: &[usize]) -> bool {
    if !has_form {
        return false;
    }
    if list_a.contains(&root_id) {
        return true;
    }
    if list_b.contains(&root_id) {
        return true;
    }
    false
}

/// VA 007198e0: フォーム種別による振り分け。
/// 0x18/0x28/0x29/0x33 は条件つき経路 (process 経由か直接か)、
/// 0x19/0x1d/0x2f は直接経路、それ以外は何もしない。
pub fn dispatch_by_form_type(
    form_type: u32,
    use_process: bool,
    process_call: &mut dyn FnMut(),
    direct_call: &mut dyn FnMut(),
) {
    match form_type {
        0x18 | 0x28 | 0x29 | 0x33 => {
            if use_process {
                process_call();
            } else {
                direct_call();
            }
        }
        0x19 | 0x1d | 0x2f => direct_call(),
        _ => {}
    }
}

/// VA 00711660: 構築時の初期化値。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitCounterInit {
    pub hits: u32,
    pub size: u32,
    pub unk04: bool,
}

pub fn hit_counter_init() -> HitCounterInit {
    HitCounterInit { hits: 0, size: 0, unk04: false }
}

#[cfg(test)]
#[path = "nw_b106_lists_tests.rs"]
mod tests;
