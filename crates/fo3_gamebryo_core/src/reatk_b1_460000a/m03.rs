//! m03: 0x0047b740, 0x0047d050, 0x0047bab0, 0x00477a30, 0x0047d300,
//! 0x0047e180, 0x0046e470, 0x0046fb10, 0x004779d0 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

// ---------- 0x0047b740 ----------

/// 0x0047b740 のグリッドセル。type 6 のものだけが対象。
pub struct FormCell {
    /// 種別 id。
    pub type_id: u8,
    /// 呼び出し先（取得 seam の結果。無い場合は呼ばない）。
    pub target: Option<usize>,
}

/// 0x0047b740: dim×dim を走査し、type==6 かつ対象が有るセルだけ seam を呼ぶ。
pub fn apply_to_type6<C: FnMut(usize, i32)>(dim: u32, cells: &[Option<FormCell>], arg: i32, mut call: C) {
    for x in 0..dim {
        for y in 0..dim {
            let idx = (x * dim + y) as usize;
            if let Some(form) = &cells[idx] {
                if form.type_id == 6 {
                    if let Some(t) = form.target {
                        call(t, arg);
                    }
                }
            }
        }
    }
}

// ---------- 0x0047d050 ----------

/// 使用状態 seam。
pub trait UsesState {
    /// 設定済みか。
    fn is_set(&mut self) -> bool;
}

/// 0x0047d050: 使用フォームでなければ -1。状態が有れば is_set を評価し、
/// 真なら2回目の is_set の結果を返し、偽なら -1。状態が無ければ種別値を返す。
pub fn uses_type(has_uses: bool, uses_type_value: u8, state: Option<Option<&mut dyn UsesState>>) -> i32 {
    if has_uses {
        match state {
            Some(Some(s)) => {
                if s.is_set() {
                    return s.is_set() as i32;
                }
            }
            _ => return uses_type_value as i32,
        }
    }
    -1
}

// ---------- 0x0047bab0 ----------

/// 0x0047bab0 のグローバル群。
pub struct GridWorld {
    /// 次元カウンタ（原典のグローバル）。
    pub counter: u32,
    /// 構築フラグ（原典のグローバル）。
    pub flag: bool,
}

/// 0x0047bab0 で構築されるグリッド。
pub struct Grid {
    /// 辺の長さ。
    pub dimension: u32,
    /// セル群（0 で初期化）。
    pub cells: Vec<i32>,
    /// 位置。
    pub position: [f32; 3],
    /// 読み込み済みか。
    pub loaded: bool,
}

/// 0x0047bab0: カウンタが 5 未満なら 5 に、偶数なら +1 して次元とし、
/// セルを 0 初期化し、位置 (0,0,0)、フラグを立て、loaded=false で構築する。
/// ワールド参照への null 代入は原典でも参照カウント操作を伴わない。
pub fn new_grid(world: &mut GridWorld) -> Grid {
    if world.counter < 5 {
        world.counter = 5;
    } else if world.counter & 1 == 0 {
        world.counter += 1;
    }
    let dimension = world.counter;
    let cells = vec![0; (dimension * dimension) as usize];
    let position = [0.0; 3];
    world.flag = true;
    Grid {
        dimension,
        cells,
        position,
        loaded: false,
    }
}

// ---------- 0x00477a30 / 0x004779d0 ----------

/// 型情報（基底への連鎖）。
pub struct TypeInfo {
    /// 基底型の添字。
    pub base: Option<usize>,
}

/// 分類オブジェクト。
pub struct ClassifiedObj {
    /// 型情報の添字。
    pub type_idx: Option<usize>,
}

/// 型連鎖を辿って対象型に到達するか（両 VA 共通の下請け）。
fn is_requested_type(types: &[TypeInfo], target: usize, mut t: Option<usize>) -> bool {
    if t.is_some() {
        loop {
            match t {
                Some(cur) => {
                    if cur == target {
                        return true;
                    }
                    t = types[cur].base;
                }
                None => break,
            }
        }
    }
    false
}

/// 0x00477a30: 所有者が無ければ None。検索 seam の結果が対象型なら返す。
/// target は未同定の対象型グローバルの seam。
pub fn find_object_of_type<L: FnOnce() -> Option<ClassifiedObj>>(
    owner_present: bool,
    lookup: L,
    types: &[TypeInfo],
    target: usize,
) -> Option<ClassifiedObj> {
    if !owner_present {
        return None;
    }
    let object = lookup()?;
    if is_requested_type(types, target, object.type_idx) {
        Some(object)
    } else {
        None
    }
}

/// 0x004779d0: 0x00477a30 と同型で、対象型グローバルだけが異なる別 VA。
pub fn find_object_of_type_b<L: FnOnce() -> Option<ClassifiedObj>>(
    owner_present: bool,
    lookup: L,
    types: &[TypeInfo],
    target: usize,
) -> Option<ClassifiedObj> {
    if !owner_present {
        return None;
    }
    let object = lookup()?;
    if is_requested_type(types, target, object.type_idx) {
        Some(object)
    } else {
        None
    }
}

// ---------- 0x0047d300 ----------

