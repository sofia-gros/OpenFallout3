//! 複数対象の姿勢ブレンド制御。
//!
//! 要素へのオフセット計算、活動時間範囲の一括設定、要素列の等価判定、
//! 対象ごとのブレンド更新と姿勢の書き戻し、名前による対象検索、
//! 時間範囲の集約を、条件評価と代入の順序を保って記述する。

/// 無効な添字を表す番兵値。
pub const INVALID_INDEX: u16 = 0xFFFF;
/// ブレンド要素 1 件のバイト幅。
pub const BLEND_STRIDE: usize = 0x30;
/// 無効な変換成分を表す番兵値。
pub const INVALID_COMPONENT: f32 = -3.4028235e38;

/// 3 成分の位置。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 { pub x: f32, pub y: f32, pub z: f32 }
impl Point3 {
    /// 成分ごとの減算。
    pub fn sub(self, o: Self) -> Self { Self { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
}

/// 回転を表す四元数の成分。y 成分が無効判定に使われる。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Default for Rotation { fn default() -> Self { Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 } } }

/// 位置・回転・拡縮の組。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub translate: Point3, pub rotate: Rotation, pub scale: f32 }
impl Default for Transform {
    fn default() -> Self { Self { translate: Point3::default(), rotate: Rotation::default(), scale: 1.0 } }
}

/// ブレンド補間子のシーム。活動時間範囲と時刻更新を受ける。
pub trait BlendSeam {
    /// 活動時間範囲を設定する。
    fn set_active_time_range(&mut self, a: f32, b: f32);
    /// 時刻で更新し、変換へ書き込む。成功したら真。
    fn update(&mut self, time: f32, target: usize, out: &mut Transform) -> bool;
    /// 時間範囲を返す。
    fn time_range(&self) -> (f32, f32);
    /// 複製先へ内容を写す。
    fn clone_to(&self, dest: &mut Self);
    /// 複製処理を進める。
    fn process_clone(&mut self);
}

/// 対象オブジェクトのシーム。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TargetObject {
    /// 対象名。
    pub name: String,
    /// 選択的更新を行うか。
    pub selective_update: bool,
    /// 現在の位置。
    pub translate: Point3,
    /// 現在の拡縮。
    pub scale: f32,
    /// 回転行列を受けた回数（書き戻しシームの記録）。
    pub rotation_writes: u32,
}

/// 複数対象制御器の状態。
pub struct MultiTargetController<B: BlendSeam> {
    /// 有効か。
    pub active: bool,
    /// 管理者制御か。
    pub manager_controlled: bool,
    /// 対象列。空欄は `None`。
    pub targets: Vec<Option<TargetObject>>,
    /// ブレンド補間子列。
    pub blends: Vec<B>,
    /// 低い側のキー時刻。
    pub lo_key_time: f32,
    /// 高い側のキー時刻。
    pub hi_key_time: f32,
}

impl<B: BlendSeam> Default for MultiTargetController<B> {
    fn default() -> Self { Self { active: false, manager_controlled: false, targets: Vec::new(), blends: Vec::new(), lo_key_time: 0.0, hi_key_time: 0.0 } }
}
impl<B: BlendSeam> MultiTargetController<B> {
    /// ブレンド要素列の先頭からのバイトオフセットを返す（添字×要素幅）。
    pub fn blend_offset(index: u16) -> usize { index as usize * BLEND_STRIDE }
    /// 別シグネチャ経由でも同じオフセット計算を行う（追加引数は使わない）。
    pub fn blend_offset_with_params(index: u16) -> usize { Self::blend_offset(index) }

    /// 全ブレンドへ活動時間範囲を順に設定する。
    pub fn set_active_time_range_all(&mut self, a: f32, b: f32) {
        for blend in self.blends.iter_mut() { blend.set_active_time_range(a, b); }
    }

    /// 対象名（対象の名前フィールド）を添字で返す。
    pub fn target_name_at(&self, index: u16) -> Option<&str> {
        self.targets.get(index as usize)?.as_ref().map(|t| t.name.as_str())
    }

    /// 名前で要素添字を探す。名前が無ければ無効添字。
    pub fn find_item_index_by_name(&self, name: Option<&str>) -> u16 {
        let name = match name { None => return INVALID_INDEX, Some(n) => n };
        for (us, t) in self.targets.iter().enumerate() {
            if let Some(t) = t { if t.name == name { return us as u16; } }
        }
        INVALID_INDEX
    }
    /// 固定文字列名で対象添字を探す。
    pub fn find_target_index(&self, name: &str) -> u16 { self.find_item_index_by_name(Some(name)) }

    /// 時間範囲を集約する。管理者制御なら何もしない。
    /// 各補間子の範囲で低側・高側を更新し、両端が番兵のままなら再設定シームを呼ぶ。
    pub fn update_time_range(&mut self, on_reset_needed: &mut dyn FnMut()) {
        if self.manager_controlled { return; }
        self.lo_key_time = f32::MAX;
        self.hi_key_time = INVALID_COMPONENT;
        for blend in self.blends.iter() {
            let (start, end) = blend.time_range();
            if start < self.lo_key_time { self.lo_key_time = start; }
            if end > self.hi_key_time { self.hi_key_time = end; }
        }
        if self.lo_key_time == f32::MAX && self.hi_key_time == INVALID_COMPONENT { on_reset_needed(); }
    }

