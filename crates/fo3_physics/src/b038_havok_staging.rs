//! B038 下書き: 物理ステージング群の計算トレース移植。
//!
//! 境界ボックス構築、拾い上げ（ピック）、バネ生成、形状スロット登録、
//! ノードコピー、制約無効化などを扱う。確保器・ワールド・形状などの
//! 外部系は名前つきシーム／記録構造体として明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 境界ブロック（2 点）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBlock {
    /// 点 a。
    pub a: Vec4,
    /// 点 b。
    pub b: Vec4,
}

/// メモリスタックの最小モデル。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemStack {
    /// 現在位置。
    pub cur: usize,
    /// 終端。
    pub end: usize,
    /// 境界マーカー。
    pub marker28: usize,
}

impl MemStack {
    /// サイズを 16 バイト境界に切り上げて確保する。収まらなければ
    /// フォールバックシームを使う。
    pub fn alloc(&mut self, size: usize, fallback: &mut dyn FnMut(usize) -> usize) -> usize {
        let next = self.cur + size;
        if next <= self.end {
            let dest = self.cur;
            self.cur = next;
            dest
        } else {
            fallback(size)
        }
    }
}

/// 境界構築: 先頭ブロックから最小／最大を取り残りを畳み込み、
/// 作業領域を確保して変換シームを呼び、最後にスタックを巻き戻す。
#[allow(clippy::too_many_arguments)]
pub fn build_bounds(
    blocks: &[BoundBlock],
    count: i32,
    src: &[u8],
    offset0: i32,
    stride: i32,
    element_count: &mut dyn FnMut() -> usize,
    build_dest: &mut dyn FnMut(&Vec4, &Vec4, usize),
    calc: &mut dyn FnMut(&BoundBlock, &[u8], usize, i32),
    stack: &mut MemStack,
    fallback: &mut dyn FnMut(usize) -> usize,
    free_marker: &mut dyn FnMut(usize),
) -> (Vec4, Vec4) {
    let first = blocks[0];
    let mut mn = [
        first.a[0].min(first.b[0]),
        first.a[1].min(first.b[1]),
        first.a[2].min(first.b[2]),
        first.a[3].min(first.b[3]),
    ];
    let mut mx = [
        first.a[0].max(first.b[0]),
        first.a[1].max(first.b[1]),
        first.a[2].max(first.b[2]),
        first.a[3].max(first.b[3]),
    ];
    let mut p = 1usize;
    let mut i = count - 2;
    while i >= 0 {
        for k in 0..4 {
            mn[k] = mn[k].min(blocks[p].b[k]);
            mn[k] = mn[k].min(blocks[p].a[k]);
            mx[k] = mx[k].max(blocks[p].b[k]);
            mx[k] = mx[k].max(blocks[p].a[k]);
        }
        p += 1;
        i -= 1;
    }
    let cnt = element_count();
    let sz = (cnt + 0x10) & 0xfffffff0;
    let dest = stack.alloc(sz, fallback);
    build_dest(&mn, &mx, dest);
    let mut off = offset0;
    let mut j = count - 1;
    let mut p = 0usize;
    while j >= 0 {
        calc(&blocks[p], src, dest, off);
        p += 1;
        off += stride;
        j -= 1;
    }
    stack.cur = dest;
    if dest == stack.marker28 {
        free_marker(dest);
    }
    (mn, mx)
}

/// ペイロードレコード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayloadRec {
    /// 種別フィールド（0x14 が書かれる）。
    pub type04: i32,
}

/// オブジェクト初期化: フラグを 1 にし、関数マーカーを設定し、
/// (0x14, 0x1a) で確保したペイロードへ種別を書いて初期化シームを呼ぶ。
pub fn init_payload_object(
    fn_marker: usize,
    value: i32,
    allocate: &mut dyn FnMut(u32, u32) -> PayloadRec,
    init_payload: &mut dyn FnMut(&mut PayloadRec, i32, i32) -> i32,
) -> (u8, usize, i32) {
    let flag = 1u8;
    let mut payload = allocate(0x14, 0x1a);
    payload.type04 = 0x14;
    let field08 = init_payload(&mut payload, value, 1);
    (flag, fn_marker, field08)
}

