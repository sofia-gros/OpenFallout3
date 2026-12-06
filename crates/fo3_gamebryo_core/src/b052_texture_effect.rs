//! テクスチャ効果の下書き。
//!
//! 効果名の初期化・消去、種別検索、投影行列の更新、文字列化、
//! 読み書き手順、複製と等価判定などを表す。

/// 効果名 4 件（固定順）。
pub const EFFECT_NAMES: [&str; 4] = ["ProjectedLight", "ProjectedShadow", "EnvironmentMap", "FogMap"];
pub const TYPE_STRINGS: [&str; 4] = ["PROJECTED_LIGHT", "PROJECTED_SHADOW", "ENVIRONMENT_MAP", "FOG_MAP"];
/// 投影文字列 5 件（固定順）。
pub const PROJECTION_STRINGS: [&str; 5] = ["WORLD_PARALLEL", "WORLD_PERSPECTIVE", "SPHERE_MAP", "SPECULAR_CUBE_MAP", "DIFFUSE_CUBE_MAP"];

/// 検索処理（先行結果は捨て後続を返す）。
pub fn search_object(first: &mut dyn FnMut(u32) -> u32, second: &mut dyn FnMut() -> u32, arg: u32) -> i32 {
    let _ = first(arg);
    second() as i32
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureEffectInit {
    /// 第1行列（単位行列シームの写し）。
    pub mat1: [f32; 9],
    /// 欄 e8。
    pub e8: f32,
    /// 欄 ec。
    pub ec: f32,
    /// 欄 f0。
    pub f0: f32,
    /// 第2行列。
    pub mat2: [f32; 9],
    /// 欄 118。
    pub f118: f32,
    /// 欄 11c。
    pub f11c: f32,
    /// 欄 120。
    pub f120: f32,
    /// 欄 124。
    pub f124: i32,
    /// 欄 128。
    pub f128: i32,
    /// 欄 130。
    pub f130: i32,
    /// 欄 134。
    pub f134: i32,
    /// 欄 138。
    pub f138: i32,
    /// 欄 9d。
    pub f9d: u8,
    /// 欄 12c。
    pub f12c: i32,
}

/// 初期化。基底初期化シームの後、単位行列を 2 か所へ、零を各欄へ、
/// 従属 2 件を全体値シームで初期化し、9d へ 5、12c へ 3 を書く。
pub fn init_texture_effect(identity: [f32; 9], base: &mut dyn FnMut(),
    sub_init: &mut dyn FnMut()) -> TextureEffectInit {
    base();
    sub_init();
    sub_init();
    TextureEffectInit {
        mat1: identity, e8: 0.0, ec: 0.0, f0: 0.0, mat2: identity,
        f118: 0.0, f11c: 0.0, f120: 0.0, f124: 0, f128: 0, f130: 0,
        f134: 0, f138: 0, f9d: 5, f12c: 3,
    }
}

/// 名前ハンドルの差し替え。現在値が新しい文字列と異なる場合だけ差し替え、
/// 旧値が空ハンドルでなければ解放シームを呼ぶ。
pub fn replace_name_handle(current: &mut String, new_name: &str, empty: &str,
    release: &mut dyn FnMut(&str)) {
    if current != new_name {
        let old = current.clone();
        *current = new_name.to_string();
        if old != empty { release(&old); }
    }
}

/// 効果名 4 件を順に初期化する。
pub fn initialize_effect_names(names: &mut [String; 4], empty: &str, release: &mut dyn FnMut(&str)) {
    for i in 0..4 {
        let target = EFFECT_NAMES[i].to_string();
        replace_name_handle(&mut names[i], &target, empty, release);
    }
}

/// 固定文字列の消去。先頭の名前と 3 つの全体ハンドルについて、
/// 0 でない場合だけ空へ差し替えて旧値を解放する。
pub fn clear_fixed_strings(first: &mut String, globals: &mut [String; 3], empty: &str,
    release: &mut dyn FnMut(&str)) {
    if !first.is_empty() {
        let old = first.clone();
        first.clear();
        if old != empty { release(&old); }
    }
    for g in globals.iter_mut() {
        if !g.is_empty() {
            let old = g.clone();
            g.clear();
            if old != empty { release(&old); }
        }
    }
}

/// 種別検索。4 件を順に比較し、一致した添字を書き込んで真を返す。
pub fn find_type_index(handles: &[&str; 4], target: &str, out: &mut u32) -> bool {
    for ui in 0..4u32 {
        if handles[ui as usize] == target {
            *out = ui;
            return true;
        }
    }
    false
}

/// リンク処理。読み込み済みオブジェクトが現在のものと異なる場合だけ、
/// 旧の参照を減らし、新しいものを保持して参照を増やす（増減はシーム）。
pub fn link_object(current: Option<u32>, loaded: Option<u32>,
    dec: &mut dyn FnMut(u32), inc: &mut dyn FnMut(u32)) -> Option<u32> {
    if current == loaded { return current; }
    if let Some(old) = current { dec(old); }
    if let Some(new) = loaded { inc(new); }
    loaded
}

/// 種別文字列を作る。確保長は接頭辞長 + 0x19。
/// 種別範囲外では整形は行われず空文字列が返る。
pub fn texture_mode_string(prefix: &str, mode: u32) -> String {
    let _len = prefix.len() + 0x19;
    match mode {
        0..=3 => format!("{} = {}", prefix, TYPE_STRINGS[mode as usize]),
        _ => String::new(),
    }
}

/// 投影文字列を作る。確保長は接頭辞長 + 25。範囲外は未知表記。
pub fn projection_mode_string(prefix: &str, mode: i32) -> String {
    let _len = prefix.len() + 25;
    match mode {
        0..=4 => format!("{} = {}", prefix, PROJECTION_STRINGS[mode as usize]),
        _ => format!("{} = UNKNOWN!!!", prefix),
    }
}

/// 破棄処理の手順記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestroyStep {
    /// 登録解除。
    Deregister,
    /// 資源の参照減算。
    DecResource,
    /// 基底破棄。
    DestroyBase,
    /// 解放。
    Free,
}