    /// 有効な間、選択的更新対象ごとにブレンドを更新し、無効でない成分だけ書き戻す。
    /// 拡縮は絶対値を書き戻す。
    pub fn update_targets(&mut self, time: f32) {
        if !self.active { return; }
        for us in 0..self.targets.len() {
            let selective = matches!(&self.targets[us], Some(t) if t.selective_update);
            if !selective { continue; }
            let mut transform = Transform { translate: Point3::default(), rotate: Rotation { x: 0.0, y: INVALID_COMPONENT, z: 0.0, w: 0.0 }, scale: INVALID_COMPONENT };
            // 移動の無効番兵は負の最大値で表す。
            transform.translate = Point3 { x: INVALID_COMPONENT, y: 0.0, z: 0.0 };
            if us >= self.blends.len() { continue; }
            if self.blends[us].update(time, us, &mut transform) {
                if let Some(t) = self.targets[us].as_mut() {
                    if transform.translate.x != INVALID_COMPONENT { t.translate = transform.translate; }
                    if transform.rotate.y != INVALID_COMPONENT { t.rotation_writes += 1; }
                    if transform.scale != INVALID_COMPONENT { t.scale = transform.scale.abs(); }
                }
            }
        }
    }

    /// 対象の現在の姿勢から変換補間子の初期値を組み立てる。
    pub fn interpolator_transform_at(&self, index: u16) -> Option<Transform> {
        let t = self.targets.get(index as usize)?.as_ref()?;
        Some(Transform { translate: t.translate, rotate: Rotation::default(), scale: t.scale })
    }

    /// 複製する。基底複製の後に対象数を合わせ、各ブレンドを順に写す（シーム）。
    pub fn clone_to(&self, dest: &mut Self) {
        dest.active = self.active;
        dest.targets.clone_from(&self.targets);
        for (s, d) in self.blends.iter().zip(dest.blends.iter_mut()) { s.clone_to(d); }
    }
    /// 複製処理。複製先の各ブレンドへ順に進める（シーム）。
    pub fn process_clone(&mut self) { for b in self.blends.iter_mut() { b.process_clone(); } }
    /// 新しい制御器を作る（生成関数）。
    pub fn create() -> Self { Self::default() }
}

/// 要素列の等価判定。基底等価、個数、各要素の有無と要素同士の等価を順に見る。
pub fn element_list_equals<T: PartialEq>(
    base_equal: bool, a: &[Option<T>], b: &[Option<T>],
    elem_equals: &dyn Fn(&T, &T) -> bool,
) -> bool {
    if !base_equal { return false; }
    if a.len() != b.len() { return false; }
    for i in 0..a.len() {
        match (&a[i], &b[i]) {
            (Some(_), None) => return false,
            (None, Some(_)) => return false,
            (Some(x), Some(y)) => if !elem_equals(x, y) { return false; },
            _ => {}
        }
    }
    true
}

/// 型階層を辿って目的の型かを調べる。各ノードに基底へのリンクがある前提。
pub fn is_target_of_type(type_chain: &[usize], wanted: usize, has_target: bool) -> bool {
    if !has_target { return false; }
    for &r in type_chain { if r == wanted { return true; } }
    false
}

/// スカラー削除デストラクタ（配列版）。要素数付き領域では逆順に破棄し、
/// フラグ 1 で領域を解放する。単体版は破棄後に解放する。
/// 戻り値は解放対象の基点（配列版は先頭の数領域、単体版は本体）。
pub fn scalar_deleting_destructor_array(count: i32, flags: u32, destroy: &mut dyn FnMut(usize), free: &mut dyn FnMut(bool)) -> bool {
    if flags & 2 != 0 {
        let mut c = count;
        let mut cur = count as usize;
        while { c -= 1; c } >= 0 { cur -= 1; destroy(cur); }
        if flags & 1 != 0 { free(true); }
        return true; // 基点は要素数領域
    }
    destroy(0);
    if flags & 1 != 0 { free(false); }
    false
}

/// ストリーム読み込みの手順記録（シーム）。基底読み込み、対象数読み込み、
/// 領域確保、各対象の読み込みの順を保持する。
pub fn load_order(num_targets: u16) -> Vec<String> {
    let mut v = vec!["base_load".into(), "read_num".into(), "resize".into()];
    for _ in 0..num_targets { v.push("read_target".into()); }
    v
}
/// ストリーム保存の手順記録（シーム）。
pub fn save_order(num_targets: u16) -> Vec<String> {
    let mut v = vec!["base_save".into(), "write_count".into()];
    for _ in 0..num_targets { v.push("save_link".into()); }
    v
}
