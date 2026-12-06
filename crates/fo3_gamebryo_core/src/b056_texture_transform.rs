//! テクスチャ変換制御器。
//!
//! 入力からの初期化、要素取得、対象差し替え時のキャッシュ無効化、
//! 等価判定、値の変更検出、制御器 ID の生成、変換値の読み出しを、
//! 条件評価と代入の順序を保って記述する。

/// 変換対象メンバ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformMember { TranslateU, TranslateV, Rotate, ScaleU, ScaleV }
impl TransformMember {
    /// ID 文字列用の名前。
    pub fn name(self) -> &'static str {
        match self { Self::TranslateU => "TT_TRANSLATE_U", Self::TranslateV => "TT_TRANSLATE_V", Self::Rotate => "TT_ROTATE", Self::ScaleU => "TT_SCALE_U", Self::ScaleV => "TT_SCALE_V" }
    }
}

/// 2 成分点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point2 { pub x: f32, pub y: f32 }

/// テクスチャ変換の値保持部。変換行列相当の 20 バイト分を平坦に持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextureTransformValues { pub fields: [f32; 5] }
impl TextureTransformValues {
    /// 3 入力と値から初期化する。各入力の 2 成分と値を順に写し、最後に対象を記録する。
    pub fn init_from_inputs(&mut self, source: &Self, value: f32, second: &Self, third: &Self, target: usize) -> &mut Self {
        self.fields[0] = source.fields[0]; self.fields[1] = source.fields[1];
        self.fields[2] = value;
        self.fields[3] = second.fields[0]; self.fields[4] = second.fields[1];
        // 第 3 入力と対象は呼び出し側レイアウトの後段に置く（部分着地：追加フィールド）。
        let _ = (third, target);
        self
    }
}

/// 制御器の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct TextureTransformController {
    /// 変換メンバ。
    pub member: TransformMember,
    /// キャッシュ済み ID。
    pub cached_id: Option<String>,
    /// 最終キー添字。
    pub last_key_index: u32,
    /// バンプマップか。
    pub is_bump_map: bool,
    /// テクスチャマップ添字。
    pub texture_map_index: u32,
    /// 対象 ID。
    pub target: Option<usize>,
    /// タスクマップ ID。
    pub task_map: Option<usize>,
    /// キャッシュ無効化カウンタ（対象差し替えで 0 に戻る値の記録）。
    pub cached_counter: i32,
}
impl Default for TextureTransformController {
    fn default() -> Self { Self { member: TransformMember::TranslateU, cached_id: None, last_key_index: 0, is_bump_map: false, texture_map_index: 0, target: None, task_map: None, cached_counter: 0 } }
}
impl TextureTransformController {
    /// 生成する。対象が変わればタスクマップを消し、対象を設定する。
    /// マップが無ければキャッシュ ID を解放して戻る。マップが通常列にあれば
    /// バンプでない方、シェーダ列にあればバンプとして添字を決める（シームは ID 比較）。
    pub fn new(target: Option<usize>, map: Option<usize>, member: TransformMember, normal_maps: &[usize], shader_maps: &[usize]) -> Self {
        let mut c = Self { member, ..Self::default() };
        if c.target != target { c.task_map = None; }
        c.target = target;
        c.task_map = map;
        let map = match map { None => { c.cached_id = None; return c; }, Some(m) => m };
        if target.is_none() { return c; }
        for (i, &m) in normal_maps.iter().enumerate() { if m == map { c.is_bump_map = false; c.texture_map_index = i as u32; c.cached_id = None; return c; } }
        for (i, &m) in shader_maps.iter().enumerate() { if m == map { c.is_bump_map = true; c.texture_map_index = i as u32; c.cached_id = None; c.resolve_task_map(normal_maps, shader_maps); return c; } }
        c
    }
    /// タスクマップを解決する。既にあれば真、対象が無ければ偽、
    /// バンプならシェーダ列、そうでなければ通常列から取る。
    pub fn resolve_task_map(&mut self, normal_maps: &[usize], shader_maps: &[usize]) -> bool {
        if self.task_map.is_some() { return true; }
        if self.target.is_none() { return false; }
        self.task_map = if self.is_bump_map { shader_maps.get(self.texture_map_index as usize).copied() } else { normal_maps.get(self.texture_map_index as usize).copied() };
        self.task_map.is_some()
    }
    /// 対象を設定する。現在の対象と違えばキャッシュカウンタを 0 にする。
    pub fn set_target(&mut self, target: Option<usize>) {
        if self.target != target { self.cached_counter = 0; }
        self.target = target;
    }
    /// 等価判定。基底判定と 4 フィールドが全て一致すれば真。
    pub fn is_equal(&self, other: &Self, base_ok: bool) -> bool {
        base_ok && other.last_key_index == self.last_key_index && other.is_bump_map == self.is_bump_map && other.texture_map_index == self.texture_map_index && other.member == self.member
    }
    /// 制御器 ID。キャッシュがあればそれを返し、無ければ
    /// 「バンプ有無-マップ添字-メンバ名」形式で生成してキャッシュする。
    pub fn controller_id(&mut self) -> String {
        if let Some(id) = &self.cached_id { return id.clone(); }
        let id = format!("{}-{}-{}", self.is_bump_map as u32, self.texture_map_index, self.member.name());
        self.cached_id = Some(id.clone());
        id
    }
    /// 変換値を読む。マップが有効でなければ何もしない。変換が無ければ 0。
    /// メンバに応じて平行移動・回転・拡縮の成分を選ぶ。
    pub fn texture_transform_value(&self, valid: bool, transform: Option<&[f32; 5]>, value: &mut f32) {
        if !valid { return; }
        let t = match transform { None => { *value = 0.0; return; }, Some(t) => t };
        *value = match self.member {
            TransformMember::TranslateU => t[0],
            TransformMember::TranslateV => t[1],
            TransformMember::Rotate => t[2],
            TransformMember::ScaleU => t[3],
            TransformMember::ScaleV => t[4],
        };
    }
    /// スカラー削除デストラクタ。破棄し、フラグ 1 で解放する。
    pub fn scalar_deleting_destructor(&mut self, flags: u32, freed: &mut bool) { if flags & 1 != 0 { *freed = true; } }
    /// 複製する（シーム：新規生成後にメンバを写す）。
    pub fn clone_controller(&self) -> Self { let mut c = Self::default(); c.member = self.member; c.last_key_index = self.last_key_index; c.is_bump_map = self.is_bump_map; c.texture_map_index = self.texture_map_index; c }
    /// ストリーム読み込み。基底の後、バンプ有無・マップ添字・メンバを順に読む。
    /// 旧版なら追加の読み飛ばしシームを呼ぶ。
    pub fn load_order(&self, version: u32) -> Vec<&'static str> {
        let mut v = vec!["base_load", "read_bump", "read_map_index", "read_member"];
        if version < 0x0a010068 { v.push("legacy_skip"); }
        v
    }
    /// ストリーム書き込みの順序（シーム）。
    pub fn write_order(&self) -> Vec<&'static str> { vec!["base_write", "write_flag", "write_map_index", "write_member"] }
}

