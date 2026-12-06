//! m01: 0x004646a0, 0x004776e0, 0x0047e9d0, 0x0047b860, 0x00474e90 の下書き。
//! 未同定の呼び出し先は named seam（クロージャ）として差し込む。

// ---------- 0x004646a0 ----------

/// リストノード。item=0 かつ next なしが空（原典の IsEmpty 相当）。
pub struct DrainNode {
    /// アイテムトークン（0 は空）。
    pub item: usize,
    /// 次ノード。
    pub next: Option<Box<DrainNode>>,
}

impl DrainNode {
    /// テスト用: アイテム列から末尾センチネル付きチェーンを作る。
    pub fn chain(items: Vec<usize>) -> DrainNode {
        let mut node = DrainNode { item: 0, next: None };
        for item in items.into_iter().rev() {
            node = DrainNode { item, next: Some(Box::new(node)) };
        }
        node
    }
    /// 空判定。
    pub fn is_empty(&self) -> bool {
        self.next.is_none() && self.item == 0
    }
    /// 先頭を取り除く（原典 RemoveHead: 次ノードの item を引き継ぎ、次ノードを破棄）。
    pub fn remove_head(&mut self, destroy_node: &mut dyn FnMut(usize)) {
        if let Some(mut n) = self.next.take() {
            self.next = n.next.take();
            self.item = n.item;
            destroy_node(n.item);
        } else {
            self.item = 0;
        }
    }
}

/// 0x004646a0 の seam 群。
pub struct DrainSeams {
    /// 所有者の真偽判定。
    pub check_flag: Box<dyn FnMut() -> bool>,
    /// アイテムから値を引く。
    pub lookup: Box<dyn FnMut(usize) -> i32>,
    /// 値と flag の適用。
    pub apply: Box<dyn FnMut(i32, bool)>,
    /// アイテムの解放。
    pub free_item: Box<dyn FnMut(usize)>,
    /// ノード破棄（デストラクタ相当）。
    pub destroy_node: Box<dyn FnMut(usize)>,
}

/// 0x004646a0: リストが空になるまで item を処理し、最後にリスト自体を破棄する。
/// タグスコープ 0x33 は開始時に設定し終了時に復元する。
pub fn drain_list(list: Option<Box<DrainNode>>, seams: &mut DrainSeams, tag: &mut i32) {
    let mut list = match list {
        Some(l) => l,
        None => return,
    };
    let old_tag = *tag;
    *tag = 0x33;
    let flag = (seams.check_flag)();
    while !list.is_empty() {
        let item = list.item;
        let value = (seams.lookup)(item);
        (seams.apply)(value, flag);
        (seams.free_item)(item);
        list.remove_head(&mut seams.destroy_node);
    }
    (seams.destroy_node)(list.item);
    *tag = old_tag;
}

// ---------- 0x004776e0 ----------

/// 0x004776e0 の所有者。slots は走査対象配列、bound はその上限。
pub struct ProbeOwner {
    /// 配列の上限。
    pub bound: usize,
    /// 走査対象スロット。
    pub slots: Vec<i32>,
    /// 仮想関数の seam（インデックス計算用）。
    pub index_of: Box<dyn Fn(i32) -> i32>,
}

/// 0x004776e0: 結果テーブル先頭が非0ならそれを返し、そうでなければ
/// index_of(table[1])+1 から slots を走査して最初の非0を返す。
pub fn probe_table(
    table: &[i32; 5],
    owner: &mut ProbeOwner,
    value: &mut i32,
    values: &mut [i32; 3],
) -> Option<i32> {
    *value = table[1];
    *values = [table[2], table[3], table[4]];
    let found = table[0];
    if found != 0 {
        return Some(found);
    }
    let mut index = ((owner.index_of)(table[1]) as u32 as usize).wrapping_add(1);
    if index < owner.bound {
        loop {
            let found = owner.slots[index];
            if found != 0 {
                return Some(found);
            }
            index += 1;
            if index >= owner.bound {
                break;
            }
        }
    }
    None
}

// ---------- 0x0047e9d0 ----------

/// フォーム（参照IDのみモデル化）。
pub struct Form {
    /// 参照ID。
    pub ref_id: u32,
}

/// コンテナエントリ。
pub struct ContainerEntry {
    /// 個数。
    pub count: i32,
    /// フォームのインデックス。
    pub form: usize,
}

/// インベントリエントリ。
pub struct InvEntry {
    /// フォームのインデックス。
    pub form: usize,
    /// 個数差分。
    pub count_delta: i32,
    /// 追加リストのトークン列（None が各ノードの空スロット）。
    pub extras: Vec<Option<usize>>,
}