/// 破棄手順。全体登録がある場合の登録解除、資源の参照減算、基底破棄の順で、
/// フラグの第1ビットがある場合だけ解放（寸法 0x15c）が加わる。
pub fn destroy_steps(has_registry: bool, has_resource: bool, flags: u32) -> Vec<DestroyStep> {
    let mut v = Vec::new();
    if has_registry { v.push(DestroyStep::Deregister); }
    if has_resource { v.push(DestroyStep::DecResource); }
    v.push(DestroyStep::DestroyBase);
    if flags & 1 != 0 { v.push(DestroyStep::Free); }
    v
}

/// 3x3 行列。
pub type Mat3 = [f32; 9];

/// 3x3 行列積（行優先）。
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [0.0f32; 9];
    for i in 0..3 { for j in 0..3 {
        r[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j];
    } }
    r
}

/// 投影状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProjectionState {
    /// 生成種別。
    pub coord_gen_type: i32,
    /// ワールド回転（要素 m01 等は添字で表す）。
    pub world_rotation: Mat3,
    /// ワールド平行移動。
    pub world_translation: [f32; 3],
    /// モデル投影。
    pub model_projection: Mat3,
    /// モデル平行移動。
    pub model_translation: [f32; 3],
    /// モデル平面法線。
    pub model_plane_normal: [f32; 3],
    /// モデル平面定数。
    pub model_plane_constant: f32,
    /// ワールド拡縮。
    pub world_scale: f32,
    /// ワールド投影。
    pub world_projection: Mat3,
    /// 投影平行移動。
    pub projection_translation: [f32; 3],
    /// ワールド平面法線。
    pub world_plane_normal: [f32; 3],
    /// ワールド平面定数。
    pub world_plane_constant: f32,
    /// 改訂番号。
    pub revision: u32,
}

