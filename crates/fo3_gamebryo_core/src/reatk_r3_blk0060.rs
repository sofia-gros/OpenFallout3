//! REATK-R3: 原典ファイル f3blk_00600000 系の8行の下書き。
//! 根拠: f3_decomp の各本体。依存先は named seam（クロージャ）。

/// オフセット 0xb0 のフィールドを持つ所有者。
pub struct FieldB0 {
    /// 対象フィールド
    pub field_b0: i32,
}

/// 本体: フィールドへ 0xdc4dc0 を代入し、その後に後続処理（seam、現代化層）を呼ぶ。
pub fn reset_field_b0(owner: &mut FieldB0, next: &mut dyn FnMut()) {
    owner.field_b0 = 0xdc4dc0;
    next();
}

/// リストノード（値の組と次要素）。
pub struct ListNode {
    /// 値
    pub value: (i32, i32),
    /// 次ノード
    pub next: Option<Box<ListNode>>,
}

/// 先頭取り出しの所有者。
pub struct PopOwner {
    /// 先頭ノード
    pub head: Option<Box<ListNode>>,
}

/// 先頭取り出し: ノードがあれば値を出力へコピーし、先頭を次へ進め、
/// 取り外したノードをプールへ返し（seam、現代化層）て true。
/// 無ければ false。
pub fn pop_front(owner: &mut PopOwner, out: &mut (i32, i32), pool_free: &mut dyn FnMut(ListNode)) -> bool {
    if let Some(mut node) = owner.head.take() {
        *out = node.value;
        owner.head = node.next.take();
        pool_free(*node);
        return true;
    }
    false
}

/// 末尾追加ノード。
pub struct AppendNode {
    /// 第1値
    pub first: i32,
    /// 第2値
    pub second: i32,
    /// 次ノード
    pub next: Option<Box<AppendNode>>,
}

/// 末尾追加の所有者。元の末尾ポインタは内部表現であり、
/// ここでは末尾走査で同じ並びを再現する。
pub struct AppendOwner {
    /// 先頭ノード
    pub head: Option<Box<AppendNode>>,
}

/// 末尾追加: プール（seam）が存在し、値の組を保存した上で
/// プール確保が成功した場合だけ、値を書き戻したノードを末尾へ連結し、
/// 次要素を空にして true。それ以外は false。
pub fn append_node(
    owner: &mut AppendOwner,
    mut value: Option<Box<AppendNode>>,
    pool: Option<&mut dyn FnMut(&mut Option<Box<AppendNode>>) -> bool>,
) -> bool {
    if let Some(pool_alloc) = pool {
        let (first, second) = match &value {
            Some(n) => (n.first, n.second),
            None => (0, 0),
        };
        if pool_alloc(&mut value) {
            if let Some(node) = &mut value {
                node.first = first;
                node.second = second;
                node.next = None;
            }
            // 末尾へ連結する（元の *tail = node; tail = &node->next と同じ結果）
            let mut cur = &mut owner.head;
            while let Some(n) = cur {
                cur = &mut n.next;
            }
            *cur = value;
            return true;
        }
    }
    false
}

/// 番号付き要素。
pub struct IndexedItem {
    /// 番号
    pub index: u32,
}

/// 要素列。
pub struct Entries {
    /// 要素列
    pub data: Vec<IndexedItem>,
}

/// 挿入と再採番: 挿入（seam、移植済み）を行い、その後
/// 挿入位置から末尾まで各要素の番号を位置で上書きする。
pub fn insert_and_reindex(
    entries: &mut Entries,
    index: usize,
    item: IndexedItem,
    insert: &mut dyn FnMut(&mut Entries, usize, IndexedItem),
) {
    insert(entries, index, item);
    for i in index..entries.data.len() {
        entries.data[i].index = i as u32;
    }
}

/// 内側呼び出し: 引数 0xfa3 で内側（seam、移植済み）を呼ぶだけ。
pub fn call_inner_6187(inner: &mut dyn FnMut(i32)) {
    inner(0xfa3);
}

/// フラグ確認: 取得関数（seam、移植済み）を引数 0x41d で呼び、
/// 結果が 0 でないかを返す。
pub fn check_flag_619b(lookup: &mut dyn FnMut(i32) -> i32) -> bool {
    lookup(0x41d) != 0
}

/// モード所有者。
pub struct ModeOwner {
    /// モード
    pub mode: i8,
}

/// モード設定: モードを代入し、タイル取得（seam、移植済み、引数 0x3ff）が
/// 成功すればメニュー取得（seam）を試し、成功すれば
/// ハンドラ（seam、仮想呼び出し）を (モード+0x1c, 0) で呼ぶ。
pub fn set_mode_61e(
    owner: &mut ModeOwner,
    new_mode: i8,
    get_tile: &mut dyn FnMut(i32) -> Option<u32>,
    get_menu: &mut dyn FnMut(u32) -> Option<u32>,
    handle_click: &mut dyn FnMut(u32, i32, i32),
) {
    owner.mode = new_mode;
    if let Some(tile) = get_tile(0x3ff) {
        if let Some(menu) = get_menu(tile) {
            handle_click(menu, new_mode as i32 + 0x1c, 0);
        }
    }
}

/// 段階丸め（移植済み依存の本体が原典単位内に見える形）:
/// ratio=value/step、count は ratio の整数部、
/// 小数部が 0.5 以上なら count を1増やし、count*step を返す。
fn round_to_step(value: f32, step: f32) -> f32 {
    let ratio = value / step;
    let mut count = ratio as i32;
    count += if ratio - count as f32 >= 0.5 { 1 } else { 0 };
    count as f32 * step
}

/// チャンネルをバイトへ: round_to_step(channel*255, 1) を符号なしへ変換。
fn color_to_byte(channel: f32) -> u32 {
    round_to_step(channel * 255.0, 1.0) as u32
}

/// 色のパック: 各チャンネルをバイト化して
/// (r<<24)|(g<<16)|(b<<8)|0xff を作り、設定（seam、仮想呼び出し）へ渡す。
pub fn pack_color_61f(r: f32, g: f32, b: f32, set_packed: &mut dyn FnMut(u32)) {
    let packed = ((color_to_byte(r) & 0xff) << 24)
        | ((color_to_byte(g) & 0xff) << 16)
        | ((color_to_byte(b) & 0xff) << 8)
        | 0xff;
    set_packed(packed);
}
