//! 第三群: 経路データの結合・複製、判定木の走査、三角形バッファ追加。
//! 未同定の呼び先は全て seam として受け取る。値は発明しない。

/// 要素 (3 ワード)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Elem {
    pub field0: i32,
    pub field4: i32,
    pub field8: i32,
}

/// 経路エントリ (25 ワード)。
pub type Entry = [i32; 25];

/// 経路データ (0x00aa8e30 の結合元・先)。
#[derive(Clone, Debug, Default)]
pub struct NavData {
    pub flag0: u8,
    pub entries: Vec<Entry>,
    /// エントリ配列の容量相当 (フィールド 0x10)。
    pub entry_capacity: i32,
    pub elems: Vec<Elem>,
    /// 要素配列の容量相当 (フィールド 0x20)。
    pub elem_capacity: i32,
    /// エントリ数 (フィールド 0x24)。
    pub entry_count: i32,
    /// 要素数 (フィールド 0x28)。
    pub elem_count: i32,
}

/// 0x00aa8e30: 相手の要素数+自要素数+1 が要素容量以上なら要素拡張 seam
/// (容量 + max(相手要素数+1, 10), true) を、エントリ側も同様に
/// (容量 + max(相手エントリ数+1, 4), true) を呼ぶ。flag0 を 0 にし、
/// 要素は field0 だけを、エントリは丸ごとを自データの末尾へ写す。
/// 自エントリ数が 0 でなければ、追加範囲の要素を走査し、種別 7/8 の
/// 次要素の field0 へ自エントリ数を加えて 1 つ飛ばす。最後に両方の
/// 件数を加算する。
pub fn merge_nav(
    this: &mut NavData,
    other: &NavData,
    grow_elems: &mut dyn FnMut(&mut Vec<Elem>, i32, bool),
    grow_entries: &mut dyn FnMut(&mut Vec<Entry>, i32, bool),
) {
    if other.elem_count + this.elem_count + 1 >= this.elem_capacity {
        let extra = if other.elem_count + 1 > 10 { other.elem_count + 1 } else { 10 };
        let new_cap = this.elem_capacity + extra;
        grow_elems(&mut this.elems, new_cap, true);
        this.elem_capacity = new_cap;
    }
    if other.entry_count + this.entry_count + 1 >= this.entry_capacity {
        let extra = if other.entry_count + 1 > 4 { other.entry_count + 1 } else { 4 };
        let new_cap = this.entry_capacity + extra;
        grow_entries(&mut this.entries, new_cap, true);
        this.entry_capacity = new_cap;
    }
    this.flag0 = 0;
    for cf in 0..other.elem_count {
        let v = other.elems[cf as usize].field0;
        this.elems[(this.elem_count + cf) as usize].field0 = v;
    }
    for q in 0..other.entry_count {
        let e = other.entries[q as usize];
        this.entries[(this.entry_count + q) as usize] = e;
    }
    if this.entry_count != 0 {
        let mut b = this.elem_count;
        while b < this.elem_count + other.elem_count {
            match this.elems[b as usize].field0 {
                7 | 8 => {
                    this.elems[(b + 1) as usize].field0 += this.entry_count;
                    b += 1;
                }
                _ => {}
            }
            b += 1;
        }
    }
    this.elem_count += other.elem_count;
    this.entry_count += other.entry_count;
}

/// 要素配列 (0x00aa85b0 の内側)。確保・拡張・解放は seam。
#[derive(Clone, Debug, Default)]
pub struct ElemArray {
    pub data: Vec<Elem>,
    pub size: u32,
    pub capacity: u32,
}

impl ElemArray {
    /// サイズ設定: 0 ならバッファがあれば解放 seam を呼び全て 0 にする。
    /// 容量超過なら確保 seam (容量 0 の時) か拡張 seam を呼び、容量と
    /// サイズを新値にする。縮小時はサイズだけ下げ、1/4 以下なら拡張
    /// seam で容量も縮める。それ以外はサイズだけ合わせる。
    pub fn set_size(
        &mut self,
        count: u32,
        allocate: &mut dyn FnMut(u32) -> Vec<Elem>,
        regrow: &mut dyn FnMut(&mut Vec<Elem>, u32, u32),
        free: &mut dyn FnMut(Vec<Elem>),
    ) {
        if count == 0 {
            if self.capacity != 0 || !self.data.is_empty() {
                let old = std::mem::take(&mut self.data);
                free(old);
                self.capacity = 0;
                self.size = 0;
            }
            return;
        }
        if count > self.capacity {
            if self.capacity == 0 {
                self.data = allocate(count);
            } else {
                regrow(&mut self.data, count, self.size);
            }
            self.capacity = count;
            self.size = count;
        } else if count < self.size {
            self.size = count;
            if count <= self.capacity >> 2 {
                regrow(&mut self.data, count, count);
                self.capacity = count;
            }
        } else {
            self.size = count;
        }
    }
}

