//! UI 状態ゲート・メニュー可視性・ピック振り分け (原典アドレスは証拠コメントに記載)。

// 0x0061b960: 有効な状態で kind が 2 か 3 の場合だけ真。
pub struct KindState { pub enabled: bool, pub kind: u32, pub field_c4: u32 }
pub fn kind_is_2_or_3_0061b960(state: Option<&KindState>) -> bool {
    match state { Some(s) if s.enabled => s.kind == 2 || s.kind == 3, _ => false }
}

// 0x00619ef0: 有効な状態の 0xc4 バイト目フィールドを返し、それ以外は 0。
pub fn field_c4_00619ef0(state: Option<&KindState>) -> u32 {
    match state { Some(s) if s.enabled => s.field_c4, _ => 0 }
}

// 0x0061aa80: 状態へ無条件に書く (原典は状態ポインタを無条件参照; 無い場合は原典 UB のため対象外)。
pub struct CursorState { pub x: f32, pub y: f32, pub enabled: u8, pub value: u32 }
pub fn set_cursor_0061aa80(state: &mut CursorState, enabled: u8, x: f32, y: f32, value: u32) {
    state.x = x; state.y = y; state.enabled = enabled; state.value = value;
}

// 0x0061b900: アクティブで保留が無い場合にタイルを引き、睡眠/待機メニューなら削除し、後処理を呼ぶ。
pub struct MenuManager { pub active: bool, pub pending: i32 }
pub fn close_sleep_wait_0061b900(
    manager: Option<&MenuManager>,
    lookup: &mut dyn FnMut(u32) -> Option<bool>, // tile id -> Some(is_sleep_wait_menu) if tile+menu exist
    events: &mut Vec<&'static str>,
) {
    if let Some(m) = manager {
        if m.active && m.pending == 0 {
            events.push("lookup");
            if let Some(is_sleep) = lookup(0x3f4) {
                if is_sleep { events.push("delete"); }
            }
            events.push("cleanup");
        }
    }
}

// 0x0061ac60: ID とマスクによる表示可否。Aggregate の再帰はシーム経由。
pub struct TileFlags { pub flags: u32 }
pub struct MaskManager { pub enabled: bool, pub mode: i32 }
pub fn mask_allowed_0061ac60(
    manager: Option<&MaskManager>, id: u32, mask: u32,
    lookup: &mut dyn FnMut(u32) -> Option<Option<TileFlags>>, // None=no tile, Some(None)=no value, Some(Some)=value
    table: &[u8; 60],
    recurse: &mut dyn FnMut(u32, u32) -> u8,
) -> u8 {
    let m = match manager { Some(m) if m.enabled => m, _ => return 0 };
    if id == 1 {
        if m.mode == 3 {
            if recurse(1003, mask) != 0 || recurse(1002, mask) != 0 || recurse(1035, mask) != 0 || recurse(1023, mask) != 0 {
                return 1;
            }
        }
        return 0;
    }
    if mask != 0 {
        if let Some(Some(v)) = lookup(id) {
            if v.flags & mask == 0 { return 0; }
        }
    }
    if id.wrapping_sub(1001) <= 59 { return table[(id - 1001) as usize]; }
    0
}

// 0x0061f4f0: 所有者→ワールド物体→衝突可能体→フィルター情報。途中の欠落は 0。
pub struct Collidable { pub filter_info: u32 }
pub struct WorldObject { pub collidable: Option<Collidable> }
pub struct FilterOwner { pub world: Option<WorldObject> }
pub fn collision_filter_0061f4f0(owner: Option<&FilterOwner>) -> u32 {
    match owner { Some(o) => match &o.world { Some(w) => match &w.collidable { Some(c) => c.filter_info, None => 0 }, None => 0 }, None => 0 }
}

// 0x0061c800: リスト全件へ per-item を呼び、最後に 2 物体のフラグ bit0 を設定/解除する。
pub struct FlagObject { pub flags: u32 }
pub struct ToggleState {
    pub enabled: bool,
    pub list: Vec<u32>,
    pub obj_a: Option<FlagObject>, // canon obj0A4 (processed first)
    pub obj_b: Option<FlagObject>, // canon obj084
}
pub fn toggle_all_0061c800(
    state: Option<&mut ToggleState>, first: bool, second: bool,
    action: &mut dyn FnMut(),
    per_item: &mut dyn FnMut(u32, bool, bool, i32),
) {
    let s = match state { Some(s) if s.enabled => s, _ => return };
    if first && !second { action(); }
    let items = std::mem::take(&mut s.list);
    for v in &items { per_item(*v, first, second, 1); }
    s.list = items;
    if !first && !second {
        if let Some(a) = &mut s.obj_a { a.flags &= !1; }
        if let Some(b) = &mut s.obj_b { b.flags &= !1; }
    } else {
        if let Some(a) = &mut s.obj_a { a.flags |= 1; }
        if let Some(b) = &mut s.obj_b { b.flags |= 1; }
    }
}

