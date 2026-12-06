//! m07: 0x0046d790, 0x00461930, 0x00472af0, 0x0047ff70, 0x00477d90 の下書き。

// ---------- 0x0046d790 ----------

/// カラーサーフェス（112要素のピクセル列）。
pub struct Surface112 {
    /// ピクセル列。
    pub pixels: Vec<[u32; 4]>,
    /// 変更通知 seam（引数はフラグ 4）。
    pub notify: Box<dyn FnMut(u32)>,
}

/// 0x0046d790 の所有者。
pub struct ColorOwner112 {
    /// 自身の色。
    pub color: [u32; 4],
    /// サーフェス。
    pub surface: Option<Surface112>,
}

impl ColorOwner112 {
    /// 0x0046d790: 色を保持し、サーフェスがあれば 112 要素を埋めて notify(4)。
    pub fn apply_color(&mut self, c: [u32; 4]) {
        self.color = c;
        if let Some(surface) = self.surface.as_mut() {
            for i in 0..112 {
                surface.pixels[i] = self.color;
            }
            (surface.notify)(4);
        }
    }
}

// ---------- 0x00461930 ----------

/// vtable トークン（原典の vtable アドレス 0x00dbe448 を証拠として保持）。
pub const LIST_VTABLE_TOKEN: usize = 0x00db_e448;

/// 0x00461930 のソース seam 群。
pub struct SourceSeams {
    /// 参照オブジェクトの取得（引数 -1 で呼ばれる）。
    pub get_ref: Box<dyn FnMut(i32) -> usize>,
    /// 参照カウントの増加。
    pub add_ref: Box<dyn FnMut(usize)>,
    /// 2引数呼び出し（0, 0 で呼ばれる）。
    pub call2: Box<dyn FnMut(i32, i32)>,
    /// 1引数呼び出し（1 で呼ばれる）。
    pub call1: Box<dyn FnMut(i32)>,
}

/// 構築結果。
pub struct Constructed {
    /// vtable トークン。
    pub vtable: usize,
    /// リストのアイテム列。
    pub list_items: Vec<usize>,
}

/// 0x00461930 のコンストラクタ相当: vtable を設定し、空リストを作り、
/// get_ref(-1) の参照を加算してリスト末尾へ追加し、call2(0,0), call1(1) を呼ぶ。
pub fn construct(seams: &mut SourceSeams) -> Constructed {
    let mut made = Constructed { vtable: LIST_VTABLE_TOKEN, list_items: Vec::new() };
    let reference = (seams.get_ref)(-1);
    (seams.add_ref)(reference);
    made.list_items.push(reference);
    (seams.call2)(0, 0);
    (seams.call1)(1);
    made
}

// ---------- 0x00472af0 ----------

/// リセット対象オブジェクト。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ResetObj {
    /// トークン。
    pub token: usize,
    /// 親を持つか。
    pub has_parent: bool,
}

/// リセット対象スロット。
#[derive(Default, Clone, Copy)]
pub struct ResetSlot {
    /// キー。
    pub key: i32,
    /// ハンドルトークン。
    pub handle: Option<usize>,
    /// オブジェクト。
    pub object: Option<ResetObj>,
}

/// 0x00472af0 の seam 群。
pub struct ResetSeams {
    /// ロック取得。
    pub lock: Box<dyn FnMut()>,
    /// ロック解放。
    pub unlock: Box<dyn FnMut()>,
    /// オブジェクトの切り離し。
    pub detach_obj: Box<dyn FnMut(usize)>,
    /// キュー経由かどうか。
    pub use_queue: Box<dyn Fn() -> bool>,
    /// 収集処理。
    pub collect: Box<dyn FnMut(usize)>,
    /// マネージャからの除去。
    pub manager_remove: Box<dyn FnMut(usize)>,
    /// 親からの切り離し。
    pub detach_parent: Box<dyn FnMut(usize)>,
    /// キューへの登録。
    pub queue: Box<dyn FnMut(usize)>,
    /// ハンドルから値を得る。
    pub handle_value: Box<dyn FnMut(usize) -> usize>,
    /// ハンドル値の解放（値, 1, 1 相当）。
    pub release_handle: Box<dyn FnMut(usize)>,
}

/// 0x00472af0 の所有者（2x20 スロット）。
#[derive(Default)]
pub struct ResetOwner {
    /// スロット群。
    pub slots: [[ResetSlot; 20]; 2],
}

fn reset_slot(slot: &mut ResetSlot, seams: &mut ResetSeams) {
    if let Some(obj) = slot.object {
        (seams.detach_obj)(obj.token);
        if !(seams.use_queue)() {
            (seams.collect)(obj.token);
            (seams.manager_remove)(obj.token);
            if obj.has_parent {
                (seams.detach_parent)(obj.token);
            }
        } else {
            (seams.queue)(obj.token);
        }
        let value = (seams.handle_value)(slot.handle.unwrap_or(0));
        (seams.release_handle)(value);
        slot.object = None;
    }
    slot.key = 0;
    slot.handle = None;
}