/// 経路データ一式 (0x00aa85b0 の複製元・先)。
#[derive(Clone, Debug, Default)]
pub struct NavFull {
    pub flag0: u8,
    pub entries: Vec<Entry>,
    /// エントリ件数相当 (フィールド 0x10)。
    pub entry_span: u32,
    pub elems: ElemArray,
    pub field24: i32,
    pub field28: i32,
    pub field2c: i32,
    pub payload: [i32; 25],
    pub vector: [i32; 3],
}

/// 0x00aa85b0: スカラ類 (field28、field24、field2c、ベクトル、ペイロード、
/// flag0 の順) を写し、相手の要素配列を自容量分のサイズに合わせ、
/// 容量件数だけ要素の field0/field4/field8 を写す。次にエントリ拡張
/// seam (自 entry_span, true) を呼び、entry_span 件のエントリを写す。
#[allow(clippy::too_many_arguments)]
pub fn copy_nav(
    this: &NavFull,
    dst: &mut NavFull,
    allocate: &mut dyn FnMut(u32) -> Vec<Elem>,
    regrow: &mut dyn FnMut(&mut Vec<Elem>, u32, u32),
    free: &mut dyn FnMut(Vec<Elem>),
    grow_entries: &mut dyn FnMut(&mut Vec<Entry>, i32, bool),
) {
    dst.field28 = this.field28;
    dst.field24 = this.field24;
    dst.field2c = this.field2c;
    dst.vector = this.vector;
    dst.payload = this.payload;
    dst.flag0 = this.flag0;
    dst.elems.set_size(this.elems.capacity, allocate, regrow, free);
    for i in 0..this.elems.capacity as usize {
        dst.elems.data[i].field0 = this.elems.data[i].field0;
        dst.elems.data[i].field4 = this.elems.data[i].field4;
        dst.elems.data[i].field8 = this.elems.data[i].field8;
    }
    grow_entries(&mut dst.entries, this.entry_span as i32, true);
    for i in 0..this.entry_span as usize {
        dst.entries[i] = this.entries[i];
    }
}

/// 判定木のノード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DecisionNode {
    pub node_type: i32,
    pub true_index: i32,
    pub false_index: i32,
}

/// 0x00aa7e80: 範囲検査を省略しない場合は問い合わせ seam で先に判定し、
/// 真でノードがあれば木を辿る。種別 7 は次のノードが指すボリュームで
/// 位置判定 seam、種別 8 は包含判定 seam の否定、それ以外は不通過として
/// true/false インデックスへ進む。終端 (種別 2/3) に着いたら種別 2 の
/// ときだけ真。
#[allow(clippy::too_many_arguments)]
pub fn eval_decision_tree(
    skip_bounds: bool,
    nodes: &[DecisionNode],
    volumes: &[u32],
    root_index: i32,
    bounds_check: &mut dyn FnMut() -> bool,
    point_check: &mut dyn FnMut(u32) -> bool,
    contains_check: &mut dyn FnMut(u32) -> bool,
) -> bool {
    let mut result = true;
    if !skip_bounds {
        result = bounds_check();
    }
    if result && !nodes.is_empty() {
        let mut index = root_index;
        while nodes[index as usize].node_type != 2 && nodes[index as usize].node_type != 3 {
            let mut passed = false;
            match nodes[index as usize].node_type {
                7 => {
                    let next = nodes[(index + 1) as usize];
                    let volume = volumes[next.node_type as usize];
                    passed = point_check(volume);
                }
                8 => {
                    let next = nodes[(index + 1) as usize];
                    let volume = volumes[next.node_type as usize];
                    passed = !contains_check(volume);
                }
                _ => {}
            }
            index = if passed {
                nodes[index as usize].true_index
            } else {
                nodes[index as usize].false_index
            };
        }
        result = nodes[index as usize].node_type == 2;
    }
    result
}