/// ジオメトリ生成引数。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeoArg {
    /// フィールド 04。
    pub field04: i32,
    /// フィールド 00。
    pub field00: i32,
    /// ソース ID。
    pub source_id: usize,
}

/// ジオメトリ生成: 引数があれば生成し、登録・初期化・後処理シームを順に呼ぶ。
pub fn create_geometry(
    arg: Option<&GeoArg>,
    make_source: &mut dyn FnMut(usize) -> usize,
    register: &mut dyn FnMut(usize),
    init: &mut dyn FnMut(usize),
    finish: &mut dyn FnMut(&GeoArg),
) -> Option<(i32, usize, i32)> {
    let arg = arg?;
    let geo = (arg.field04, make_source(arg.source_id), arg.field00);
    register(geo.1);
    init(geo.1);
    finish(arg);
    Some(geo)
}

/// ピック用情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickInfo {
    /// 距離。
    pub dist: f32,
    /// フィールド 14。
    pub f14: i32,
    /// フィールド 20。
    pub f20: i32,
    /// フィールド 40。
    pub f40: i32,
    /// 接触点。
    pub point: Vec4,
}

impl PickInfo {
    /// 既定値へ戻す。
    pub fn reset(&mut self) {
        self.dist = 1.0;
        self.f14 = -1;
        self.f20 = -1;
        self.f40 = 0;
    }
}

/// ピック対象エントリ。
pub struct PickEntry {
    /// 形状 ID（0 は無し）。
    pub shape: usize,
    /// キー。
    pub key: u32,
    /// 行列 ID。
    pub mat: usize,
    /// 形状へのピックシーム。
    pub pick: Box<dyn FnMut(&PickInfo) -> (bool, PickInfo)>,
}

/// ピック結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickOut {
    /// 距離。
    pub dist: f32,
    /// 当たったエントリ添字。
    pub entry: Option<usize>,
    /// 接触点。
    pub point: Vec4,
}

/// 逆順走査ピック: キーが一致するエントリだけを対象にし、最も近い
/// ヒットを残す。エントリが残れば最終変換シームを呼ぶ。
pub fn pick_entries(
    entries: &mut [PickEntry],
    key: u32,
    key_matches: &dyn Fn(u32, u32) -> bool,
    finalize: &mut dyn FnMut(usize, &mut PickOut),
) -> PickOut {
    let mut info = PickInfo { dist: 1.0, f14: -1, f20: -1, f40: 0, point: [0.0; 4] };
    let mut out = PickOut { dist: 0.0, entry: None, point: [0.0; 4] };
    let mut found = false;
    let mut i = entries.len() as i32 - 1;
    while i >= 0 {
        let e = &mut entries[i as usize];
        if e.shape != 0 && key_matches(key, e.key) {
            info.reset();
            let (hit, new_info) = (e.pick)(&info);
            info = new_info;
            if hit && (!found || info.dist < out.dist) {
                out.dist = info.dist;
                found = true;
                out.entry = Some(i as usize);
                out.point = info.point;
            }
        }
        i -= 1;
    }
    if let Some(idx) = out.entry {
        let mat = entries[idx].mat;
        finalize(mat, &mut out);
    }
    out
}

/// バネ記述子。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringDesc {
    pub id: usize,
    pub entity_a: usize,
    pub entity_b: usize,
    pub strength: f32,
    pub damping: f32,
    pub rest_length: f32,
    pub on_compression: bool,
    pub on_extension: bool,
    pub pivot_a: Vec4,
    pub pivot_b: Vec4,
}

/// 生成されたバネアクション。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringAction {
    pub entities: (usize, usize, i32),
    pub strength: f32,
    pub damping: f32,
    pub rest_length: f32,
    pub on_compression: bool,
    pub on_extension: bool,
    pub pivots: (Vec4, Vec4),
    pub ref_count: i32,
}