// 0x0061ca70: ロックを取り、保留ピックをモード別に処理し、見つかればクリアし、ロックを戻す。
pub struct PickGlobals {
    pub mode: i32, pub reference: Option<u32>, pub arg0: i32, pub arg1: i32, pub arg2: i32, pub arg3: i32,
    pub modal_count: i32,
}
pub struct PickSeams {
    pub pick_a: Box<dyn FnMut(Option<u32>, i32) -> i32>,
    pub pick_b: Box<dyn FnMut(Option<u32>) -> bool>,
    pub pick_c: Box<dyn FnMut(Option<u32>) -> bool>,
    pub modal_open: Box<dyn FnMut() -> bool>,
    pub pick_d: Box<dyn FnMut(Option<u32>, i32, i32) -> i32>,
    pub pick_e: Box<dyn FnMut(i32) -> i32>,
    pub pick_f: Box<dyn FnMut(i32, i32) -> bool>,
    pub side_effect: Box<dyn FnMut(i32)>,
    pub pick_g: Box<dyn FnMut() -> bool>,
}
pub fn dispatch_pick_0061ca70(g: &mut PickGlobals, seams: &mut PickSeams, events: &mut Vec<&'static str>) {
    events.push("lock");
    if g.mode != 0 && (g.modal_count == 0 || g.mode == 6 || g.mode == 7) {
        let mut found = false;
        match g.mode {
            1 => found = (seams.pick_a)(g.reference, g.arg3) != 0,
            2 => found = (seams.pick_b)(g.reference),
            3 => found = (seams.pick_c)(g.reference),
            4 => { if !(seams.modal_open)() { found = (seams.pick_d)(g.reference, g.arg0, g.arg1) != 0; } }
            5 => found = (seams.pick_e)(g.arg2) != 0,
            6 => { found = (seams.pick_f)(1, 0); if found { (seams.side_effect)(4); } }
            7 => found = (seams.pick_g)(),
            _ => {}
        }
        if found { g.mode = 0; g.reference = None; }
    }
    events.push("unlock");
}

// 0x0061c5b0: タイルと子タイルの表示トグルとカリング再計算。
pub struct VisTile {
    pub traits: std::collections::HashMap<i32, f32>,
    pub children: Vec<VisTile>,
    pub has_node: bool,
    pub culled: bool,
    pub sets: Vec<(i32, f32)>,
    pub enqueued: bool,
}
impl VisTile {
    pub fn new(faa: f32) -> Self {
        let mut t = std::collections::HashMap::new(); t.insert(0xfaa, faa); t.insert(0xfa3, 1.0); t.insert(0x1779, 1.0);
        VisTile { traits: t, children: Vec::new(), has_node: true, culled: false, sets: Vec::new(), enqueued: false }
    }
    fn trait_val(&self, k: i32) -> f32 { *self.traits.get(&k).unwrap_or(&0.0) }
    fn set_int(&mut self, k: i32, v: i32) { self.traits.insert(k, v as f32); self.sets.push((k, v as f32)); }
}
pub fn toggle_visibility_0061c5b0(tile: Option<&mut VisTile>, show: bool, alternate: bool, queue: bool) {
    let tile = match tile { Some(t) => t, None => return };
    let visible = tile.trait_val(0xfaa) == 112.0;
    if (alternate && !visible) || (!alternate && visible) { tile.set_int(0x1779, 0); } else { tile.set_int(0x1779, 1); }
    let mut i = 0;
    while i < tile.children.len() {
        let kind = tile.children[i].trait_val(0xfaa);
        let is_queued = kind == 110.0;
        let is_second = kind == 111.0;
        if is_queued {
            if show {
                tile.children[i].set_int(0x1779, 1);
                if queue && !alternate && !visible { tile.children[i].enqueued = true; }
            } else { tile.children[i].set_int(0x1779, 0); }
        }
        if is_second {
            if !show { tile.children[i].set_int(0x1779, 1); } else { tile.children[i].set_int(0x1779, 0); }
        }
        if is_queued && tile.children[i].has_node {
            let c = &mut tile.children[i];
            c.culled = c.trait_val(0xfa3) == 0.0 || c.trait_val(0x1779) == 0.0;
        }
        if is_second && tile.children[i].has_node {
            let c = &mut tile.children[i];
            c.culled = show || c.trait_val(0xfa3) == 0.0 || c.trait_val(0x1779) == 0.0;
        }
        i += 1;
    }
    if tile.has_node {
        tile.culled = tile.trait_val(0xfa3) == 0.0 || tile.trait_val(0x1779) == 0.0;
    }
}