/// 0x0047e9d0 のインベントリ全体。
pub struct Inventory {
    /// コンテナのノード列（末尾の None はセンチネル）。None はコンテナ自体が無い場合。
    pub container: Option<Vec<Option<ContainerEntry>>>,
    /// フォーム表。
    pub forms: Vec<Form>,
    /// エントリのノード列（末尾の None はセンチネル）。
    pub entries: Vec<Option<InvEntry>>,
    /// 追加リストからフォームを引く seam（原典は2回呼ぶ）。
    pub extra_form: Box<dyn Fn(usize) -> Option<usize>>,
}

/// ノード列の走査（末尾センチネルで停止）。
fn node_items<'a, T>(nodes: &'a [Option<T>]) -> impl Iterator<Item = &'a T> {
    let len = nodes.len();
    nodes.iter().enumerate().filter_map(move |(i, n)| {
        if i + 1 == len && n.is_none() {
            None
        } else {
            n.as_ref()
        }
    })
}

/// 0x0047e9d0: 指定 refID を実効個数 >0 で所持していれば true。
/// 原典はコンテナが無い場合に NULL 解参照する（未定義動作のため、ここでは
/// 第1ループをスキップとして記録のみ）。
pub fn has_ref_id(inv: &Inventory, ref_id: u32) -> bool {
    let mut count: i32 = 0;
    if let Some(nodes) = &inv.container {
        for ce in node_items(nodes) {
            let form = &inv.forms[ce.form];
            if form.ref_id == ref_id {
                let entry = inv
                    .entries
                    .iter()
                    .filter_map(|n| n.as_ref())
                    .find(|e| e.form == ce.form);
                let base = ce.count;
                if base < 0 {
                    return true;
                }
                if let Some(e) = entry {
                    if e.count_delta + base != 0 {
                        count += e.count_delta + base;
                    } else {
                        count += base;
                    }
                } else {
                    count += base;
                }
                if count > 0 {
                    return true;
                }
            }
        }
    }
    for entry in node_items(&inv.entries) {
        for extra in entry.extras.iter().filter_map(|x| *x) {
            if let Some(f) = (inv.extra_form)(extra) {
                if let Some(f2) = (inv.extra_form)(extra) {
                    let _ = f;
                    if inv.forms[f2].ref_id == ref_id {
                        return true;
                    }
                }
            }
        }
    }
    false
}

// ---------- 0x0047b860 ----------

/// 0x0047b860 のグリッド。全セル処理の seam を持つ。
pub struct GridDispose {
    /// 辺の長さ。
    pub dim: usize,
    /// セル（行優先 dim*x+y）。値はセルトークン。
    pub cells: Vec<Option<usize>>,
    /// 処理済みフラグ。
    pub done: bool,
    /// セルからオブジェクトを引く seam。
    pub cell_object: Box<dyn FnMut(usize) -> usize>,
    /// オブジェクトの破棄 seam。
    pub object_dispose: Box<dyn FnMut(usize)>,
    /// セル自体の破棄 seam。
    pub cell_dispose: Box<dyn FnMut(usize)>,
}

impl GridDispose {
    /// 0x0047b860: done でなければ全セルを x 外側・y 内側順に処理し done を立てる。
    /// タグスコープ 0x1b を設定し終了時に復元する。
    pub fn dispose_all(&mut self, tag: &mut i32) {
        if self.done {
            return;
        }
        let old_tag = *tag;
        *tag = 0x1b;
        let n = self.dim;
        for x in 0..n {
            for y in 0..n {
                if let Some(cell) = self.cells[n * x + y] {
                    let object = (self.cell_object)(cell);
                    (self.object_dispose)(object);
                    (self.cell_dispose)(cell);
                }
            }
        }
        self.done = true;
        *tag = old_tag;
    }
}

// ---------- 0x00474e90 ----------

/// 参照リストのノード。
pub struct RefList {
    /// アイテムトークン。
    pub item: Option<usize>,
    /// 次ノード。
    pub next: Option<Box<RefList>>,
}

impl RefList {
    /// 空判定（次がなく item もない）。
    pub fn is_empty(&self) -> bool {
        self.next.is_none() && self.item.is_none()
    }
    /// 空になるまで先頭除去 seam を呼ぶ。
    pub fn remove_all(&mut self, remove_head: &mut dyn FnMut(&mut RefList)) {
        while !self.is_empty() {
            remove_head(self);
        }
    }
}

/// 0x00474e90 の所有者。
pub struct RefListOwner {
    /// ヘッダトークン。
    pub header: usize,
    /// 参照リスト。
    pub list: RefList,
}

impl RefListOwner {
    /// 0x00474e90 のデストラクタ相当: header を 0 にし、リストを全除去する。
    pub fn destroy(&mut self, remove_head: &mut dyn FnMut(&mut RefList)) {
        self.header = 0;
        self.list.remove_all(remove_head);
    }
}
