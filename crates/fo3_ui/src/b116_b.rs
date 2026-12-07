//! B116 下書き B: リスト走査・ゲート分岐・所有権シーム (台帳 G017 トレース準拠)

/// 006890b0 の対象 (テーブル経由の set 呼び出しはシーム)
pub struct KeyO;

// 006890b0: 'W'/'w' なら set(6,0) で true、'S'/'s' なら set(5,0) で true、それ以外 false
pub fn key_action(o: &mut KeyO, key: u32, mut set: impl FnMut(&mut KeyO, i32, i32)) -> bool {
    if key != 87 && key != 119 {
        if key == 83 || key == 115 {
            set(o, 5, 0);
            return true;
        }
        return false;
    }
    set(o, 6, 0);
    true
}

// 006849a0: 6 本のリストを順に探し value を含む最初の番号、無ければ 6
// (各リストの Contains は要素の線形走査と等価にモデル化)
pub fn find_head_index(heads: &[&[usize]], value: usize) -> i32 {
    let mut i = 0;
    while i < 6 {
        if heads[i].contains(&value) {
            return i as i32;
        }
        i += 1;
    }
    6
}

/// 00684e80 の要素
pub struct ItemK {
    pub key: i32,
}

// 00684e80: 先頭から走査し key 一致でその要素位置を返す。空要素か終端で打ち切り、無ければ None
pub fn find_item_by_key(list: &[Option<ItemK>], key: i32) -> Option<usize> {
    let mut result = None;
    let mut i = 0;
    while result.is_none() && i < list.len() {
        match &list[i] {
            None => break,
            Some(item) => {
                if item.key == key {
                    result = Some(i);
                }
            }
        }
        i += 1;
    }
    result
}

/// 00684e40 の値要素 (key の n フィールドで照合)
pub struct ValueV {
    pub n: i32,
}

// 00684e40: 先頭から走査し n 一致でその要素位置を返す。空要素か終端で打ち切り、無ければ None
pub fn find_value_by_n(list: &[Option<ValueV>], n: i32) -> Option<usize> {
    let mut result = None;
    let mut i = 0;
    while result.is_none() && i < list.len() {
        match &list[i] {
            None => break,
            Some(v) => {
                if v.n == n {
                    result = Some(i);
                }
            }
        }
        i += 1;
    }
    result
}

/// 0069e770 の対象
pub struct Sel {
    pub count: i32,
    pub selected: i32,
    pub entries: Vec<i32>,
}

// 0069e770: 全件走査し一致位置を result に残す (走査は最後まで続く)。
// result があれば selected=result、無くて count<32 なら selected=count で追加シームを呼ぶ
pub fn select_value(o: &mut Sel, value: i32, mut append: impl FnMut(i32)) {
    let mut result: i32 = -1;
    let mut i = 0;
    while i < o.count {
        if o.entries[i as usize] == value {
            result = i;
        }
        i += 1;
    }
    if result != -1 {
        o.selected = result;
    } else if o.count < 32 {
        o.selected = o.count;
        append(value);
    }
}

// 0068ded0: 隣接ペア (item, next の item) が等しければ count++、違えば count=0。次が無ければ終了
pub fn count_equal_adjacent(items: &[(i32, i32)]) -> i32 {
    let mut count = 0;
    let mut i = 0;
    while i < items.len() {
        if i + 1 >= items.len() {
            break;
        }
        let item = items[i];
        let other = items[i + 1];
        if item.0 == other.0 && item.1 == other.1 {
            count += 1;
        } else {
            count = 0;
        }
        i += 1;
    }
    count
}

/// 006803b0 のバッファ (data はヒープハンドルとしてモデル化)
pub struct Buf {
    pub data: Option<usize>,
    pub unk08: u32,
    pub unk0c: u32,
}