/// バネ生成: 記述子があればアクションを作って全パラメータを設定し、
/// ワールドへ追加して参照を解放し、記述子も登録する。
pub fn create_spring(
    desc: Option<&SpringDesc>,
    actions: &mut Vec<SpringAction>,
    descs: &mut Vec<usize>,
) {
    let Some(desc) = desc else { return };
    let mut action = SpringAction {
        entities: (desc.entity_a, desc.entity_b, 0),
        strength: desc.strength,
        damping: desc.damping,
        rest_length: desc.rest_length,
        on_compression: desc.on_compression,
        on_extension: desc.on_extension,
        pivots: (desc.pivot_a, desc.pivot_b),
        ref_count: 1,
    };
    actions.push(action.clone());
    action.ref_count -= 1;
    let last = actions.len() - 1;
    actions[last].ref_count = action.ref_count;
    descs.push(desc.id);
}

/// 形状レコード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeRec {
    /// サイズ。
    pub size: i32,
    /// 参照カウント。
    pub refs: i32,
    /// 破棄されたか。
    pub destroyed: bool,
}

/// 形状スロット登録: 入力があれば形状を作って表へ入れ、サイズが
/// 非ゼロなら参照を減らし、0 になれば破棄する。最後に完了シーム。
pub fn register_shape_slot(
    input: Option<(usize, Vec4, i32, i32, i32, i32)>,
    make_shape: &mut dyn FnMut(usize, Vec4, i32, i32) -> ShapeRec,
    set_slot: &mut dyn FnMut(ShapeRec),
    finish: &mut dyn FnMut(),
) {
    let Some((object, direction, a, b, _extra1, _extra2)) = input else {
        return;
    };
    let mut shape = make_shape(object, direction, a, b);
    set_slot(shape);
    if shape.size != 0 {
        shape.refs -= 1;
        if shape.refs == 0 {
            shape.destroyed = true;
            set_slot(shape);
        }
    }
    finish();
}

/// 制約無効化: 入力を無効化し、タイマーシームを挟んで、種別 27 の
/// チェックが偽なら (3, 0x2c) でアトムを確保して種別 0x1b／値 0x20 を
/// 書き、適用シームを呼ぶ。
pub fn disable_constraint(
    events: &mut Vec<String>,
    check: &mut dyn FnMut(i32) -> bool,
    pop_block: &mut dyn FnMut(u32, u32) -> Option<(i32, i32)>,
    apply: &mut dyn FnMut(Option<(i32, i32)>),
) {
    events.push("disable".to_string());
    events.push("TtDsblConstr".to_string());
    if !check(27) {
        let atom = pop_block(3, 0x2c).map(|_| (0x1b, 0x20));
        apply(atom);
    }
    events.push("Et".to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_creation_order() {
        let desc = SpringDesc {
            id: 7,
            entity_a: 1,
            entity_b: 2,
            strength: 3.0,
            damping: 0.5,
            rest_length: 2.0,
            on_compression: true,
            on_extension: false,
            pivot_a: [1.0, 0.0, 0.0, 0.0],
            pivot_b: [0.0, 1.0, 0.0, 0.0],
        };
        let mut actions = Vec::new();
        let mut descs = Vec::new();
        create_spring(Some(&desc), &mut actions, &mut descs);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].ref_count, 0);
        assert_eq!(descs, vec![7]);
        create_spring(None, &mut actions, &mut descs);
        assert_eq!(actions.len(), 1);
    }

    #[test]
    fn disable_constraint_events() {
        let mut events = Vec::new();
        let mut applied = None;
        disable_constraint(
            &mut events,
            &mut |code| {
                assert_eq!(code, 27);
                false
            },
            &mut |kind, size| {
                assert_eq!((kind, size), (3, 0x2c));
                Some((0, 0))
            },
            &mut |atom| applied = atom,
        );
        assert_eq!(applied, Some((0x1b, 0x20)));
        assert_eq!(events, vec!["disable", "TtDsblConstr", "Et"]);
    }

}