/// ワールド投影の更新。種別 2 は回転要素からの直接構築、
/// 種別 3・4 はモデル投影×回転の逆転置シーム、それ以外は拡縮付きシーム。
/// 最後に平面法線と平面定数を更新し改訂番号を増やす。
pub fn update_world_projection(state: &mut ProjectionState,
    compose: &mut dyn FnMut(&ProjectionState) -> (Mat3, [f32; 3])) {
    if state.coord_gen_type == 2 {
        state.projection_translation = [0.5, 0.5, 0.0];
        let r = state.world_rotation;
        // 要素対応: m00=index0, m01=index1, m02=index2, m10=index3, ...
        state.world_projection = [
            0.5 * r[2], 0.5 * r[5], 0.5 * r[8],
            -0.5 * r[1], -0.5 * r[4], -0.5 * r[7],
            0.0, 0.0, 0.0,
        ];
    } else if state.coord_gen_type == 3 || state.coord_gen_type == 4 {
        state.projection_translation = [0.0, 0.0, 0.0];
        let (wp, _) = compose(state);
        state.world_projection = wp;
    } else {
        let (wp, pt) = compose(state);
        state.world_projection = wp;
        state.projection_translation = pt;
    }
    let n = state.model_plane_normal;
    let r = state.world_rotation;
    let world_normal = [
        r[0] * n[0] + r[1] * n[1] + r[2] * n[2],
        r[3] * n[0] + r[4] * n[1] + r[5] * n[2],
        r[6] * n[0] + r[7] * n[1] + r[8] * n[2],
    ];
    let plane_dist = state.world_translation[0] * world_normal[0]
        + state.world_translation[1] * world_normal[1]
        + state.world_translation[2] * world_normal[2];
    let new_const = plane_dist + state.model_plane_constant * state.world_scale;
    state.world_plane_normal = world_normal;
    state.revision += 1;
    state.world_plane_constant = new_const;
}

/// 効果の欄群（複写と等価判定用）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectFields {
    /// テクスチャ識別子。
    pub texture: u32,
    /// 行列欄。
    pub matrix: Mat3,
    /// ベクトル欄。
    pub vector: [f32; 3],
    /// 欄 128。
    pub f128: i32,
    /// 欄 12c。
    pub f12c: i32,
    /// 欄 130。
    pub f130: i32,
    /// 欄 134。
    pub f134: i32,
    /// 欄 138。
    pub f138: i32,
    /// 欄 13c ベクトル。
    pub vec13c: [f32; 3],
    /// 末尾ベクトル。
    pub vec_tail: [f32; 3],
}

/// 複写。基底複写シーム、テクスチャの参照差し替え（シーム）、欄群の順次複写。
pub fn copy_effect_fields(src: &EffectFields, dst: &mut EffectFields,
    base: &mut dyn FnMut(), replace_texture: &mut dyn FnMut(u32, u32)) {
    base();
    if dst.texture != src.texture { replace_texture(dst.texture, src.texture); }
    dst.texture = src.texture;
    dst.matrix = src.matrix;
    dst.vector = src.vector;
    dst.f128 = src.f128;
    dst.f12c = src.f12c;
    dst.f130 = src.f130;
    dst.f134 = src.f134;
    dst.f138 = src.f138;
    dst.vec13c = src.vec13c;
    dst.vec_tail = src.vec_tail;
}

/// 等価判定（原典の条件式のまま）。
/// 基底が真、部分 A が等しく、部分 B の等価が偽、スカラー欄が全て等しく、
/// 部分 C の等価が偽の場合だけ真を返す。
#[allow(clippy::too_many_arguments)]
pub fn effect_fields_equal(base: bool, sub_a_equal: bool, sub_b_equal: bool,
    sub_c_equal: bool, a: &EffectFields, b: &EffectFields) -> bool {
    base && sub_a_equal && !sub_b_equal
        && a.f128 == b.f128 && a.f12c == b.f12c && a.f130 == b.f130
        && a.f134 == b.f134 && a.f138 == b.f138 && !sub_c_equal
}