// 006803b0 の Clear: data があれば destroy(data, unk08) → release(data) の順に呼び、
// data/unk0c/unk08 を 0 にする (destroy/release は未モデル化 callee のためシーム)
pub fn clear_buffer(o: &mut Buf, mut destroy: impl FnMut(usize, u32), mut release: impl FnMut(usize)) {
    if let Some(data) = o.data {
        destroy(data, o.unk08);
        release(data);
        o.data = None;
        o.unk0c = 0;
        o.unk08 = 0;
    }
}

/// 00684710 の情報要素
pub struct InfoV {
    pub value: i32,
}

// 00684710: tile があれば (0x1005, table[index].value を float 化, true) を書き込む (書き込みはシーム)
pub fn set_tile_from_table(tile: Option<&mut dyn FnMut(u32, f32, bool)>, table: &[InfoV], index: usize) {
    if let Some(t) = tile {
        t(0x1005, table[index].value as f32, true);
    }
}

/// 00699980 の対象
pub struct Shadow {
    pub flag_1fc: bool,
    pub res_1f8: usize,
}

// 00699980: enabled と resource をそのままフィールドへ代入
pub fn set_shadow_state(o: &mut Shadow, enabled: bool, resource: usize) {
    o.flag_1fc = enabled;
    o.res_1f8 = resource;
}

/// 00685480 の生成物 (2 リストは head/tail とも 0 で初期化)
pub struct OwnerC {
    pub owner: i32,
    pub list_a: (usize, usize),
    pub list_b: (usize, usize),
}

// 00685480: owner だけを引数で初期化するコンストラクタ相当
pub fn construct_with_owner(owner: i32) -> OwnerC {
    OwnerC { owner, list_a: (0, 0), list_b: (0, 0) }
}

/// 00697660 の参照カウント対象
pub struct RefObj {
    pub refs: i32,
}

/// 00697660 の所有スロット
pub struct OwnSlot {
    pub object: Option<usize>,
}

// 00697660: 旧値と違う場合だけ、旧を減らし 0 になれば delete シームを呼び、
// スロットを差し替えてから新値を増やす
pub fn assign_owned_ref(slot: &mut OwnSlot, value: Option<usize>, objects: &mut [RefObj], mut delete: impl FnMut(usize)) {
    let old = slot.object;
    if old != value {
        if let Some(old_id) = old {
            objects[old_id].refs -= 1;
            if objects[old_id].refs == 0 {
                delete(old_id);
            }
        }
        slot.object = value;
        if let Some(v) = value {
            objects[v].refs += 1;
        }
    }
}

/// 0068d5c0 の対象
pub struct TargetD {
    pub value24: f32,
    pub value28: f32,
    pub value34: f32,
    pub unk20: i32,
    pub state2c: u8,
    pub state2d: u8,
    pub state2e: u8,
    pub state2f: u8,
    pub unk30: i32,
    pub state38: u8,
}

// 0068d5c0: コンストラクタ相当の初期化 (代入順はトレースどおり)
pub fn init_target(t: &mut TargetD) {
    let zero: u8 = 0;
    t.value24 = 0.0;
    t.value28 = 0.0;
    t.value34 = 0.0;
    t.unk20 = -1;
    t.state2c = zero;
    t.state2d = zero;
    t.state2e = 1;
    t.state2f = 1;
    t.unk30 = zero as i32;
    t.state38 = zero;
}

// 0068cf70: previous へ (0xfaf, index>0, true), next へ (0xfaf, index+1<count, true) の順に書く
pub fn update_nav_tiles(previous: &mut dyn FnMut(u32, f32, bool), next: &mut dyn FnMut(u32, f32, bool), index: u32, count: u32) {
    previous(0xfaf, (index > 0) as u32 as f32, true);
    next(0xfaf, (index + 1 < count) as u32 as f32, true);
}

// 0068d660: delta = state_value / -120 (整数除算)。delta==1 なら notify(2,0)、それ以外 notify(3,0)
pub fn wheel_dispatch(state_value: i32, mut notify: impl FnMut(i32, i32)) {
    let delta = state_value / -120;
    if delta == 1 {
        notify(2, 0);
    } else {
        notify(3, 0);
    }
}

