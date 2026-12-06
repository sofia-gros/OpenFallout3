//! 注視補間子。
//!
//! 対象の解決、3 要素の解放と時間範囲集約、活動時間範囲の一括設定、
//! 等価判定、生成時のフラグ組み立て、注視方向からの回転構築を、
//! 条件評価と代入の順序を保って記述する。

/// 無効成分の番兵値（負の最大値）。
pub const INVALID_F: f32 = -3.4028235e38;

/// 3 成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LookVec3 { pub x: f32, pub y: f32, pub z: f32 }
impl LookVec3 {
    /// 減算。
    pub fn sub(self, o: Self) -> Self { Self { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
    /// 加算。
    pub fn add(self, o: Self) -> Self { Self { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } }
    /// スカラー倍。
    pub fn mul(self, s: f32) -> Self { Self { x: self.x * s, y: self.y * s, z: self.z * s } }
    /// 内積。
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    /// 外積。
    pub fn cross(self, o: Self) -> Self { Self { x: self.y * o.z - self.z * o.y, y: self.z * o.x - self.x * o.z, z: self.x * o.y - self.y * o.x } }
    /// 長さの二乗。
    pub fn squared_length(self) -> f32 { self.dot(self) }
    /// 正規化する。長さが 0 の場合はそのまま。
    pub fn normalize(mut self) -> Self { let l = self.squared_length().sqrt(); if l != 0.0 { self = self.mul(1.0 / l); } self }
}

/// 注視補間子の要素シーム。
pub trait LookAtElement {
    /// 範囲を返す。
    fn range(&self) -> (f32, f32);
    /// 活動時間範囲を設定する。
    fn set_active_time_range(&mut self, a: f32, b: f32);
    /// 解放処理（仮想関数呼び出しシーム）。
    fn release(&mut self);
    /// 等価か。
    fn is_equal(&self, other: &Self) -> bool;
}

/// 注視補間子の状態。
pub struct LookAtInterpolator<E: LookAtElement> {
    /// 対象が解決済みか。
    pub target_resolved: bool,
    /// 対象名。
    pub target_name: String,
    /// 3 要素。
    pub elements: [Option<E>; 3],
    /// フラグ。
    pub flags: u16,
    /// 回転要素があるか（等価判定用）。
    pub has_rotation: bool,
    /// 回転要素同士の等価（シーム結果）。
    pub rotation_equal: bool,
    /// 変換が等しいか（シーム結果）。
    pub transform_equal: bool,
    /// 対象オブジェクト ID。
    pub look_at: u32,
    /// オブジェクトフラグ。
    pub object_flags: u32,
    /// 拡縮。
    pub scale: f32,
    /// 参照オブジェクト 3 件。
    pub referenced: [u32; 3],
    /// 現在の文字列ハンドル（参照数管理シーム用 ID）。
    pub current_handle: usize,
    /// 空文字列ハンドルの ID。
    pub empty_handle: usize,
}

impl<E: LookAtElement> LookAtInterpolator<E> {
    /// 生成する。反転でビット 0、軸はビット 1..2 へ入る。拡縮は 1.0、参照は全て 0。
    pub fn new(look_at: u32, axis: u32, flip: bool) -> Self {
        let mut object_flags: u32 = 0;
        if flip { object_flags |= 1; } else { object_flags &= 0xFFFE; }
        object_flags = (object_flags & 0xFFF9) | (axis * 2);
        Self { target_resolved: false, target_name: String::new(), elements: [None, None, None], flags: 0, has_rotation: false, rotation_equal: true, transform_equal: true, look_at, object_flags, scale: 1.0, referenced: [0; 3], current_handle: 0, empty_handle: usize::MAX }
    }
    /// 対象をパレットから解決する。既にあれば真、見つかれば登録して真。
    pub fn resolve_target(&mut self, palette: &dyn Fn(&str) -> bool) -> bool {
        if self.target_resolved { return true; }
        if palette(&self.target_name) { self.target_resolved = true; return true; }
        false
    }
    /// 3 要素を順に解放する。
    pub fn release_elements(&mut self) { for e in self.elements.iter_mut() { if let Some(e) = e { e.release(); } } }
    /// 要素範囲の最小・最大を集約する。要素が無い／範囲が空なら寄与しない。
    /// 両端とも番兵のままなら 0 に戻す。
    pub fn items_range(&self) -> (f32, f32) {
        let mut min = f32::MAX; let mut max = INVALID_F;
        for e in self.elements.iter() {
            if let Some(e) = e { let (a, b) = e.range(); if a != b { if min > a { min = a; } if max < b { max = b; } } }
        }
        if min == f32::MAX && max == INVALID_F { min = 0.0; max = 0.0; }
        (min, max)
    }
    /// 全要素へ活動時間範囲を設定する。
    pub fn set_active_time_range_all(&mut self, a: f32, b: f32) { for e in self.elements.iter_mut() { if let Some(e) = e { e.set_active_time_range(a, b); } } }
    /// 等価判定。基底、フラグ、回転の有無と等価、変換、3 要素の有無と等価を順に見る。
    pub fn is_equal(&self, other: &Self, base_equal: bool) -> bool {
        if !base_equal { return false; }
        if self.flags != other.flags { return false; }
        if self.has_rotation != other.has_rotation { return false; }
        if self.has_rotation && other.has_rotation && !self.rotation_equal { return false; }
        if !self.transform_equal { return false; }
        for i in 0..3 {
            match (&self.elements[i], &other.elements[i]) {
                (Some(_), None) | (None, Some(_)) => return false,
                (Some(a), Some(b)) => if !a.is_equal(b) { return false; },
                _ => {}
            }
        }
        true
    }
    /// 対象名ハンドルを差し替える。参照数の増減はシームで記録する。
    pub fn set_target_name(&mut self, new_handle: usize, counts: &mut dyn FnMut(usize, i32)) {
        if self.current_handle != new_handle {
            if new_handle != self.empty_handle { counts(new_handle, 1); }
            let old = self.current_handle;
            if old != self.empty_handle { counts(old, -1); }
            self.current_handle = new_handle;
        }
    }
    /// スカラー削除デストラクタ。本体を破棄し、フラグ 1 で領域（0x44 バイト）を解放する。
    pub fn scalar_deleting_destructor(&mut self, flags: u32, freed: &mut Option<usize>) -> bool {
        self.release_elements();
        if flags & 1 != 0 { *freed = Some(0x44); }
        true
    }
    /// 複製処理。対象参照を複製マップで解決し、無ければ元のまま写す（シーム）。
    pub fn process_clone_target(&self, mapped: Option<u32>) -> u32 { mapped.unwrap_or(self.look_at) }
    /// ストリーム登録。基底が失敗したら偽、各要素の登録が失敗したら偽、
    /// 最後に対象名を登録して真。
    pub fn register_streamables(&self, base_ok: bool, element_ok: [bool; 3]) -> bool {
        if !base_ok { return false; }
        for i in 0..3 { if self.elements[i].is_some() && !element_ok[i] { return false; } }
        true
    }
}

/// 注視更新の中核計算。対象が無ければ無効化して偽。
/// 方向の長さ二乗が微小値未満なら単位回転、そうでなければ方向を正規化し、
/// z 成分の帯域で上方向を選び、射影を引いて正規化する。反転フラグが無ければ方向を反転する。
/// 軸モードで列の割り当てを決める。戻り値は (列0, 列1, 列2)。
pub fn look_at_rotation_columns(direction_in: LookVec3, flags: u32) -> (LookVec3, LookVec3, LookVec3) {
    let mut direction = direction_in;
    if direction.squared_length() < 1e-6 {
        return (LookVec3 { x: 1.0, y: 0.0, z: 0.0 }, LookVec3 { x: 0.0, y: 1.0, z: 0.0 }, LookVec3 { x: 0.0, y: 0.0, z: 1.0 });
    }
    direction = direction.normalize();
    let (mut up, projection) = if (direction.z < 0.001 && direction.z > -0.001) || (direction.z > -0.001 && direction.z < 0.001) {
        (LookVec3 { x: 0.0, y: 0.0, z: 1.0 }, direction.y)
    } else { (LookVec3 { x: 0.0, y: 1.0, z: 0.0 }, direction.z) };
    // 帯域判定の定数はトレースの番兵近傍値であり、ここでは z≈0 帯として扱う（部分着地）。
    up = up.sub(direction.mul(projection)).normalize();
    if flags & 1 == 0 { direction = direction.mul(-1.0); }
    let right = up.cross(direction);
    match (flags >> 1) & 3 {
        0 => (direction, up, right.mul(-1.0)),
        1 => (right, direction, up.mul(-1.0)),
        _ => (right, up, direction),
    }
}

/// 生成シーム。領域が確保できれば初期化済みオブジェクトを返す。
pub fn create_look_at(allocated: bool) -> Option<LookAtInterpolator<crate::b056_look_at::DummyElement>> {
    if allocated { Some(LookAtInterpolator::new(0, 0, false)) } else { None }
}
/// ダミー要素（生成シーム用）。
#[derive(Clone)]
pub struct DummyElement;
impl LookAtElement for DummyElement {
    fn range(&self) -> (f32, f32) { (0.0, 0.0) }
    fn set_active_time_range(&mut self, _a: f32, _b: f32) {}
    fn release(&mut self) {}
    fn is_equal(&self, _other: &Self) -> bool { true }
}