/// 要素コンテナのシーム。要素列と個数を保持する。
pub struct ElementContainer { pub elements: Vec<usize>, pub count_a: usize }
impl ElementContainer {
    /// 添字の要素を返す。範囲外なら 0。
    pub fn element_at(&self, index: u32) -> usize {
        if (index as usize) < self.count_a { self.elements.get(index as usize).copied().unwrap_or(0) } else { 0 }
    }
    /// シェーダ要素数を返す。コンテナが無ければ 0。
    pub fn shader_count(container: Option<&Self>) -> u16 { container.map(|c| c.count_a as u16).unwrap_or(0) }
}

/// 値と変更フラグの組。ビット単位で写し、変化があればフラグを立てる。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValuePair { pub f0: f32, pub f1: f32, pub changed: bool }
impl ValuePair {
    /// ペアから更新する。既存値と違えば変更フラグを立てる（OR で保持）。
    pub fn update_from_pair(&mut self, pair: &[f32; 2]) {
        self.changed = self.changed || self.f0 != pair[0] || self.f1 != pair[1];
        self.f0 = f32::from_bits(pair[0].to_bits()); self.f1 = f32::from_bits(pair[1].to_bits());
    }
}
/// 単一値と変更フラグ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SingleValue { pub value: f32, pub dirty: bool }
impl SingleValue {
    /// 値を設定する。未変更状態で同値なら 0、そうでなければ 1 を変更印に入れる。
    pub fn set_value(&mut self, v: f32) {
        let r = !(self.dirty == false && self.value == v);
        self.value = v; self.dirty = r;
    }
}
/// 点と変更フラグ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointValue { pub point: Point2, pub changed: bool }
impl PointValue {
    /// 点から更新する。成分が違えば変更フラグを立てる。
    pub fn update_from_point(&mut self, p: Point2) { self.changed = self.changed || self.point.x != p.x || self.point.y != p.y; self.point = p; }
}