/// 006970f0 の対象
pub struct OwnerE {
    pub enabled: bool,
}

// 006970f0: enabled の時だけ now を callee シームへ渡す
pub fn update_if_enabled(o: &OwnerE, now: f32, mut call: impl FnMut(f32)) {
    if o.enabled {
        call(now);
    }
}

/// 00696f50 の対象
pub struct ClsF {
    pub flag: u8,
}

// 00696f50: c が 0x42/0x62 なら常時 true。呼び出し (0,0) は
// グローバルが 2 かつ flag!=0 のときだけ
pub fn check_class_key(o: &ClsF, c: u32, global_mode: i32, mut call: impl FnMut(i32, i32)) -> bool {
    if c == 0x42 || c == 0x62 {
        if global_mode == 2 && o.flag != 0 {
            call(0, 0);
        }
        return true;
    }
    false
}

// 006987f0: ゲートが false なら即 false。true なら時刻シーム→更新シームの順に呼んで true
pub fn gate_then_call(check: impl Fn() -> bool, mut a: impl FnMut(f32), mut b: impl FnMut(), now: f32) -> bool {
    if !check() {
        return false;
    }
    a(now);
    b();
    true
}

// 0068e700: 比較シームの結果が 0 でなければそのまま返す。0 なら報告/再描画シームを呼んで 0
pub fn compare_with_fallback(first: usize, second: usize, cmp: impl Fn(usize, usize) -> i32, mut fallback: impl FnMut()) -> i32 {
    let result = cmp(first, second);
    if result == 0 {
        fallback();
        return 0;
    }
    result
}

// 0068e6d0: プールが存在すれば (a, b, 0) で確保を試し成功で返す。
// 失敗なら報告/再構築シームを呼んで None。プール自体が無ければ何も呼ばず None
pub fn alloc_from_pool(pool: Option<&mut dyn FnMut(i32, i32, i32) -> Option<usize>>, a: i32, b: i32, mut fallback: impl FnMut()) -> Option<usize> {
    if let Some(p) = pool {
        if let Some(ptr) = p(a, b, 0) {
            return Some(ptr);
        }
        fallback();
    }
    None
}

// 0068cdf0: 状態クエリが true の時だけ off シーム → refresh シームの順に呼ぶ
pub fn state_refresh(query: impl Fn() -> bool, mut off: impl FnMut(), mut refresh: impl FnMut()) {
    if query() {
        off();
        refresh();
    }
}

// 00699c10: enabled かつ child がある時だけ node=child(3) を得て、
// value があれば value を、無ければ fallback を node へ適用する
pub fn optional_apply(enabled: bool, child: Option<&mut dyn FnMut(i32) -> usize>, value: Option<usize>, fallback: usize, mut apply: impl FnMut(usize, usize)) {
    if enabled {
        if let Some(c) = child {
            let node = c(3);
            match value {
                Some(v) => apply(node, v),
                None => apply(node, fallback),
            }
        }
    }
}

/// 0068d510 の対象
pub struct EvO {
    pub index: i32,
}

// 0068d510: event 1→set(index+1), 2→set(index-1), 3→reset、その他は何もしない
pub fn event_step(o: &EvO, event: i32, mut set_index: impl FnMut(i32), mut reset: impl FnMut()) {
    match event {
        1 => set_index(o.index + 1),
        2 => set_index(o.index - 1),
        3 => reset(),
        _ => {}
    }
}

// 0068cf40: id 照合シームが真かつ event==10 の時だけ reset シームを呼んで true、それ以外 false
pub fn event_gate(id: impl Fn() -> u32, known: impl Fn(u32) -> bool, event: u32, mut reset: impl FnMut()) -> bool {
    if known(id()) && event == 10 {
        reset();
        return true;
    }
    false
}