/// 追加データの状態（ポインタの二段間接を写した seam）。
#[derive(Clone, Copy, PartialEq)]
pub enum ExtraState {
    /// 追加データ自体が無い。
    NoExtra,
    /// 追加データは有るがリストが null。
    NullList,
    /// リストが有る。
    HasList,
}

/// 0x0047d300 の Current() 部分: 基底が無ければ -1。リスト値が -1 でなければ
/// その値（取得 seam は2回呼ばれる）、それ以外は基底の現在値を返す。
pub fn current_health(
    base_health: Option<u32>,
    extra_state: ExtraState,
    extra_value: &mut dyn FnMut() -> f32,
) -> f32 {
    if let Some(base) = base_health {
        if extra_state == ExtraState::HasList {
            if extra_value() != -1.0 {
                return extra_value();
            }
            return base as f32;
        }
        return base as f32;
    }
    -1.0
}

/// 0x0047d300: 種別 40 のときだけ、現在値/最大値の比を適用 seam へ渡す。
/// それ以外は 0.0。適用 seam の第4引数（原典の 0）は seam 内に畳み込む。
pub fn health_adjust(
    object_type: u8,
    current: f32,
    max_health: &mut dyn FnMut() -> u32,
    apply: &mut dyn FnMut(f32, f32, i32) -> f32,
    mult: f32,
    flags: i32,
) -> f32 {
    if object_type == 40 {
        let ratio = current / max_health() as f32;
        return apply(ratio, mult, flags);
    }
    0.0
}

// ---------- 0x0047e180 ----------

/// 0x0047e180 のアイテム。
pub struct QItem {
    /// 照合キー。
    pub key08: i32,
    /// フォーム id のリスト。
    pub forms: Vec<Option<usize>>,
}

/// 0x0047e180 のノード。
pub struct QNode {
    /// アイテム添字。
    pub data: Option<usize>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// 0x0047e180: キー一致ノードを探す。form_key が非 0 なら、そのフォームの
/// 基底キー取得 seam（1フォームにつき最大2回呼ばれる）が form_key と一致する
/// フォームが有る場合だけアイテムを返し、無ければ None。
pub fn find_item(
    nodes: &[QNode],
    items: &[QItem],
    head: Option<usize>,
    key: i32,
    form_key: i32,
    base_key: &mut dyn FnMut(usize) -> Option<i32>,
) -> Option<usize> {
    let mut n = head;
    let mut searching = true;
    while let Some(i) = n {
        if !searching {
            break;
        }
        let node = &nodes[i];
        let matched = match node.data {
            Some(it) => items[it].key08 == key,
            None => false,
        };
        if matched {
            searching = false;
        } else {
            n = node.next;
        }
    }
    if let Some(i) = n {
        let it_idx = nodes[i].data?;
        let it = &items[it_idx];
        if form_key != 0 {
            for f in &it.forms {
                if let Some(f) = f {
                    if let Some(bk) = base_key(*f) {
                        if base_key(*f) == Some(form_key) {
                            let _ = bk;
                            return Some(it_idx);
                        }
                    }
                }
            }
            return None;
        }
        return Some(it_idx);
    }
    None
}

// ---------- 0x0046e470 ----------

/// 3成分点。
#[derive(Clone, Copy)]
pub struct Pt3 {
    /// x。
    pub x: f32,
    /// y。
    pub y: f32,
    /// z。
    pub z: f32,
}

/// 0x0046e470 の振り分け先 seam 群。
pub trait PointDispatch {
    /// 種別1: 3成分点（2倍済み）。
    fn on_point3(&mut self, p: &Pt3) -> i32;
    /// 種別2: x 成分のみ。
    fn on_scalar(&mut self, v: f32) -> i32;
    /// 種別3: (x, z) の2成分（2倍済み）。
    fn on_point2(&mut self, x: f32, y: f32) -> i32;
}

/// 0x0046e470: 種別で振り分ける。倍率は原典どおり倍精度で掛けてから単精度化。
/// どの種別にも当たらなければ 0。
pub fn dispatch_point<D: PointDispatch>(d: &mut D, ty: i32, v: &Pt3) -> i32 {
    match ty {
        1 => {
            let p = Pt3 {
                x: (v.x as f64 * 2.0) as f32,
                y: (v.y as f64 * 2.0) as f32,
                z: (v.z as f64 * 2.0) as f32,
            };
            d.on_point3(&p)
        }
        2 => d.on_scalar(v.x),
        3 => {
            let ax = v.x;
            let ay = v.z;
            let bx = (ax as f64 * 2.0) as f32;
            let by = (ay as f64 * 2.0) as f32;
            d.on_point2(bx, by)
        }
        _ => 0,
    }
}

// ---------- 0x0046fb10 ----------

/// 0x0046fb10 のシングルトン interface seam。
pub trait IfaceSink {
    /// 値の適用呼び出し。
    fn apply14(&mut self, v: i32);
}

/// 0x0046fb10: 16エントリ（stride 5ワード）を辿り、各エントリで
/// シングルトン取得 seam を挟みながら a, b の順に適用する。
pub fn apply_table(entries: &[[i32; 5]; 16], sink: &mut dyn IfaceSink, get: &mut dyn FnMut()) {
    for e in entries.iter() {
        get();
        sink.apply14(e[0]);
        get();
        sink.apply14(e[1]);
    }
}