impl ResetOwner {
    /// 0x00472af0: ロックし、slots[0][i] と slots[1][i] を交互に全て
    /// リセットして、アンロックする。
    pub fn reset_all(&mut self, seams: &mut ResetSeams) {
        (seams.lock)();
        for i in 0..20 {
            reset_slot(&mut self.slots[0][i], seams);
            reset_slot(&mut self.slots[1][i], seams);
        }
        (seams.unlock)();
    }
}

// ---------- 0x0047ff70 ----------

/// 単方向リストのノード（アリーナ内インデックスで連結）。
pub struct SimpleNode {
    /// アイテムトークン。
    pub item: Option<usize>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// 追加リストの情報。
pub struct ExtraInfo {
    /// 値トークン。
    pub lev: Option<usize>,
    /// 空かどうか。
    pub empty: bool,
}

/// 0x0047ff70 の世界。
pub struct ExtraWorld {
    /// ノード群。
    pub nodes: Vec<SimpleNode>,
    /// 先頭ノードのインデックス。
    pub head: usize,
    /// 追加リスト情報。
    pub extras: Vec<ExtraInfo>,
    /// トークンから情報インデックスへの対応。
    pub token_index: Vec<(usize, usize)>,
}

impl ExtraWorld {
    /// アイテム列からセンチネル付きリストを作る。
    pub fn new(items: Vec<usize>) -> Self {
        let mut nodes: Vec<SimpleNode> = items
            .iter()
            .enumerate()
            .map(|(i, item)| SimpleNode {
                item: Some(*item),
                next: Some(i + 1),
            })
            .collect();
        nodes.push(SimpleNode { item: None, next: None });
        ExtraWorld { nodes, head: 0, extras: Vec::new(), token_index: Vec::new() }
    }
    fn extra_empty(&self, token: usize) -> bool {
        self.token_index
            .iter()
            .find(|(t, _)| *t == token)
            .map(|(_, i)| self.extras[*i].empty)
            .unwrap_or(false)
    }
}

/// 0x0047ff70 の seam 群。
pub struct ExtraSeams {
    /// 追加リストから値を引く（原典は2回呼ぶ）。
    pub get_lev: Box<dyn Fn(usize) -> Option<usize>>,
    /// フラグ設定（extra, 値, 0）。
    pub mark: Box<dyn FnMut(usize, usize, i32)>,
    /// ノード破棄。
    pub destroy_node: Box<dyn FnMut(usize)>,
}

/// リストから値を除去する（対象関数のリスト除去相当）。
fn remove_from_list(world: &mut ExtraWorld, value: usize, seams: &mut ExtraSeams) {
    let head = world.head;
    if world.nodes[head].next.is_none() && world.nodes[head].item.is_none() {
        return;
    }
    let mut previous = head;
    let mut current = head;
    while world.nodes[current].item != Some(value) {
        previous = current;
        match world.nodes[current].next {
            Some(n) => current = n,
            None => return,
        }
    }
    if current == head {
        if let Some(following) = world.nodes[head].next {
            let f_item = world.nodes[following].item;
            let f_next = world.nodes[following].next;
            world.nodes[head].next = f_next;
            world.nodes[head].item = f_item;
            world.nodes[following].next = None;
            (seams.destroy_node)(following);
        } else {
            world.nodes[head].item = None;
        }
    } else {
        let next = world.nodes[current].next;
        world.nodes[previous].next = next;
        world.nodes[current].next = None;
        (seams.destroy_node)(current);
    }
}

/// 0x0047ff70: 値を持つ追加リストを探してフラグを設定し、空なら除去する。
/// 処理後は走査を先頭の次から再開する（原典の node=lists→GetNext 相当）。
pub fn find_extra(world: &mut ExtraWorld, seams: &mut ExtraSeams) -> Option<usize> {
    let mut result: Option<usize> = None;
    let mut node = Some(world.head);
    while let Some(idx) = node {
        let item = world.nodes[idx].item;
        match item {
            None => break,
            Some(extra) => {
                if let Some(lev) = (seams.get_lev)(extra) {
                    let lev = (seams.get_lev)(extra).unwrap_or(lev);
                    result = Some(lev);
                    (seams.mark)(extra, lev, 0);
                    if world.extra_empty(extra) {
                        remove_from_list(world, extra, seams);
                    }
                    node = Some(world.head);
                }
            }
        }
        node = world.nodes[node.unwrap()].next;
    }
    result
}

// ---------- 0x00477d90 ----------

/// 探索ノード。
pub struct SearchNode {
    /// 所有者のインデックス。
    pub owner: Option<usize>,
}

/// 0x00477d90 の世界。
pub struct SearchWorld {
    /// ノード群。
    pub nodes: Vec<SearchNode>,
    /// 所有者ごとの子ノード列。
    pub owners: Vec<Vec<usize>>,
    /// ノードの判定 seam。
    pub check: Box<dyn Fn(usize) -> i32>,
}

/// 0x00477d90: ノードを判定し、0 なら所有者の子を順に再帰して最初の非0を返す。
pub fn search_value(world: &SearchWorld, node: Option<usize>) -> i32 {
    let mut result = 0;
    if let Some(idx) = node {
        result = (world.check)(idx);
        if result == 0 {
            if let Some(owner) = world.nodes[idx].owner {
                for child in &world.owners[owner] {
                    result = search_value(world, Some(*child));
                    if result != 0 {
                        break;
                    }
                }
            }
        }
    }
    result
}