/// 複製。新しい欄群を作り複写して返す（複写は copy_effect_fields と同じ手順のシーム）。
pub fn clone_effect(src: &EffectFields, copy: &mut dyn FnMut(&EffectFields) -> EffectFields) -> EffectFields {
    copy(src)
}

/// 読み込み手順の記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TexLoadStep {
    /// 基底。
    Base,
    /// モデル投影行列。
    ModelProjMat,
    /// モデル投影平行移動。
    ModelProjTrans,
    /// フィルタ列挙。
    Filtering,
    /// クランプ列挙。
    Clamping,
    /// 種別列挙。
    TextureType,
    /// 生成種別列挙。
    CoordGen,
    /// 状態リセット。
    ResetState,
    /// クリップ有無。
    ClipFlag,
    /// モデル平面。
    ModelPlane,
    /// 旧版の追加 2 読（版数 < 0x0a030004）。
    LegacyDouble,
    /// 旧版の追加 1 読（版数 < 0x04010010）。
    LegacySingle,
}

/// 読み込み手順。版数条件の追加読みが末尾に付く。
pub fn tex_load_steps(nif_version: u32) -> Vec<TexLoadStep> {
    let mut v = vec![
        TexLoadStep::Base, TexLoadStep::ModelProjMat, TexLoadStep::ModelProjTrans,
        TexLoadStep::Filtering, TexLoadStep::Clamping, TexLoadStep::TextureType,
        TexLoadStep::CoordGen, TexLoadStep::ResetState, TexLoadStep::ClipFlag,
        TexLoadStep::ModelPlane,
    ];
    if nif_version < 0x0a030004 { v.push(TexLoadStep::LegacyDouble); }
    if nif_version < 0x04010010 { v.push(TexLoadStep::LegacySingle); }
    v
}

/// 保存手順の記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TexSaveStep {
    /// 基底。
    Base,
    /// モデル投影行列。
    ModelProjMat,
    /// モデル投影平行移動。
    ModelProjTrans,
    /// フィルタ。
    Filtering,
    /// クランプ。
    Clamping,
    /// 種別。
    TextureType,
    /// 生成種別。
    CoordGen,
    /// テクスチャのリンク識別子。
    LinkId,
    /// クリップ有無。
    ClipFlag,
    /// モデル平面。
    ModelPlane,
}

/// 保存手順（固定順）。
pub fn tex_save_steps() -> Vec<TexSaveStep> {
    vec![
        TexSaveStep::Base, TexSaveStep::ModelProjMat, TexSaveStep::ModelProjTrans,
        TexSaveStep::Filtering, TexSaveStep::Clamping, TexSaveStep::TextureType,
        TexSaveStep::CoordGen, TexSaveStep::LinkId, TexSaveStep::ClipFlag,
        TexSaveStep::ModelPlane,
    ]
}

/// 文字列一覧への追加順。基底の後、全体文字列、モデル行列、モデル平行移動、
/// テクスチャ種別、フィルタ、クランプ、テクスチャ種別（再掲）、投影種別、
/// 平面有効、モデル平面の順に 10 件を追加する。
pub fn append_effect_strings(list: &mut Vec<String>, texture_mode: u32, coord_mode: i32,
    builders: &mut [&mut dyn FnMut() -> String]) {
    // builders: [全体, 行列, 平行移動, フィルタ, クランプ, 平面有効, 平面]
    list.push(builders[0]());
    list.push(builders[1]());
    list.push(builders[2]());
    list.push(texture_mode_string("m_eTextureMode", texture_mode));
    list.push(builders[3]());
    list.push(builders[4]());
    list.push(texture_mode_string("m_eTextureMode", texture_mode));
    list.push(projection_mode_string("m_eCoordMode", coord_mode));
    list.push(builders[5]());
    list.push(builders[6]());
}
