//! m06: 0x0046e340, 0x00474a70, 0x00477790, 0x0047b9c0, 0x00472c60 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

// ---------- 0x0046e340 ----------

/// 0x0046e340 の要求。
pub struct ModRequest {
    /// 種別。
    pub req_type: i32,
    /// パラメータ4成分。
    pub params: [f32; 4],
    /// 値3成分。
    pub values: [f32; 3],
}

/// 0x0046e340 の振り分け先 seam 群。params は毎回コピーで渡る。
pub trait ModDispatch {
    /// 種別3: (x, z) 由来の点。
    fn on_point2(&mut self, p: [f32; 3], params: [f32; 4]) -> i32;
    /// 種別1: 3成分点。
    fn on_point3(&mut self, p: [f32; 3], params: [f32; 4]) -> i32;
    /// 種別2: x 成分のみ。
    fn on_scalar(&mut self, x: f32, params: [f32; 4]) -> i32;
}

/// 0x0046e340: 種別を3つの独立した if で判定する（原典の構造どおり）。
/// 種別3は x を2倍、y は元の z を2倍、z は元のまま。倍率は倍精度経由。
pub fn dispatch_request<D: ModDispatch>(d: &mut D, request: &ModRequest) -> i32 {
    let mut result = 0;
    if request.req_type == 3 {
        let original = request.values;
        let mut values = original;
        values[0] = (original[0] as f64 * 2.0) as f32;
        values[1] = (original[2] as f64 * 2.0) as f32;
        let params = request.params;
        result = d.on_point2(values, params);
    }
    if request.req_type == 1 {
        let original = request.values;
        let values = [
            (original[0] as f64 * 2.0) as f32,
            (original[1] as f64 * 2.0) as f32,
            (original[2] as f64 * 2.0) as f32,
        ];
        let params = request.params;
        result = d.on_point3(values, params);
    }
    if request.req_type == 2 {
        let params = request.params;
        let x = request.values[0];
        result = d.on_scalar(x, params);
    }
    result
}

// ---------- 0x00474a70 ----------

/// 0x00474a70 のペア配列。
pub struct PairArray {
    /// 容量。
    pub capacity: u32,
    /// 件数。
    pub count: u16,
    /// 成長量。
    pub growth: u16,
    /// データ。
    pub data: Vec<Option<(i32, i32)>>,
}

/// 配列への追加（原典の inline 追加）: 杯杯なら grow seam を
/// (growth + index) で呼び、その後 index へ格納して件数を増やす。
fn pair_append(
    array: &mut PairArray,
    grow: &mut dyn FnMut(&mut PairArray, u32),
    value: Option<(i32, i32)>,
) {
    let index = array.count as u32;
    if index >= array.capacity {
        grow(array, array.growth as u32 + index);
    }
    let idx = index as usize;
    if array.data.len() <= idx {
        array.data.resize(idx + 1, None);
    }
    array.data[idx] = value;
    array.count += 1;
}

/// 0x00474a70: 既存検索が -1 のときだけ新規ペアを確保（失敗時は None）して
/// 追加する。戻り値は常に false（原典どおり）。
pub fn add_unique_pair(
    find: &mut dyn FnMut(i32, i32) -> i32,
    alloc: &mut dyn FnMut() -> bool,
    array: &mut PairArray,
    grow: &mut dyn FnMut(&mut PairArray, u32),
    a: i32,
    b: i32,
) -> bool {
    if find(a, b) == -1 {
        let p = if alloc() { Some((a, b)) } else { None };
        pair_append(array, grow, p);
    }
    false
}

// ---------- 0x00477790 ----------

/// 3x3 行列（行優先）。
#[derive(Clone, Copy)]
pub struct Matrix3 {
    /// 成分。
    pub e: [[f32; 3]; 3],
}

impl Matrix3 {
    /// 点との積（原典の内積順どおり）。
    pub fn mul_point(&self, p: [f32; 3]) -> [f32; 3] {
        [
            self.e[0][0] * p[0] + self.e[0][1] * p[1] + self.e[0][2] * p[2],
            self.e[1][0] * p[0] + self.e[1][1] * p[1] + self.e[1][2] * p[2],
            self.e[2][0] * p[0] + self.e[2][1] * p[1] + self.e[2][2] * p[2],
        ]
    }
}