/// 0x00aa7d80: 問い合わせベクトルが無いか w が 0 なら false。ベクトルを
/// 写し、ルートを省略しない場合はルートエントリで評価 seam を呼ぶ。
/// 真でノードがあれば木を辿る: 種別 7/8 は次のノードの種別で引いた
/// エントリを使い、それぞれ評価 seam A/B を呼ぶ。それ以外は不通過。
/// 終端では種別 2 のときだけ真。
#[allow(clippy::too_many_arguments)]
pub fn eval_sphere_tree(
    query_vector: Option<[f32; 4]>,
    skip_root: bool,
    nodes: &[DecisionNode],
    entries: &[u32],
    root_entry: u32,
    root_index: i32,
    eval_root: &mut dyn FnMut([f32; 4], u32) -> bool,
    eval_a: &mut dyn FnMut([f32; 4], u32) -> bool,
    eval_b: &mut dyn FnMut([f32; 4], u32) -> bool,
) -> bool {
    let vector = match query_vector {
        Some(v) if v[3] != 0.0 => v,
        _ => return false,
    };
    let mut result = true;
    if !skip_root {
        result = eval_root(vector, root_entry);
    }
    if result && !nodes.is_empty() {
        let mut i = root_index as usize;
        while nodes[i].node_type != 2 && nodes[i].node_type != 3 {
            let mut passed = false;
            match nodes[i].node_type {
                7 => {
                    let entry = entries[nodes[i + 1].node_type as usize];
                    passed = eval_a(vector, entry);
                }
                8 => {
                    let entry = entries[nodes[i + 1].node_type as usize];
                    passed = eval_b(vector, entry);
                }
                _ => {}
            }
            i = if passed {
                nodes[i].true_index as usize
            } else {
                nodes[i].false_index as usize
            };
        }
        result = nodes[i].node_type == 2;
    }
    result
}

/// 三角形レコード (25 ワード)。
pub type TriRecord = [i32; 25];

/// 三角形バッファ (0x00aa87c0)。
#[derive(Clone, Debug, Default)]
pub struct TriBuffer {
    pub records: Vec<TriRecord>,
    pub record_capacity: i32,
    pub record_count: i32,
    pub items: Vec<Elem>,
    pub item_capacity: i32,
    pub item_count: i32,
    pub direction: [f32; 3],
}

/// 0x00aa87c0: アイテム数が容量-2 以上ならアイテム拡張 seam
/// (容量+10, 1)、レコード数が容量-1 以上ならレコード拡張 seam
/// (容量+4, 1) を呼ぶ。三角形取得 seam、平面化 seam の順に呼び、
/// アイテムへ種別 7 とレコード番号を続けて書き、方向ベクトルを
/// 3 ワード組として記録 seam へ渡す。方向と平面の内積から平面定数を
/// 引いた絶対値が 5.0 を超えればレコード末尾へ 0x3f、そうでなければ
/// 0 を書く。最後にレコード数を増やす。
#[allow(clippy::too_many_arguments)]
pub fn add_triangle(
    this: &mut TriBuffer,
    grow_items: &mut dyn FnMut(&mut Vec<Elem>, i32, i32),
    grow_records: &mut dyn FnMut(&mut Vec<TriRecord>, i32, i32),
    get_tri: &mut dyn FnMut() -> [[f32; 3]; 4],
    make_plane: &mut dyn FnMut([f32; 3], [f32; 3], [f32; 3]) -> [f32; 4],
    write_record: &mut dyn FnMut([i32; 3], &mut TriRecord),
) {
    if this.item_count + 2 >= this.item_capacity {
        let cap = this.item_capacity + 10;
        grow_items(&mut this.items, cap, 1);
        this.item_capacity = cap;
    }
    if this.record_count + 1 >= this.record_capacity {
        let cap = this.record_capacity + 4;
        grow_records(&mut this.records, cap, 1);
        this.record_capacity = cap;
    }
    let tri = get_tri();
    let plane = make_plane(tri[0], tri[1], tri[2]);
    this.items[this.item_count as usize].field0 = 7;
    this.item_count += 1;
    this.items[this.item_count as usize].field0 = this.record_count;
    this.item_count += 1;
    let params = [
        this.direction[0].to_bits() as i32,
        this.direction[1].to_bits() as i32,
        this.direction[2].to_bits() as i32,
    ];
    let rc = this.record_count as usize;
    write_record(params, &mut this.records[rc]);
    let mut distance =
        this.direction[1] * plane[1] + this.direction[0] * plane[0] + this.direction[2] * plane[2];
    distance -= plane[3];
    distance = distance.abs();
    if distance > 5.0 {
        this.records[rc][24] = 0x3f;
    } else {
        this.records[rc][24] = 0;
    }
    this.record_count += 1;
}