/// 変換（回転・平行移動・拡大率）。
#[derive(Clone, Copy)]
pub struct Transform {
    /// 回転。
    pub rotate: Matrix3,
    /// 平行移動。
    pub translate: [f32; 3],
    /// 拡大率。
    pub scale: f32,
}

/// 0x00477790: 逆変換。回転の逆（未同定の随伴 seam）→拡大率の逆数→
/// 逆回転×(-平行移動) に逆拡大率を掛ける、の順で書き込む。
pub fn invert_transform(src: &Transform, adjoint: &dyn Fn(&Matrix3) -> Matrix3) -> Transform {
    let mut dest = Transform {
        rotate: adjoint(&src.rotate),
        translate: [0.0; 3],
        scale: 0.0,
    };
    dest.scale = 1.0 / src.scale;
    let neg = [-src.translate[0], -src.translate[1], -src.translate[2]];
    let rotated = dest.rotate.mul_point(neg);
    dest.translate = [
        dest.scale * rotated[0],
        dest.scale * rotated[1],
        dest.scale * rotated[2],
    ];
    dest
}

// ---------- 0x0047b9c0 ----------

/// 0x0047b9c0 のセル。
pub struct GateCell {
    /// 種別（6 が対象）。
    pub cell_type: u8,
}

/// 0x0047b9c0: ゲートグローバルが 0 なら即 return。size×size を走査し、
/// 種別 6 のセルだけ seam を呼ぶ。
pub fn apply_gated_cells<C: FnMut(usize, i32)>(
    gate: i32,
    size: u32,
    cells: &[Option<GateCell>],
    mut call: C,
    arg: i32,
) {
    if gate == 0 {
        return;
    }
    for row in 0..size {
        for col in 0..size {
            let idx = (row * size + col) as usize;
            if let Some(cell) = &cells[idx] {
                if cell.cell_type == 6 {
                    call(idx, arg);
                }
            }
        }
    }
}

// ---------- 0x00472c60 ----------

/// 0x00472c60 のエントリ。
pub struct BipedEntry {
    /// 照合キー（0 が null 相当）。
    pub key: i32,
    /// シーン id。
    pub scene: Option<usize>,
    /// モデル id。
    pub model: Option<usize>,
}

/// 0x00472c60 の外部操作 seam 群。
pub trait BipedOps {
    /// シーン切り離し呼び出し。
    fn detach(&mut self, scene: usize);
    /// シーン有効性チェック。
    fn scene_valid(&mut self) -> bool;
    /// 管理者側の解放呼び出し（有効な場合）。
    fn mgr_release(&mut self, scene: usize);
    /// 通知側の解放呼び出し（無効な場合）。
    fn release_notify(&mut self, scene: usize);
    /// モデルパス取得。
    fn model_path(&mut self, model: usize) -> String;
    /// モデル読み込み呼び出し（原典は (path, true, true)）。
    fn load_model(&mut self, path: &str, a: bool, b: bool);
}

/// 0x00472c60: キーが 0 なら即 return。全エントリ（原典は20件固定）を走査し、
/// キー一致エントリはシーン処理（有れば切り離し→有効性で分岐→モデル再読込→
/// シーンをクリア）の後、キーとモデルをクリアする。
pub fn release_by_key<O: BipedOps>(ops: &mut O, entries: &mut [BipedEntry], key: i32) {
    if key == 0 {
        return;
    }
    for e in entries.iter_mut() {
        if e.key == key {
            if let Some(scene) = e.scene {
                ops.detach(scene);
                if !ops.scene_valid() {
                    ops.release_notify(scene);
                } else {
                    ops.mgr_release(scene);
                }
                let path = ops.model_path(e.model.expect("model present with scene"));
                ops.load_model(&path, true, true);
                e.scene = None;
            }
            e.key = 0;
            e.model = None;
        }
    }
}

